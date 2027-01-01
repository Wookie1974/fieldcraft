//! `geometry.bodies.join` (fork prototype, round 45): parts welded or cast into one piece made one
//! body on the B-rep (SolidCraft's Combine, join), so a mesh shares nodes through the joint instead
//! of tying two meshes. Kept in the model and applied again on opening, after the fits; one undo
//! step; `preview` says what would change.
//!
//! What named the joined parts follows them: a set on a whole part names the joined body, a set on
//! a face names the face of the joined body that lies where the old face lay (found by a point of
//! it); a face swallowed by the joint, an edge or a vertex is named as lost. Parts with different
//! materials or section kinds are not one piece: refused, with the way to tie them instead.
//!
//! Fit Bodies, a tie or a join: a fit makes separate parts touch (a gap closed, an overlap cut), a
//! tie glues two meshes where they touch, a join makes the parts one body. A joined model is as
//! stiff and strong through the joint as the parent metal: it does not assess the weld.

use std::collections::BTreeMap;

use fieldcraft_model::geometry::{Entity, GeometryRef};
use serde_json::{Value, json};

use crate::requirement::Requirement;
use crate::{CommandKind, CommandSpec, EngineError, Result, Session};

pub const JOIN: CommandSpec = CommandSpec {
    id: "geometry.bodies.join",
    label: "Join Bodies",
    params: r#"{"bodies": ["Upright", "Gusset"], "into"?: "Base" (the body that keeps its name; default the largest of them), "name"?: "Join1", "preview"?: false} — makes parts welded or cast into one piece one body on the B-rep (fork prototype; SolidCraft's Combine, join): `bodies` join `into`, and a mesh then shares nodes through the joint. For parts that are separate pieces use Fit Bodies (a gap closed, an overlap cut) or a tie instead. Refused when the parts do not all touch (they would be one body of loose pieces: close the gap with Fit Bodies first) or when their sections differ in material or kind (not one piece: tie them). Sets follow: a whole part's set names the joined body, a face's set the face of the joined body lying where the old face lay; a face swallowed by the joint, an edge or a vertex is listed in `lost` (with the definitions that use it). With `preview` nothing changes. Replies `volume` ({before, after}: the parts' sum and the joined body's), `carried` and `lost` per set, `warnings` (a joined model is as stiff and strong through the joint as the parent metal: the weld itself is not assessed) and, applied, the meshes cleared and `stale_sets`. Kept in the model (saved, applied again on opening, after the fits); one undo step"#,
    form: Some(super::forms::JOIN_BODIES),
    kind: CommandKind::Model,
    requires: &[Requirement::Design],
    run: join,
};

/// A face point found again within this fraction of the body's size: the tessellation's chord.
const FOUND: f64 = 1e-4;

/// The (material, section kind) of the sections that name `body` by geometry.
fn sections_of(s: &Session, body: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = s
        .model
        .sections()
        .values()
        .filter(|sec| s.model.set(&sec.set).is_some_and(|set| set.geometry.iter().any(|g| g.body == body)))
        .map(|sec| (sec.material.clone(), sec.kind.name().to_string()))
        .collect();
    out.sort();
    out.dedup();
    out
}

/// The face of `shape` a point lies on (its nearest triangle, within [`FOUND`] of the body's size).
fn face_at(shape: &fieldcraft_geometry::Shape, mesh: &fieldcraft_geometry::SurfaceMesh, x: [f64; 3]) -> Option<String> {
    let reach = 2.0 * FOUND * shape.size().ok()?;
    let p = |i: u32| mesh.positions.get(i as usize).copied().unwrap_or([0.0; 3]);
    let (best, d) = mesh
        .triangles
        .iter()
        .zip(&mesh.tri_face)
        .map(|(t, g)| (*g, distance_to_triangle(x, [p(t[0]), p(t[1]), p(t[2])])))
        .min_by(|a, b| a.1.total_cmp(&b.1))?;
    (d <= reach).then(|| shape.faces().get(best as usize).map(|f| f.name.clone())).flatten()
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The distance from `x` to triangle `t` (Ericson, Real-Time Collision Detection, 2005, §5.1.5).
fn distance_to_triangle(x: [f64; 3], t: [[f64; 3]; 3]) -> f64 {
    let [a, b, c] = t;
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(x, a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    let at = |q: [f64; 3]| dot(sub(x, q), sub(x, q)).sqrt();
    if d1 <= 0.0 && d2 <= 0.0 {
        return at(a);
    }
    let bp = sub(x, b);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 {
        return at(b);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return at([a[0] + v * ab[0], a[1] + v * ab[1], a[2] + v * ab[2]]);
    }
    let cp = sub(x, c);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 {
        return at(c);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return at([a[0] + w * ac[0], a[1] + w * ac[1], a[2] + w * ac[2]]);
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return at([b[0] + w * (c[0] - b[0]), b[1] + w * (c[1] - b[1]), b[2] + w * (c[2] - b[2])]);
    }
    let denom = va + vb + vc;
    if !(denom.abs() > 0.0) {
        return at(a);
    }
    let (v, w) = (vb / denom, vc / denom);
    at([a[0] + ab[0] * v + ac[0] * w, a[1] + ab[1] * v + ac[1] * w, a[2] + ab[2] * v + ac[2] * w])
}

/// Most bodies one join takes.
const MAX_JOINED: usize = 1000;
/// Most points of an old face looked for on the joined body.
const FACE_SAMPLES: usize = 64;
/// A face carried to faces this much larger has grown (it merged with a coplanar neighbour).
const GROWN: f64 = 1.01;

/// The tessellation of a body, its triangles' centres and areas by face.
struct Faces {
    centres: BTreeMap<u32, Vec<[f64; 3]>>,
    areas: BTreeMap<u32, f64>,
}

impl Faces {
    fn of(shape: &fieldcraft_geometry::Shape) -> Option<(fieldcraft_geometry::SurfaceMesh, Faces)> {
        let mesh = shape.tessellate(FOUND * shape.size().ok()?).ok()?;
        let (mut centres, mut areas): (BTreeMap<u32, Vec<[f64; 3]>>, BTreeMap<u32, f64>) = (BTreeMap::new(), BTreeMap::new());
        for (t, g) in mesh.triangles.iter().zip(&mesh.tri_face) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| mesh.positions.get(i as usize).copied());
            let (Some(a), Some(b), Some(c)) = (a, b, c) else { continue };
            let (u, v) = (sub(b, a), sub(c, a));
            let x = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            centres.entry(*g).or_default().push([0, 1, 2].map(|k| (a[k] + b[k] + c[k]) / 3.0));
            *areas.entry(*g).or_default() += 0.5 * dot(x, x).sqrt();
        }
        Some((mesh, Faces { centres, areas }))
    }
}

/// Where an old face of a part lies on the joined body.
enum Landing {
    /// Wholly on these faces of the joined body (several: the joint split it).
    On(Vec<String>),
    /// Partly on these faces, partly buried in the joint.
    Partly(Vec<String>),
    /// Wholly buried.
    Buried,
}

/// Where face `face` of `old` (its tessellation `old_faces`) lands on `shape` (`mesh`).
fn land(
    old: &fieldcraft_geometry::Shape,
    old_faces: &Faces,
    face: &str,
    shape: &fieldcraft_geometry::Shape,
    mesh: &fieldcraft_geometry::SurfaceMesh,
) -> Landing {
    let Some(index) = old.faces().iter().position(|f| f.name == face) else { return Landing::Buried };
    let Some(points) = old_faces.centres.get(&(index as u32)) else { return Landing::Buried };
    let step = points.len().div_ceil(FACE_SAMPLES).max(1);
    let (mut found, mut missed) = (std::collections::BTreeSet::new(), 0usize);
    for x in points.iter().step_by(step) {
        match face_at(shape, mesh, *x) {
            Some(f) => {
                found.insert(f);
            }
            None => missed += 1,
        }
    }
    let found: Vec<String> = found.into_iter().collect();
    match (found.is_empty(), missed) {
        (true, _) => Landing::Buried,
        (false, 0) => Landing::On(found),
        (false, _) => Landing::Partly(found),
    }
}

/// The definitions other than sets that name one of `bodies` (by `"body"` in their stored form):
/// seeds, size controls, mesh plans, face merges and splits, midsurfaces and defeatures (fits apply
/// before the join and keep working).
fn others_naming(model: &fieldcraft_model::Model, bodies: &[&String]) -> Vec<String> {
    let Ok(stored) = serde_json::to_value(model) else { return Vec::new() };
    fn names(v: &Value, bodies: &[&String]) -> bool {
        match v {
            Value::Object(o) => o.iter().any(|(k, x)| {
                (k == "body" || k == "to" || k == "into") && x.as_str().is_some_and(|b| bodies.iter().any(|n| n.as_str() == b)) || names(x, bodies)
            }),
            Value::Array(a) => a.iter().any(|x| names(x, bodies)),
            _ => false,
        }
    }
    let mut out = Vec::new();
    for kind in ["seeds", "size_controls", "mesh_plans", "face_merges", "face_splits", "midsurfaces", "defeatures"] {
        match stored.get(kind) {
            Some(Value::Array(list)) => {
                for item in list.iter().filter(|x| names(x, bodies)) {
                    let name = item.get("name").and_then(Value::as_str).unwrap_or("?");
                    out.push(format!("{} `{name}`", kind.trim_end_matches('s').replace('_', " ")));
                }
            }
            Some(Value::Object(map)) => {
                for (name, _) in map.iter().filter(|(_, x)| names(x, bodies)) {
                    out.push(format!("{} `{name}`", kind.trim_end_matches('s').replace('_', " ")));
                }
            }
            _ => {}
        }
    }
    out
}

/// A section as stored, without the set it is on: two sections alike but for their sets are one.
fn section_data(sec: &fieldcraft_model::Section) -> Value {
    let mut v = serde_json::to_value(sec).unwrap_or(Value::Null);
    if let Some(o) = v.as_object_mut() {
        o.remove("set");
    }
    v
}

fn join(s: &mut Session, p: &Value) -> Result<Value> {
    let listed: Vec<String> = super::req(p, "bodies")?;
    if listed.len() > MAX_JOINED {
        return Err(EngineError::invalid("bodies", format!("at most {MAX_JOINED} bodies")));
    }
    // Each body once, in the order given.
    let mut bodies: Vec<String> = Vec::new();
    for b in listed {
        if !bodies.contains(&b) {
            bodies.push(b);
        }
    }
    let preview: bool = super::opt(p, "preview")?.unwrap_or(false);
    let design = s.design.clone().ok_or_else(|| EngineError::Params("open a design first".into()))?;
    let volume = |b: &str| -> Result<f64> {
        let shape = design.source_body(b).ok_or_else(|| EngineError::Params(format!("the open design has no body `{b}`")))?;
        Ok(shape.measure()?.volume)
    };
    let into: String = match super::opt::<String>(p, "into")? {
        Some(i) => i,
        None => {
            let mut best: Option<(f64, String)> = None;
            for b in &bodies {
                let v = volume(b)?;
                if best.as_ref().is_none_or(|(w, _)| v > *w) {
                    best = Some((v, b.clone()));
                }
            }
            best.map(|(_, b)| b).ok_or_else(|| EngineError::invalid("bodies", "two bodies at least"))?
        }
    };
    bodies.retain(|b| b != &into);
    if bodies.is_empty() {
        return Err(EngineError::invalid("bodies", "at least one body besides `into`"));
    }
    let mut before = volume(&into)?;
    for b in &bodies {
        before += volume(b)?;
    }
    if let Some(name) = super::opt::<String>(p, "name")?
        && s.model.joins().iter().any(|j| j.name == name)
    {
        return Err(EngineError::invalid("name", format!("join `{name}` exists: choose another name")));
    }
    let parts: Vec<&String> = std::iter::once(&into).chain(&bodies).collect();
    // Parts of different materials, or sections that differ in anything but their sets, are
    // separate pieces: never merged silently.
    let sections: Vec<(&String, &fieldcraft_model::Section)> = s
        .model
        .sections()
        .iter()
        .filter(|(_, sec)| s.model.set(&sec.set).is_some_and(|set| set.geometry.iter().any(|g| parts.contains(&&g.body))))
        .collect();
    let distinct: std::collections::BTreeSet<String> = sections.iter().map(|(_, sec)| section_data(sec).to_string()).collect();
    if distinct.len() > 1 {
        let list: Vec<String> = sections.iter().map(|(n, sec)| format!("section `{n}` ({}, {})", sec.material, sec.kind.name())).collect();
        return Err(EngineError::Params(format!(
            "{} differ: parts of different materials or sections are not one piece; tie them where they touch (Tie), or give them one section before joining",
            list.join(", ")
        )));
    }
    let mut warnings = vec![
        "a joined model is as stiff and strong through the joint as the parent metal: it does not assess the weld itself (its throat, toe or root); check the weld by hand or with a weld check".to_string(),
    ];
    let unsectioned: Vec<String> = parts.iter().filter(|b| sections_of(s, b).is_empty()).map(|b| format!("`{b}`")).collect();
    if !sections.is_empty() && !unsectioned.is_empty() {
        warnings.push(format!("{} had no section and now take(s) the joined body's", unsectioned.join(", ")));
    }
    let name: String = super::opt(p, "name")?
        .unwrap_or_else(|| (1..).map(|k| format!("Join{k}")).find(|n| s.model.joins().iter().all(|j| &j.name != n)).unwrap_or_else(|| "Join".into()));
    let mut trial = s.model.clone();
    trial.set_join(fieldcraft_model::BodyJoin { name: name.clone(), into: into.clone(), bodies: bodies.clone() })?;
    let joined = super::datum::partitioned(&design, &trial)?;
    if let Some(e) = joined.errors.iter().find(|e| e.feature == format!("join {name}")) {
        return Err(EngineError::Params(format!(
            "{} cannot be joined into `{into}`: {}",
            bodies.iter().map(|b| format!("`{b}`")).collect::<Vec<_>>().join(", "),
            e.message
        )));
    }
    let shape = joined.source_body(&into).ok_or_else(|| EngineError::Params(format!("`{into}` is gone after the join")))?;
    let after = shape.measure()?.volume;
    let (mesh, new_faces) = Faces::of(shape).ok_or_else(|| EngineError::Params(format!("the joined `{into}` cannot be tessellated")))?;
    let area_of =
        |face: &str| shape.faces().iter().position(|f| f.name == face).and_then(|i| new_faces.areas.get(&(i as u32))).copied().unwrap_or(0.0);
    // Each old part tessellated once.
    let mut old_faces: BTreeMap<&String, Option<Faces>> = BTreeMap::new();
    for b in &parts {
        old_faces.insert(b, design.source_body(b).and_then(|x| Faces::of(x).map(|(_, f)| f)));
    }
    // What named the parts, followed onto the joined body.
    let (mut carried, mut lost): (Vec<Value>, Vec<Value>) = (Vec::new(), Vec::new());
    let mut changed: BTreeMap<String, fieldcraft_model::Set> = BTreeMap::new();
    for (set_name, set) in trial.sets() {
        if !set.geometry.iter().any(|g| parts.contains(&&g.body)) {
            continue;
        }
        let users = trial.set_users(set_name);
        let mut new = set.clone();
        new.geometry.clear();
        let whole: Vec<&String> = set.geometry.iter().filter(|g| g.entity == Entity::Body).map(|g| &g.body).filter(|b| parts.contains(b)).collect();
        if !whole.is_empty() && whole.len() < parts.len() && !users.iter().all(|u| u.starts_with("section `")) {
            warnings.push(format!(
                "set `{set_name}` named {} and now names the whole joined `{into}`, with what uses it ({}): look at it before solving",
                whole.iter().map(|b| format!("`{b}`")).collect::<Vec<_>>().join(", "),
                users.join(", ")
            ));
        }
        for g in &set.geometry {
            if !parts.contains(&&g.body) {
                new.geometry.push(g.clone());
                continue;
            }
            let landed = match &g.entity {
                Entity::Body => Landing::On(Vec::new()),
                Entity::Face(f) => match (design.source_body(&g.body), old_faces.get(&g.body).and_then(Option::as_ref)) {
                    (Some(old), Some(faces)) => land(old, faces, f, shape, &mesh),
                    _ => Landing::Buried,
                },
                // An edge or a vertex may carry another's name after the rebuild: not followed.
                Entity::Edge(_) | Entity::Vertex(_) => Landing::Buried,
            };
            let to: Vec<GeometryRef> = match (&g.entity, &landed) {
                (Entity::Body, _) => vec![GeometryRef { body: into.clone(), entity: Entity::Body }],
                (_, Landing::On(f) | Landing::Partly(f)) => {
                    f.iter().map(|face| GeometryRef { body: into.clone(), entity: Entity::Face(face.clone()) }).collect()
                }
                _ => Vec::new(),
            };
            if to.is_empty() {
                lost.push(json!({"set": set_name, "member": g.to_string(), "users": users}));
                continue;
            }
            if let (Entity::Face(f), Some(Some(faces)), Some(old)) = (&g.entity, old_faces.get(&g.body), design.source_body(&g.body)) {
                let old_area = old.faces().iter().position(|x| &x.name == f).and_then(|i| faces.areas.get(&(i as u32))).copied().unwrap_or(0.0);
                let new_area: f64 = to.iter().filter_map(|r| if let Entity::Face(x) = &r.entity { Some(area_of(x)) } else { None }).sum();
                if matches!(landed, Landing::Partly(_)) {
                    warnings.push(format!("set `{set_name}`: {g} is partly buried in the joint; the rest of it is kept"));
                } else if new_area > GROWN * old_area {
                    warnings.push(format!(
                        "set `{set_name}`: {g} merged with a face of another part and now names {:.0} % more area: look at it before solving",
                        100.0 * (new_area / old_area.max(f64::MIN_POSITIVE) - 1.0)
                    ));
                }
            }
            let shown: Vec<String> = to.iter().map(ToString::to_string).collect();
            if to.len() != 1 || to.first() != Some(g) {
                carried.push(json!({"set": set_name, "from": g.to_string(), "to": shown}));
            }
            for m in to {
                if !new.geometry.contains(&m) {
                    new.geometry.push(m);
                }
            }
        }
        changed.insert(set_name.clone(), new);
    }
    for l in &lost {
        let users: Vec<&str> = l["users"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        warnings.push(format!(
            "set `{}` loses {}, which the joined body has no more{}",
            l["set"].as_str().unwrap_or_default(),
            l["member"].as_str().unwrap_or_default(),
            if users.is_empty() { String::new() } else { format!(" ({} use it: look at it before solving)", users.join(", ")) }
        ));
    }
    // Definitions other than sets are not followed: named, to set again.
    let others = others_naming(&s.model, &parts);
    if !others.is_empty() {
        warnings.push(format!("{} name(s) the joined parts and is not carried over: define it again on the joined `{into}`", others.join(", ")));
    }
    let mut reply = json!({});
    if !preview {
        for (set_name, set) in &changed {
            if set.is_empty() && !trial.set_users(set_name).is_empty() {
                // An emptied set something uses is kept as it was, and said above.
                continue;
            }
            if set.is_empty() {
                trial.remove_set(set_name)?;
            } else {
                trial.replace_set(set_name, set.clone())?;
            }
        }
        s.model = trial;
        let cleared: Vec<String> = parts.iter().map(|b| b.to_string()).collect();
        reply = super::virtual_faces::reapply(s, &[format!("join {name}")], &cleared, reply)?;
    }
    let mut out = json!({
        "name": name,
        "into": into,
        "bodies": bodies,
        "volume": {"before": before, "after": after},
        "carried": carried,
        "lost": lost,
        "not_carried": others,
        "applied": !preview,
        "warnings": warnings,
    });
    if let (Some(o), Some(r)) = (out.as_object_mut(), reply.as_object()) {
        for (k, v) in r {
            o.insert(k.clone(), v.clone());
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::Session;

    fn opened(script: serde_json::Value) -> (crate::tests::TempDir, Session) {
        let (_d, mut native) = super::super::datum::tests::scripted(script);
        let dir = crate::tests::TempDir::new();
        let path = dir.path().join("a.step");
        native.execute("geometry.export.step", &json!({"path": path.to_str().unwrap()})).unwrap();
        let mut s = Session::default();
        s.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).unwrap();
        s.execute("geometry.open", &json!({"path": path.to_str().unwrap()})).unwrap();
        (dir, s)
    }

    /// A base plate with an upright welded into it 2 mm deep, and a rib against the upright on the
    /// base, or, for the refusals, 0.2 mm off both.
    fn welded(rib_gap: f64) -> serde_json::Value {
        json!([
            {"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 100, "width": 60, "height": 10, "body_name": "Base"}},
            {"command": "solid.box", "params": {"corner": [40, 0, 8], "length": 10, "width": 60, "height": 82, "body_name": "Upright"}},
            {"command": "solid.box", "params": {"corner": [50.0 + rib_gap, 25, 10.0 + rib_gap], "length": 30, "width": 10, "height": 30, "body_name": "Rib"}},
        ])
    }

    fn face(s: &Session, body: &str, want: impl Fn([f64; 3], [f64; 3]) -> bool) -> String {
        let b = s.design.as_ref().unwrap().source_body(body).unwrap();
        let surfaces = b.face_surfaces().unwrap();
        b.faces()
            .iter()
            .zip(surfaces)
            .find(|(_, x)| matches!(x, Some(fieldcraft_geometry::FaceSurface::Plane { normal, point }) if want(*normal, *point)))
            .map(|(f, _)| f.name.clone())
            .unwrap()
    }

    #[test]
    fn welded_parts_become_one_body_and_their_sets_follow() {
        let (d, mut s) = opened(welded(0.0));
        let top = face(&s, "Upright", |n, _| n[2] > 0.9);
        let bottom = face(&s, "Upright", |n, _| n[2] < -0.9);
        s.execute("model.material.create", &json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}})).unwrap();
        s.execute("model.set.create", &json!({"name": "all", "geometry": [{"body": "Base"}, {"body": "Upright"}, {"body": "Rib"}]})).unwrap();
        s.execute("model.section.create", &json!({"name": "S", "set": "all", "material": "Steel", "kind": {"type": "solid"}})).unwrap();
        s.execute("model.set.create", &json!({"name": "top", "geometry": [{"body": "Upright", "face": top}]})).unwrap();
        s.execute("model.set.create", &json!({"name": "buried", "geometry": [{"body": "Upright", "face": bottom}]})).unwrap();
        s.execute("model.load.create", &json!({"name": "Push", "type": "force", "target": {"set": "top"}, "vector": [1000, 0, 0]})).unwrap();
        // A preview changes nothing.
        let p = s.execute("geometry.bodies.join", &json!({"bodies": ["Base", "Upright", "Rib"], "preview": true})).unwrap();
        assert_eq!(p["into"], "Base", "{p}");
        assert_eq!(s.design.as_ref().unwrap().bodies.len(), 3);
        let r = s.execute("geometry.bodies.join", &json!({"bodies": ["Base", "Upright", "Rib"]})).unwrap();
        // One body: the parts' volumes less the 10 × 60 × 2 the upright went into the base.
        let names: Vec<String> = s.design.as_ref().unwrap().bodies.iter().map(|b| b.name.clone()).collect();
        assert_eq!(names, ["Base"], "{r}");
        let after = r["volume"]["after"].as_f64().unwrap();
        assert!((r["volume"]["before"].as_f64().unwrap() - after - 1200.0).abs() < 1e-6, "{r}");
        // The section's set names the joined body; the top face follows; the buried face is lost.
        assert_eq!(s.model.set("all").unwrap().geometry.len(), 1, "{r}");
        let top_now = &s.model.set("top").unwrap().geometry[0];
        assert_eq!(top_now.body, "Base", "{r}");
        assert!(r["lost"].to_string().contains("buried") && r["warnings"].to_string().contains("does not assess the weld"), "{r}");
        // Kept in the model: saved and opened again, one body; undo takes it back.
        let path = d.path().join("joined.fieldcraft");
        s.execute("file.save", &json!({"path": path.to_str().unwrap()})).unwrap();
        let mut again = Session::default();
        again.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
        assert_eq!(again.design.as_ref().unwrap().bodies.len(), 1);
        assert_eq!(again.model.joins(), s.model.joins());
        s.execute("edit.undo", &json!({})).unwrap();
        assert_eq!(s.design.as_ref().unwrap().bodies.len(), 3);
        // Meshed, the joined body is one piece: nothing holds it loose.
        again.execute("mesh.tet.generate", &json!({"size": 8})).unwrap();
        let c = again.execute("model.check", &json!({})).unwrap();
        assert!(!c.to_string().contains("nothing holds"), "{c}");
    }

    /// The review's cases: three parts with one loose, a face the joint splits, sections that
    /// differ in more than their sets, a seed on a part, a duplicate, a taken name, removing, and
    /// a fit on a joined body.
    #[test]
    fn joins_refuse_or_name_what_they_cannot_carry() {
        let (_d, mut s) = opened(welded(0.2));
        let e = s.execute("geometry.bodies.join", &json!({"bodies": ["Base", "Upright", "Rib"]})).unwrap_err().to_string();
        assert!(e.contains("loose pieces"), "three parts, one loose: {e}");
        // Base's top face (z = 10) is split in two by the upright: the set names both halves.
        let top = face(&s, "Base", |n, p| n[2] > 0.9 && (p[2] - 10.0).abs() < 1e-6);
        s.execute("model.set.create", &json!({"name": "deck", "geometry": [{"body": "Base", "face": top}]})).unwrap();
        let edge = s.design.as_ref().unwrap().source_body("Upright").unwrap().edges().unwrap()[0].name.clone();
        s.execute("mesh.seed.edge", &json!({"edges": [{"body": "Upright", "edge": edge}], "count": 12})).unwrap();
        let r = s.execute("geometry.bodies.join", &json!({"bodies": ["Upright", "Base", "Upright"], "into": "Base", "preview": true})).unwrap();
        assert_eq!(r["bodies"], json!(["Upright"]), "each once: {r}");
        let deck = r["carried"].as_array().unwrap().iter().find(|c| c["set"] == "deck").unwrap();
        assert_eq!(deck["to"].as_array().unwrap().len(), 2, "split in two: {r}");
        assert!(r["not_carried"].to_string().contains("seed"), "{r}");
        s.execute("geometry.bodies.join", &json!({"bodies": ["Upright", "Base"], "into": "Base", "name": "Weld"})).unwrap();
        let e = s.execute("geometry.bodies.join", &json!({"bodies": ["Base", "Rib"], "name": "Weld"})).unwrap_err().to_string();
        assert!(e.contains("exists"), "{e}");
        // A fit on a joined body would replay before the join: refused.
        let e = s.execute("geometry.bodies.fit", &json!({"body": "Rib", "to": "Base"})).unwrap_err().to_string();
        assert!(e.contains("is joined"), "{e}");
        // A joined part alone cannot be removed; the joined body takes its parts with it.
        let e = s.execute("geometry.body.remove", &json!({"bodies": ["Upright"]})).unwrap_err().to_string();
        assert!(e.contains("part of `Base`"), "{e}");
        let r = s.execute("geometry.body.remove", &json!({"bodies": ["Base"]})).unwrap();
        assert!(r["warnings"].to_string().contains("Upright"), "{r}");
        let names: Vec<String> = s.design.as_ref().unwrap().bodies.iter().map(|b| b.name.clone()).collect();
        assert_eq!(names, ["Rib"], "{r}");
        // Sections alike in material and kind but not in their formulation: refused.
        let (_d2, mut t) = opened(welded(0.0));
        t.execute("model.material.create", &json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}})).unwrap();
        t.execute("model.set.create", &json!({"name": "b", "geometry": [{"body": "Base"}]})).unwrap();
        t.execute("model.set.create", &json!({"name": "u", "geometry": [{"body": "Upright"}]})).unwrap();
        t.execute("model.section.create", &json!({"name": "B", "set": "b", "material": "Steel", "kind": {"type": "solid"}})).unwrap();
        t.execute(
            "model.section.create",
            &json!({"name": "U", "set": "u", "material": "Steel", "kind": {"type": "solid"}, "formulation": {"incompatible_modes": true}}),
        )
        .unwrap();
        let e = t.execute("geometry.bodies.join", &json!({"bodies": ["Base", "Upright"]})).unwrap_err().to_string();
        assert!(e.contains("differ"), "{e}");
    }

    #[test]
    fn different_materials_and_loose_parts_are_refused() {
        let (_d, mut s) = opened(welded(0.2));
        // 0.2 mm apart: one body of loose pieces, refused.
        let e = s.execute("geometry.bodies.join", &json!({"bodies": ["Upright", "Rib"]})).unwrap_err().to_string();
        assert!(e.contains("loose pieces") && e.contains("Fit Bodies"), "{e}");
        // Steel into aluminium: not one piece.
        for (name, e) in [("Steel", 210000), ("Alu", 70000)] {
            s.execute("model.material.create", &json!({"name": name, "elastic": {"type": "isotropic", "young": e, "poisson": 0.3}})).unwrap();
        }
        s.execute("model.set.create", &json!({"name": "b", "geometry": [{"body": "Base"}]})).unwrap();
        s.execute("model.set.create", &json!({"name": "u", "geometry": [{"body": "Upright"}]})).unwrap();
        s.execute("model.section.create", &json!({"name": "B", "set": "b", "material": "Steel", "kind": {"type": "solid"}})).unwrap();
        s.execute("model.section.create", &json!({"name": "U", "set": "u", "material": "Alu", "kind": {"type": "solid"}})).unwrap();
        let e = s.execute("geometry.bodies.join", &json!({"bodies": ["Base", "Upright"]})).unwrap_err().to_string();
        assert!(e.contains("different materials") && e.contains("Alu") && e.contains("Tie"), "{e}");
        assert!(s.model.joins().is_empty());
    }

    /// A block on a washer on a plate seals the washer's hole into a cavity: the joined body is
    /// one piece with a void (two shells), which is joined; the same block 0.2 mm above the
    /// washer is a loose piece, refused.
    #[test]
    fn parts_that_seal_a_cavity_join_and_a_loose_one_is_refused() {
        let stack = |lift: f64| {
            json!([
                {"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 60, "width": 60, "height": 8, "body_name": "Plate"}},
                {"command": "solid.cylinder", "params": {"base": [30, 30, 8], "axis": "Z", "radius": 12, "height": 3, "body_name": "Washer", "operation": "new"}},
                {"command": "solid.cylinder", "params": {"base": [30, 30, 7], "axis": "Z", "radius": 5, "height": 5, "operation": "cut", "targets": ["Washer"]}},
                {"command": "solid.box", "params": {"corner": [22, 22, 11.0 + lift], "length": 16, "width": 16, "height": 10, "body_name": "Block"}},
            ])
        };
        let (_d, mut s) = super::super::datum::tests::scripted(stack(0.0));
        let r = s.execute("geometry.bodies.join", &json!({"bodies": ["Plate", "Washer", "Block"], "into": "Plate"})).unwrap();
        let body = s.design.as_ref().unwrap().body("Plate").unwrap();
        assert_eq!((body.shells().unwrap(), body.pieces().unwrap()), (2, 1), "{r}");
        let hole = std::f64::consts::PI * 25.0 * 3.0;
        let expected = 60.0 * 60.0 * 8.0 + std::f64::consts::PI * (144.0 - 25.0) * 3.0 + 16.0 * 16.0 * 10.0;
        assert!((r["volume"]["after"].as_f64().unwrap() - expected).abs() < 1e-6 * expected, "{r} (the cavity {hole} mm³ is no material)");
        let (_d, mut s) = super::super::datum::tests::scripted(stack(0.2));
        let e = s.execute("geometry.bodies.join", &json!({"bodies": ["Plate", "Washer", "Block"], "into": "Plate"})).unwrap_err().to_string();
        assert!(e.contains("loose pieces"), "{e}");
    }
}
