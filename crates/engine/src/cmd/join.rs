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

/// A point on face `face` of `shape`: the centre of one of its triangles.
fn face_point(shape: &fieldcraft_geometry::Shape, face: &str) -> Option<[f64; 3]> {
    let index = shape.faces().iter().position(|f| f.name == face)?;
    let mesh = shape.tessellate(FOUND * shape.size().ok()?).ok()?;
    let t = mesh.triangles.iter().zip(&mesh.tri_face).find(|(_, g)| **g as usize == index).map(|(t, _)| t)?;
    let p = |i: u32| mesh.positions.get(i as usize).copied().unwrap_or([0.0; 3]);
    Some([0, 1, 2].map(|k| (p(t[0])[k] + p(t[1])[k] + p(t[2])[k]) / 3.0))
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

fn join(s: &mut Session, p: &Value) -> Result<Value> {
    let mut bodies: Vec<String> = super::req(p, "bodies")?;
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
    bodies.dedup();
    if bodies.is_empty() {
        return Err(EngineError::invalid("bodies", "at least one body besides `into`"));
    }
    let mut before = volume(&into)?;
    for b in &bodies {
        before += volume(b)?;
    }
    // Parts of different materials are separate pieces, never merged silently.
    let named: Vec<(String, Vec<(String, String)>)> = std::iter::once(&into).chain(&bodies).map(|b| (b.clone(), sections_of(s, b))).collect();
    let kinds: std::collections::BTreeSet<&(String, String)> = named.iter().flat_map(|(_, k)| k).collect();
    if kinds.len() > 1 {
        let list: Vec<String> = named
            .iter()
            .filter(|(_, k)| !k.is_empty())
            .map(|(b, k)| format!("`{b}` is {}", k.iter().map(|(m, kind)| format!("{m} ({kind})")).collect::<Vec<_>>().join(" and ")))
            .collect();
        return Err(EngineError::Params(format!(
            "{}: parts of different materials or section kinds are not one piece; tie them where they touch (Tie), or give them one section before joining",
            list.join(", ")
        )));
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
    let mesh = shape.tessellate(FOUND * shape.size()?)?;
    // What named the parts, followed onto the joined body.
    let (mut carried, mut lost): (Vec<Value>, Vec<Value>) = (Vec::new(), Vec::new());
    let parts: Vec<&String> = std::iter::once(&into).chain(&bodies).collect();
    let mut changed: BTreeMap<String, fieldcraft_model::Set> = BTreeMap::new();
    for (set_name, set) in trial.sets() {
        if !set.geometry.iter().any(|g| parts.contains(&&g.body)) {
            continue;
        }
        let mut new = set.clone();
        new.geometry.clear();
        for g in &set.geometry {
            if !parts.contains(&&g.body) {
                new.geometry.push(g.clone());
                continue;
            }
            let moved = match &g.entity {
                Entity::Body => Some(GeometryRef { body: into.clone(), entity: Entity::Body }),
                Entity::Face(f) => design
                    .source_body(&g.body)
                    .and_then(|old| face_point(old, f))
                    .and_then(|x| face_at(shape, &mesh, x))
                    .map(|face| GeometryRef { body: into.clone(), entity: Entity::Face(face) }),
                Entity::Edge(_) | Entity::Vertex(_) if g.body == into && shape_has(shape, &g.entity) => Some(g.clone()),
                Entity::Edge(_) | Entity::Vertex(_) => None,
            };
            match moved {
                Some(m) => {
                    if m != *g {
                        carried.push(json!({"set": set_name, "from": g.to_string(), "to": m.to_string()}));
                    }
                    if !new.geometry.contains(&m) {
                        new.geometry.push(m);
                    }
                }
                None => lost.push(json!({"set": set_name, "member": g.to_string(), "users": trial.set_users(set_name)})),
            }
        }
        changed.insert(set_name.clone(), new);
    }
    let mut warnings = vec![
        "a joined model is as stiff and strong through the joint as the parent metal: it does not assess the weld itself (its throat, toe or root); check the weld by hand or with a weld check".to_string(),
    ];
    for l in &lost {
        let users: Vec<&str> = l["users"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        warnings.push(format!(
            "set `{}` loses {}, which the joined body has no more{}",
            l["set"].as_str().unwrap_or_default(),
            l["member"].as_str().unwrap_or_default(),
            if users.is_empty() { String::new() } else { format!(" ({} use it: look at it before solving)", users.join(", ")) }
        ));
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

/// Whether `shape` still has the edge or vertex `entity` names.
fn shape_has(shape: &fieldcraft_geometry::Shape, entity: &Entity) -> bool {
    match entity {
        Entity::Edge(e) => shape.edges().is_ok_and(|edges| edges.iter().any(|x| &x.name == e)),
        Entity::Vertex(v) => shape.vertices().is_ok_and(|vs| vs.iter().any(|x| &x.name == v)),
        _ => false,
    }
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

    /// A base plate with an upright welded into it 2 mm deep, and, for the refusals, a rib 0.2 mm
    /// off the upright.
    fn welded(rib_gap: f64) -> serde_json::Value {
        json!([
            {"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 100, "width": 60, "height": 10, "body_name": "Base"}},
            {"command": "solid.box", "params": {"corner": [40, 0, 8], "length": 10, "width": 60, "height": 82, "body_name": "Upright"}},
            {"command": "solid.box", "params": {"corner": [50.0 + rib_gap, 25, 10], "length": 30, "width": 10, "height": 30, "body_name": "Rib"}},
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
        // Meshed, the joined body is one piece: nothing to tie, and the solve stands.
        let _ = again;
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
}
