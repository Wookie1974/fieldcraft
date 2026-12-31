//! `geometry.faces.similar` (fork prototype, round 42): the faces like one picked face across the
//! design's bodies, for a support or a load on many in one step: the faces on the same plane
//! facing the same way (every foot's underside), or the holes or pins of the same radius. Read
//! only unless `set` names a set to make of them.

use serde_json::{Value, json};

use crate::requirement::Requirement;
use crate::{CommandKind, CommandSpec, EngineError, Result, Session};

pub const SIMILAR: CommandSpec = CommandSpec {
    id: "geometry.faces.similar",
    label: "Select Similar Faces",
    params: r#"{"body": "Foot0", "face": "F1:face:4", "like"?: "auto" | "near" | "parallel", "set"?: "feet"} — the faces of every body of the design like the given one (fork prototype): with "auto" (the default) a plane's faces on the same plane facing the same way, a cylinder's of the same radius on the same side (holes with holes, pins with pins); with "near" those and the faces just off the plane (see `near` below); with "parallel" a plane's faces facing the same way at any height. Replies `faces` ([{body, face}], the given one among them), `count` and `bodies` (how many bodies they lie on), and for a plane `near` and a warning: faces facing the same way just off its plane (within 0.3 of a twentieth of the body's size), left out; with `set`, also makes a set of them by geometry (replacing one of that name)"#,
    form: Some(super::forms::SIMILAR_FACES),
    kind: CommandKind::Model,
    requires: &[Requirement::Design],
    run: similar,
};

/// The planar faces facing the same way as `face` of `shapes[index]` within [`NEAR`] of its
/// body's size off its plane, not in `found`: (body, face, offset along its normal).
fn near_faces(
    shapes: &[&fieldcraft_geometry::Shape],
    index: usize,
    face: &str,
    found: &[(usize, String)],
    largest: f64,
) -> Result<Vec<(usize, String, f64)>> {
    let parallel =
        fieldcraft_geometry::recognise::similar_faces(shapes, index, face, fieldcraft_geometry::recognise::Likeness::Parallel, SAME * largest)?;
    let Some(seed) = shapes.get(index).and_then(|b| plane_offset(b, face)) else { return Ok(Vec::new()) };
    let limit = NEAR * shapes.get(index).and_then(|b| b.size().ok()).unwrap_or(0.0);
    Ok(parallel
        .into_iter()
        .filter(|x| !found.contains(x))
        .filter_map(|(b, f)| {
            let d = plane_offset(shapes.get(b)?, &f)? - seed;
            (d.abs() <= limit).then_some((b, f, d))
        })
        .collect())
}

/// A face's plane offset along its own outward normal, when it is planar.
fn plane_offset(shape: &fieldcraft_geometry::Shape, face: &str) -> Option<f64> {
    let i = shape.faces().iter().position(|f| f.name == face)?;
    match shape.face_surfaces().ok()?.get(i).copied().flatten()? {
        fieldcraft_geometry::FaceSurface::Plane { normal, point } => Some(normal[0] * point[0] + normal[1] * point[1] + normal[2] * point[2]),
        _ => None,
    }
}

/// "Near" as Check Geometry's default gap: 0.3 of a twentieth of the body's size.
const NEAR: f64 = 0.3 / 20.0;

/// Positions and radii alike within this fraction of the largest body's size: rounding only.
const SAME: f64 = 1e-6; // unit-factors: relative to a size

fn similar(s: &mut Session, p: &Value) -> Result<Value> {
    let body: String = super::req(p, "body")?;
    let face: String = super::req(p, "face")?;
    let asked: Option<String> = super::opt(p, "like")?;
    let take_near = asked.as_deref() == Some("near");
    let like = match asked.as_deref() {
        None | Some("auto") | Some("near") => fieldcraft_geometry::recognise::Likeness::Auto,
        Some("parallel") => fieldcraft_geometry::recognise::Likeness::Parallel,
        Some(_) => return Err(EngineError::invalid("like", "`auto`, `near` or `parallel`")),
    };
    let design = s.design.clone().ok_or_else(|| EngineError::Params("open a design first".into()))?;
    let shapes: Vec<&fieldcraft_geometry::Shape> = design.bodies.iter().collect();
    let index = shapes.iter().position(|b| b.name == body).ok_or_else(|| EngineError::Params(format!("the open design has no body `{body}`")))?;
    let largest = shapes.iter().filter_map(|b| b.size().ok()).fold(0.0, f64::max);
    let mut found = fieldcraft_geometry::recognise::similar_faces(&shapes, index, &face, like, SAME * largest)?;
    if take_near {
        found.extend(near_faces(&shapes, index, &face, &found, largest)?.into_iter().map(|(b, f, _)| (b, f)));
    }
    let faces: Vec<Value> = found.iter().filter_map(|(b, f)| shapes.get(*b).map(|sh| json!({"body": sh.name, "face": f}))).collect();
    let bodies = found.iter().map(|(b, _)| *b).collect::<std::collections::BTreeSet<_>>().len();
    let mut out = json!({"faces": faces, "count": faces.len(), "bodies": bodies});
    // Faces facing the same way just off the plane (within what Check Geometry calls near): most
    // often a part that sank or floats a little, left out of the selection; named, not dropped.
    if like == fieldcraft_geometry::recognise::Likeness::Auto && !take_near {
        let near_limit = NEAR * shapes.get(index).and_then(|b| b.size().ok()).unwrap_or(0.0);
        let near: Vec<Value> = near_faces(&shapes, index, &face, &found, largest)?
            .into_iter()
            .filter_map(|(b, f, d)| shapes.get(b).map(|sh| json!({"body": sh.name, "face": f, "off": d})))
            .collect();
        if !near.is_empty() {
            out["warnings"] = json!([format!(
                "{} more faces face the same way within {} of this plane and are left out: {}; a part that sank or floats a little? `like: parallel` takes them, or fit them first",
                near.len(),
                crate::units::shown_length(s, near_limit),
                near.iter()
                    .take(8)
                    .map(|n| format!(
                        "`{}` {} {}",
                        n["body"].as_str().unwrap_or(""),
                        if n["off"].as_f64().unwrap_or(0.0) > 0.0 { "above by" } else { "below by" },
                        crate::units::shown_length(s, n["off"].as_f64().unwrap_or(0.0).abs())
                    ))
                    .collect::<Vec<_>>()
                    .join(", ")
            )]);
            out["near"] = json!(near);
        }
    }
    if let Some(name) = super::opt::<String>(p, "set")? {
        if s.model.sets().contains_key(&name) {
            s.model.remove_set(&name)?;
        }
        let create = crate::find_command("model.set.create").ok_or_else(|| EngineError::Params("no model.set.create".into()))?;
        (create.run)(s, &json!({"name": name, "geometry": faces}))?;
        out["set"] = json!(name);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    /// Four feet on a plate: one foot's underside finds all four (and not the plate's top, which
    /// faces the other way); one bolt hole finds the four of its size and not the larger one.
    #[test]
    fn similar_faces_across_bodies() {
        let mut script =
            vec![json!({"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 200, "width": 100, "height": 10, "body_name": "Plate"}})];
        for (k, x) in [10.0, 60.0, 110.0, 160.0].into_iter().enumerate() {
            script.push(json!({"command": "solid.box", "params": {"corner": [x, 10, 10], "length": 30, "width": 30, "height": 8, "body_name": format!("Foot{k}")}}));
        }
        for (x, r) in [(20.0, 3.0), (80.0, 3.0), (120.0, 3.0), (180.0, 3.0), (100.0, 5.0)] {
            script.push(json!({"command": "solid.cylinder", "params": {"base": [x, 70, -1], "radius": r, "height": 12, "axis": "Z", "operation": "cut", "targets": ["Plate"]}}));
        }
        let (_d, mut s) = super::super::datum::tests::scripted(serde_json::Value::Array(script));
        let foot = s.design.as_ref().unwrap().body("Foot0").unwrap();
        let surfaces = foot.face_surfaces().unwrap();
        let under = foot
            .faces()
            .iter()
            .zip(&surfaces)
            .find(|(_, x)| matches!(x, Some(fieldcraft_geometry::FaceSurface::Plane { normal, .. }) if normal[2] < -0.9))
            .map(|(f, _)| f.name.clone())
            .unwrap();
        let r = s.execute("geometry.faces.similar", &json!({"body": "Foot0", "face": under, "set": "feet"})).unwrap();
        assert_eq!((r["count"].clone(), r["bodies"].clone()), (json!(4), json!(4)), "{r}");
        assert_eq!(s.model.set("feet").unwrap().geometry.len(), 4);
        let plate = s.design.as_ref().unwrap().body("Plate").unwrap();
        let hole = plate
            .faces()
            .iter()
            .zip(plate.face_surfaces().unwrap())
            .find(|(_, x)| matches!(x, Some(fieldcraft_geometry::FaceSurface::Cylinder { radius, .. }) if (*radius - 3.0).abs() < 1e-9))
            .map(|(f, _)| f.name.clone())
            .unwrap();
        let r = s.execute("geometry.faces.similar", &json!({"body": "Plate", "face": hole})).unwrap();
        let n = r["count"].as_u64().unwrap();
        // Four holes of radius 3 (each wall one face or two halves).
        assert!(n == 4 || n == 8, "{r}");
    }
}
