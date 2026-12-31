//! `mesh.refine.here` (fork prototype, round 43): refine where it matters in one step. From
//! picked faces, a point, or the highest stress of the step's result, it adds a local size
//! there (`mesh.size.set`), runs the last mesher again (supports, loads and ties on geometry
//! follow the new mesh), solves the step again and says how the stress there changed against
//! the last run, so the user sees whether it has settled.
//!
//! The comparison is the largest von Mises stress of the region on each mesh: the nodes within
//! `radius` of the point, or the picked faces' nodes. Whether a change is small enough is the
//! user's judgement; the reply gives each run's value and the change.

use serde_json::{Value, json};

use crate::requirement::Requirement;
use crate::results::{Field, Pick};
use crate::{CommandKind, CommandSpec, EngineError, Result, Session};

pub const REFINE_HERE: CommandSpec = CommandSpec {
    id: "mesh.refine.here",
    label: "Refine Here",
    params: r#"{"step"?: "Load" (default the step shown, else the only solved one), "faces"?: [{"body": "Beam0", "face": "F1:-z"}] | "at"?: [x, y, z] (default: the node with the highest von Mises stress, leaving out the nodes supports hold, where the stress is singular), "divide"?: 2 (the new size is the element size there over this), "size"?: 2.0 (instead of `divide`), "radius"?: 12 (around the point; default three element sizes), "solve"?: true} — refines the mesh where it matters in one step (fork prototype): adds a local size on the faces or in a sphere round the point (`mesh.size.set`, named `Refine_N`; picked faces also become the set `Refine_N_faces`), runs the last mesher again with its own parameters (supports, loads and ties made on geometry follow the new mesh; a set of bare node or element numbers would name nothing, so it is refused before anything changes), solves the step again and replies the region's largest von Mises stress `before` and `after`, the `change` in per cent, the element `size` there before and the new `local_size`, and the elements before and after. A solve the new mesh is refused for (memory, say) is replied as `solve_refused`, the new mesh kept"#,
    form: Some(super::forms::REFINE_HERE),
    kind: CommandKind::Model,
    requires: &[Requirement::Mesh, Requirement::Result],
    run: refine_here,
};

/// The region's radius round a point, in element sizes there when not given: wide enough that
/// the refined region covers the stress gradient the old elements spanned on either side.
const RADIUS_IN_SIZES: f64 = 3.0;

/// The step: the given one, the one shown, or the only solved one.
fn step_of(s: &Session, p: &Value) -> Result<String> {
    if let Some(step) = super::opt::<String>(p, "step")? {
        return Ok(step);
    }
    if let Some(v) = &s.results_view {
        return Ok(v.step.clone());
    }
    let mut solved = s.results.keys();
    match (solved.next(), solved.next()) {
        (Some(one), None) => Ok(one.clone()),
        _ => Err(EngineError::Params("name the `step` to refine for: there is no single solved step".into())),
    }
}

/// Each node's von Mises stress in the step's latest result, by label.
fn von_mises(s: &Session, step: &str) -> Result<Vec<(u32, f64)>> {
    let (r, current) = s.latest_result(step).ok_or_else(|| EngineError::Params(format!("step `{step}` is not solved: solve it first")))?;
    if !current {
        return Err(EngineError::Params(format!(
            "the result of step `{step}` is of an earlier model: solve it again first, so the stress compared is of this mesh"
        )));
    }
    let values = crate::results::field_values(&s.model, r, Field::VonMises, Pick::default())?;
    Ok(r.nodes().iter().copied().zip(values).filter(|(_, v)| v.is_finite()).collect())
}

/// The element size at node `n`: the mean over the elements using it of their bounding box's
/// longest side (an edge's length for bricks and tetrahedra alike).
fn size_at(s: &Session, n: u32) -> Option<f64> {
    let (mut sum, mut count) = (0.0, 0usize);
    for e in s.model.elements().values().filter(|e| e.nodes.contains(&n)) {
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for p in e.nodes.iter().filter_map(|m| s.model.node(*m)) {
            for k in 0..3 {
                lo[k] = lo[k].min(p.xyz[k]);
                hi[k] = hi[k].max(p.xyz[k]);
            }
        }
        let side = (0..3).map(|k| hi[k] - lo[k]).fold(0.0, f64::max);
        if side.is_finite() && side > 0.0 {
            sum += side;
            count += 1;
        }
    }
    (count > 0).then(|| sum / count as f64)
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Where to refine and how the region is read on each mesh.
enum Region {
    Faces { set: String },
    Ball { center: [f64; 3], radius: f64 },
}

impl Region {
    /// The largest von Mises stress of the region in the step's latest result.
    fn peak(&self, s: &Session, step: &str) -> Result<Option<f64>> {
        let values = von_mises(s, step)?;
        let inside: Box<dyn Fn(u32) -> bool> = match self {
            Region::Faces { set } => {
                let nodes = s.model.resolve_set(set)?.nodes;
                Box::new(move |n| nodes.contains(&n))
            }
            Region::Ball { center, radius } => Box::new(move |n| s.model.node(n).is_some_and(|p| distance(p.xyz, *center) <= *radius)),
        };
        Ok(values.into_iter().filter(|(n, _)| inside(*n)).map(|(_, v)| v).reduce(f64::max))
    }
}

/// The sets that list bare node or element numbers: a new mesh has other numbers, so they would
/// name nothing (or the wrong nodes) and block the solve after the remesh.
/// Auto Hex's own tie sets (`find-N-main`, `find-N-secondary`) are left out: it makes them anew.
fn numbered_sets(s: &Session, mesher: &str) -> Vec<String> {
    let remade = |n: &str| mesher == "mesh.hex.auto" && n.starts_with("find-") && (n.ends_with("-main") || n.ends_with("-secondary"));
    s.model
        .sets()
        .iter()
        .filter(|(n, set)| !remade(n) && (!set.nodes.is_empty() || !set.elements.is_empty() || !set.faces.is_empty() || !set.edges.is_empty()))
        .map(|(n, _)| n.clone())
        .collect()
}

/// The nodes the boundary conditions hold or move: the stress at a support's edge grows without
/// bound as the mesh is refined (a singularity), so the highest stress is looked for elsewhere.
fn held_nodes(s: &Session) -> std::collections::BTreeSet<u32> {
    use fieldcraft_model::{BoundaryCondition as B, Target};
    let mut out = std::collections::BTreeSet::new();
    for bc in s.model.boundary_conditions().values() {
        let (B::Fixed { target } | B::Displacement { target, .. }) = bc else { continue };
        if let Target::Set(name) = target
            && let Ok(r) = s.model.resolve_set(name)
        {
            out.extend(r.nodes);
        }
    }
    out
}

fn refine_here(s: &mut Session, p: &Value) -> Result<Value> {
    let step = step_of(s, p)?;
    let (mesher, mesher_params) = s.last_mesher().ok_or_else(|| EngineError::Params("no mesher has run: mesh the model first".into()))?;
    let numbered = numbered_sets(s, &mesher);
    if !numbered.is_empty() {
        return Err(EngineError::Params(format!(
            "sets {} list node or element numbers, which a new mesh does not keep: make them from geometry (faces, edges or bodies) or delete them, then refine",
            numbered.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(", ")
        )));
    }
    // The nested commands read bare numbers in the input units (Session::run_nested).
    let display = s.input_units().clone();
    let length = fieldcraft_model::units::Quantity::Length;
    let shown = |si: f64| display.express(length, si).map_err(|e| EngineError::Params(e.to_string()));
    let faces: Option<Vec<Value>> = super::opt(p, "faces")?;
    // The first number free for both the size control and its face set: an earlier refinement is
    // never replaced.
    let n = (1..)
        .find(|k| !s.model.size_controls().contains_key(&format!("Refine_{k}")) && s.model.set(&format!("Refine_{k}_faces")).is_none())
        .unwrap_or(1);
    let name = format!("Refine_{n}");
    // The region, the node its element size is read at, and the size control's region.
    let (region, at_node, control) = match faces {
        Some(faces) if !faces.is_empty() => {
            let set = format!("Refine_{n}_faces");
            s.run_nested("model.set.create", &json!({"name": set, "geometry": faces}))?;
            let nodes = s.model.resolve_set(&set)?.nodes;
            let values = von_mises(s, &step)?;
            let hot = values.iter().filter(|(l, _)| nodes.contains(l)).max_by(|a, b| a.1.total_cmp(&b.1)).map(|(l, _)| *l);
            (Region::Faces { set }, hot.or_else(|| nodes.first().copied()), json!({"faces": faces}))
        }
        _ => {
            let at: Option<[f64; 3]> = super::opt(p, "at")?;
            let values = von_mises(s, &step)?;
            let node = match at {
                Some(at) => s.model.nodes().iter().min_by(|a, b| distance(a.1.xyz, at).total_cmp(&distance(b.1.xyz, at))).map(|(l, _)| *l),
                None => {
                    let held = held_nodes(s);
                    values.iter().filter(|(l, _)| !held.contains(l)).max_by(|a, b| a.1.total_cmp(&b.1)).map(|(l, _)| *l)
                }
            }
            .ok_or_else(|| EngineError::Params("the mesh has no nodes".into()))?;
            let center = at.or_else(|| s.model.node(node).map(|n| n.xyz)).unwrap_or([0.0; 3]);
            let h = size_at(s, node).ok_or_else(|| EngineError::Params("no element uses the node there".into()))?;
            let radius = match super::opt::<f64>(p, "radius")? {
                Some(r) if r.is_finite() && r > 0.0 => r,
                Some(_) => return Err(EngineError::invalid("radius", "a positive length")),
                None => RADIUS_IN_SIZES * h,
            };
            let center_shown = [shown(center[0])?, shown(center[1])?, shown(center[2])?];
            (Region::Ball { center, radius }, Some(node), json!({"sphere": {"center": center_shown, "radius": shown(radius)?}}))
        }
    };
    let h = at_node.and_then(|n| size_at(s, n)).ok_or_else(|| EngineError::Params("no element size could be read there".into()))?;
    let local = match (super::opt::<f64>(p, "size")?, super::opt::<f64>(p, "divide")?) {
        (Some(size), _) if size.is_finite() && size > 0.0 => size,
        (Some(_), _) => return Err(EngineError::invalid("size", "a positive length")),
        (None, Some(d)) if d.is_finite() && d > 1.0 => h / d,
        (None, Some(_)) => return Err(EngineError::invalid("divide", "a number above 1")),
        (None, None) => h / 2.0,
    };
    let before = region.peak(s, &step)?;
    let elements_before = s.model.elements().len();
    let mut size_params = json!({"name": name, "size": shown(local)?});
    if let (Some(o), Some(c)) = (size_params.as_object_mut(), control.as_object()) {
        o.extend(c.clone());
    }
    // One command: the size control, the mesh and the solve are steps of it (one undo step, one
    // journal entry that replays as it ran).
    s.run_nested("mesh.size.set", &size_params)?;
    s.run_nested(&mesher, &mesher_params)?;
    let elements_after = s.model.elements().len();
    let mut out = json!({
        "step": step,
        "size_control": name,
        "mesher": mesher,
        "size": h,
        "local_size": local,
        "elements_before": elements_before,
        "elements_after": elements_after,
        "before": before,
    });
    if let Region::Ball { center, radius } = &region {
        out["at"] = json!(center);
        out["radius"] = json!(radius);
    }
    if super::opt::<bool>(p, "solve")?.unwrap_or(true) {
        match s
            .run_nested("solve.static", &json!({"step": step}))
            .map_err(|e| crate::memory_advice::advise(e, s.limits.memory, crate::machine::physical_memory()))
        {
            Ok(_) => {
                let after = region.peak(s, &step)?;
                out["after"] = json!(after);
                if let (Some(b), Some(a)) = (before, after)
                    && b.abs() > 0.0
                {
                    out["change"] = json!(100.0 * (a - b) / b);
                }
            }
            Err(e) => out["solve_refused"] = json!(e.to_string()),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::Session;

    #[test]
    fn the_ibeam_is_refined_at_its_peak_and_says_the_change() {
        let mut s = Session::default();
        s.execute("file.sample", &json!({"name": "ibeam"})).unwrap();
        assert!(s.last_mesher().is_some(), "the sample meshes its design");
        s.execute("solve.run", &json!({})).unwrap();
        let elements = s.model.elements().len();
        let entries = s.journal.len();
        let r = s.execute("mesh.refine.here", &json!({})).unwrap();
        assert!(s.model.elements().len() > elements, "{r}");
        assert!(r["before"].as_f64().is_some() && r["after"].as_f64().is_some() && r["change"].as_f64().is_some(), "{r}");
        assert_eq!(s.model.size_controls().len(), 1, "{r}");
        // One journal entry and one undo step; the result is current.
        assert_eq!(s.journal.len(), entries + 1, "{:?}", s.journal);
        assert!(s.journal.last().is_some_and(|(c, _)| c == "mesh.refine.here"), "{:?}", s.journal);
        let step = r["step"].as_str().unwrap_or_default().to_string();
        assert!(s.result(&step).is_some(), "the result is of the new mesh");
        // Again: a second control, and the step solved on the newer mesh.
        let again = s.execute("mesh.refine.here", &json!({})).unwrap();
        assert_eq!(s.model.size_controls().len(), 2, "{again}");
        // Undo takes the second refinement away in one step; a third then takes its free name.
        s.execute("edit.undo", &json!({})).unwrap();
        assert_eq!(s.model.size_controls().len(), 1);
        s.execute("mesh.size.clear", &json!({"names": ["Refine_1"]})).unwrap();
        s.execute("mesh.size.set", &json!({"name": "Refine_2", "size": 1.0, "bodies": [s.design.as_ref().unwrap().bodies[0].name.clone()]})).unwrap();
        assert!(s.execute("mesh.refine.here", &json!({})).unwrap_err().to_string().contains("solve it again first"));
        s.execute("solve.run", &json!({})).unwrap();
        let third = s.execute("mesh.refine.here", &json!({"solve": false})).unwrap();
        assert_eq!(third["size_control"], "Refine_1", "{third}");
        assert_eq!(s.model.size_controls().len(), 2, "Refine_2 kept");
    }
}
