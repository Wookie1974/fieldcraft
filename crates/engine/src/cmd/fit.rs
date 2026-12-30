//! `geometry.bodies.fit` (fork prototype, round 38): two parts that should touch made to touch,
//! on the B-rep, with what changed said: a small gap closed by moving the facing planar faces of
//! the body onto the other's, an overlap cut out of the body. `preview` says what would change
//! without changing anything. One undo step.
//!
//! The faces that face each other across a gap are found on the tessellations: planar faces of
//! the two bodies that are parallel and opposite, within `max_gap` of each other, whose areas
//! overlap seen along their normal. The overlap is the kernel's boolean intersection
//! ([`fieldcraft_geometry::check::interference`], thicker than a skin of its tolerance).

use fieldcraft_geometry::{Shape, SurfaceMesh};
use serde_json::{Value, json};

use crate::requirement::Requirement;
use crate::{CommandKind, CommandSpec, EngineError, Result, Session};

pub const FIT: CommandSpec = CommandSpec {
    id: "geometry.bodies.fit",
    label: "Fit Bodies",
    params: r#"{"all"?: true (every pair Check Geometry would show: the overlapping ones and those within the largest gap, each the smaller body fitted to the larger, the refusals listed in `refused`) or "body": "Block" (the part that changes), "to": "Base" (the part it should touch, unchanged), "max_gap"?: 1.0 (a length: the largest gap closed; default 0.3 of geometry.check's default size, so what Check Geometry calls near faces), "preview"?: false, "name"?: "Fit1"} — makes `body` touch `to` on the B-rep (fork prototype): each planar face of `body` that faces a planar face of `to` across a gap of at most `max_gap` (parallel and opposite, their areas overlapping seen along the normal) is moved onto it (SolidCraft's Offset Face), and where the two overlap, the overlap is cut out of `body` (Combine, cut, `to` kept). With `preview` nothing changes. Replies `gaps` ([{face, gap, area, volume}]), `overlap` ({volume} or null), `volume` ({before, after, change, change_percent} of `body`), `moved` (the largest face movement), `applied` and `warnings`. The fit is kept in the model (saved with it, applied again whenever the design is opened or cut; the same name again replaces it); `body`'s mesh goes and sets on its faces are listed in `stale_sets`. One undo step"#,
    form: Some(super::forms::FIT_BODIES),
    kind: CommandKind::Model,
    requires: &[Requirement::Design],
    run: fit,
};

pub const REMOVE: CommandSpec = CommandSpec {
    id: "geometry.body.remove",
    label: "Remove Body",
    params: r#"{"bodies": ["Bracket copy"]} — takes bodies of the design out of the model (fork prototype): a duplicate, a stray speck, a part the analysis does not need. They are left out of every mesh, check and picture as if they were not in the file, kept so in the model (saved with it, applied again on opening); their meshes go, and they leave every set as Leave Out does. Replies `removed`, `used_by` (what named them: the sets changed, the sets left empty and kept because a definition still uses them, with those definitions, and the sections removed with an empty set) and `stale_sets`. geometry.body.restore brings them back; one undo step"#,
    form: Some(super::forms::REMOVE_BODY),
    kind: CommandKind::Model,
    requires: &[Requirement::Design],
    run: remove,
};

pub const RESTORE: CommandSpec = CommandSpec {
    id: "geometry.body.restore",
    label: "Restore Body",
    params: r#"{"bodies": ["Bracket copy"]} — brings bodies taken out with geometry.body.remove back into the model (fork prototype); they are unmeshed and in no set. One undo step"#,
    form: Some(super::forms::REMOVE_BODY),
    kind: CommandKind::Model,
    requires: &[Requirement::Design],
    run: restore,
};

fn remove(s: &mut Session, p: &Value) -> Result<Value> {
    let bodies: Vec<String> = super::req(p, "bodies")?;
    if bodies.is_empty() {
        return Err(EngineError::invalid("bodies", "one body at least"));
    }
    let design = s.design.clone().ok_or_else(|| EngineError::Params("open a design first".into()))?;
    for b in &bodies {
        if design.source_body(b).is_none() {
            return Err(EngineError::Params(format!("the open design has no body `{b}`")));
        }
    }
    // What named them: their meshes and sets go as Leave Out takes them (a body never meshed has
    // nothing to clear, but its sets still name it by geometry).
    let mut used_by = json!({});
    let leave = crate::find_command("model.body.leave_out").ok_or_else(|| EngineError::Params("no model.body.leave_out".into()))?;
    match (leave.run)(s, &json!({"bodies": bodies})) {
        Ok(r) => {
            for k in ["sets_changed", "sets_removed", "sections_removed", "kept"] {
                used_by[k] = r[k].clone();
            }
        }
        Err(e) if e.to_string().starts_with("no mesh on") => {
            let named: Vec<String> =
                s.model.sets().iter().filter(|(_, x)| x.geometry.iter().any(|g| bodies.contains(&g.body))).map(|(n, _)| n.clone()).collect();
            for name in &named {
                if let Some(mut set) = s.model.set(name).cloned() {
                    set.geometry.retain(|g| !bodies.contains(&g.body));
                    if set.geometry.is_empty() && set.nodes.is_empty() && set.elements.is_empty() && set.faces.is_empty() && set.edges.is_empty() {
                        used_by["kept"] = json!(named);
                        continue;
                    }
                    s.model.replace_set(name, set)?;
                }
            }
            used_by["sets_changed"] = json!(named);
        }
        Err(e) => return Err(e),
    }
    for b in &bodies {
        s.model.remove_body(b)?;
    }
    let reply = json!({"removed": bodies, "used_by": used_by});
    super::virtual_faces::reapply(s, &[], &bodies, reply)
}

fn restore(s: &mut Session, p: &Value) -> Result<Value> {
    let bodies: Vec<String> = super::req(p, "bodies")?;
    for b in &bodies {
        s.model.restore_body(b)?;
    }
    let reply = json!({"restored": bodies});
    super::virtual_faces::reapply(s, &[], &[], reply)
}

/// Planar within this: every triangle's normal within this of the face's mean (1 − cos).
const PLANAR: f64 = 1e-9; // unit-factors: a cosine difference
/// An overlap within this fraction of the body's volume is the whole body.
const WHOLE: f64 = 1e-6; // unit-factors: a fraction of a volume
/// Opposite within this (1 + cos of the angle between the normals).
const OPPOSITE: f64 = 1e-9; // unit-factors: a cosine difference
/// The default largest gap as a fraction of the smaller body's diagonal: geometry.check's gap
/// fraction (0.3) of its default size (a twentieth of the smallest body's diagonal).
const DEFAULT_GAP: f64 = 0.3 / 20.0;

/// A planar face of a tessellation: its name, outward unit normal, centroid and triangles.
struct Planar {
    name: String,
    normal: [f64; 3],
    centre: [f64; 3],
    area: f64,
    tris: Vec<[[f64; 3]; 3]>,
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// The planar faces of `shape`, from its tessellation `mesh`.
fn planar_faces(shape: &Shape, mesh: &SurfaceMesh) -> Vec<Planar> {
    let names = shape.faces();
    let mut out = Vec::new();
    for (index, face) in names.iter().enumerate() {
        let mut tris = Vec::new();
        let (mut n, mut c, mut area) = ([0.0; 3], [0.0; 3], 0.0);
        for (t, g) in mesh.triangles.iter().zip(&mesh.tri_face) {
            if *g as usize != index {
                continue;
            }
            let p = |i: u32| mesh.positions.get(i as usize).copied().unwrap_or([0.0; 3]);
            let tri = [p(t[0]), p(t[1]), p(t[2])];
            let x = cross(sub(tri[1], tri[0]), sub(tri[2], tri[0]));
            let a = 0.5 * dot(x, x).sqrt();
            for k in 0..3 {
                n[k] += 0.5 * x[k];
                c[k] += a * (tri[0][k] + tri[1][k] + tri[2][k]) / 3.0;
            }
            area += a;
            tris.push(tri);
        }
        let len = dot(n, n).sqrt();
        if !(area > 0.0 && len > 0.0) {
            continue;
        }
        let normal = n.map(|v| v / len);
        let flat = tris.iter().all(|t| {
            let x = cross(sub(t[1], t[0]), sub(t[2], t[0]));
            let l = dot(x, x).sqrt();
            l == 0.0 || 1.0 - dot(x, normal) / l <= PLANAR
        });
        if flat {
            out.push(Planar { name: face.name.clone(), normal, centre: c.map(|v| v / area), area, tris });
        }
    }
    out
}

/// Whether `p` projected along `n` onto triangle `t` falls inside it.
fn inside(p: [f64; 3], t: &[[f64; 3]; 3], n: [f64; 3]) -> bool {
    let side = |a: [f64; 3], b: [f64; 3]| dot(cross(sub(b, a), sub(p, a)), n);
    let s = [side(t[0], t[1]), side(t[1], t[2]), side(t[2], t[0])];
    s.iter().all(|v| *v >= 0.0) || s.iter().all(|v| *v <= 0.0)
}

/// The faces of `a` facing faces of `b` across a gap in (`skin`, `max_gap`]: (face, gap, area of
/// `a`'s face seen over `b`'s).
fn facing_gaps(a: &[Planar], b: &[Planar], skin: f64, max_gap: f64) -> Vec<(String, f64, f64, f64)> {
    let mut out: Vec<(String, f64, f64, f64)> = Vec::new();
    for fa in a {
        for fb in b {
            if 1.0 + dot(fa.normal, fb.normal) > OPPOSITE {
                continue;
            }
            let gap = dot(sub(fb.centre, fa.centre), fa.normal);
            if !(gap > skin && gap <= max_gap) {
                continue;
            }
            // How much of `fa` lies over `fb`: its triangles whose centres project into `fb`.
            let over: f64 = fa
                .tris
                .iter()
                .filter(|t| {
                    let c = [0, 1, 2].map(|k| (t[0][k] + t[1][k] + t[2][k]) / 3.0);
                    fb.tris.iter().any(|u| inside(c, u, fa.normal))
                })
                .map(|t| {
                    let x = cross(sub(t[1], t[0]), sub(t[2], t[0]));
                    0.5 * dot(x, x).sqrt()
                })
                .sum();
            if over > 0.0 && !out.iter().any(|(f, ..)| *f == fa.name) {
                out.push((fa.name.clone(), gap, over, fa.area));
            }
        }
    }
    out
}

/// Every pair of bodies the check would show: those that overlap (the smaller fitted to the
/// larger), and those whose boxes come within the largest gap without overlapping (the smaller to
/// the larger); each fitted as one call would, the refusals listed.
fn fit_all(s: &mut Session, p: &Value) -> Result<Value> {
    let design = s.design.clone().ok_or_else(|| EngineError::Params("open a design first".into()))?;
    let bodies: Vec<&Shape> = design.bodies.iter().collect();
    let mut pairs: Vec<(String, String)> = Vec::new();
    for f in fieldcraft_geometry::check::interference(&bodies)?.findings.iter().filter(|f| f.value > f.limit) {
        if let Some(other) = &f.other_body {
            pairs.push((f.body.clone(), other.clone()));
        }
    }
    let boxes: Vec<(String, [f64; 3], [f64; 3], f64)> =
        bodies.iter().filter_map(|b| b.measure().ok().map(|m| (b.name.clone(), m.bbox_min, m.bbox_max, b.size().unwrap_or(f64::NAN)))).collect();
    for (i, a) in boxes.iter().enumerate() {
        for b in boxes.get(i + 1..).unwrap_or_default() {
            let max_gap: f64 = super::opt(p, "max_gap")?.unwrap_or(DEFAULT_GAP * a.3.min(b.3));
            // The gap between the boxes along each axis (negative where they overlap).
            let apart = (0..3).map(|k| (b.1[k] - a.2[k]).max(a.1[k] - b.2[k])).fold(f64::MIN, f64::max);
            let (small, large) = if a.3 <= b.3 { (&a.0, &b.0) } else { (&b.0, &a.0) };
            if apart > 0.0 && apart <= max_gap && !pairs.iter().any(|(x, y)| (x == small && y == large) || (x == large && y == small)) {
                pairs.push((small.clone(), large.clone()));
            }
        }
    }
    let (mut fitted, mut refused) = (Vec::new(), Vec::new());
    for (body, to) in pairs.into_iter().take(MAX_FITS_AT_ONCE) {
        let mut one = json!({"body": body, "to": to});
        for k in ["max_gap", "preview"] {
            if let Some(v) = p.get(k) {
                one[k] = v.clone();
            }
        }
        match fit(s, &one) {
            Ok(r) => fitted.push(json!({"body": body, "to": to, "name": r["name"], "change": r["volume"]["change"], "warnings": r["warnings"]})),
            Err(e) => refused.push(json!({"body": body, "to": to, "reason": e.to_string()})),
        }
    }
    Ok(json!({"fitted": fitted, "refused": refused}))
}

/// Most pairs one `all` fits.
const MAX_FITS_AT_ONCE: usize = 1000;

fn fit(s: &mut Session, p: &Value) -> Result<Value> {
    if super::opt::<bool>(p, "all")?.unwrap_or(false) {
        return fit_all(s, p);
    }
    let body: String = super::req(p, "body")?;
    let to: String = super::req(p, "to")?;
    let preview: bool = super::opt(p, "preview")?.unwrap_or(false);
    if body == to {
        return Err(EngineError::invalid("to", "another body than `body`"));
    }
    let design = s.design.clone().ok_or_else(|| EngineError::Params("open a design first".into()))?;
    let named = |n: &str| design.source_body(n).ok_or_else(|| EngineError::Params(format!("the open design has no body `{n}`")));
    let (a, b) = (named(&body)?, named(&to)?);
    let (size_a, size_b) = (a.size()?, b.size()?);
    let max_gap: f64 = super::opt(p, "max_gap")?.unwrap_or(DEFAULT_GAP * size_a.min(size_b));
    if !(max_gap.is_finite() && max_gap > 0.0) {
        return Err(EngineError::invalid("max_gap", "a length above 0"));
    }
    let tol = |size: f64| fieldcraft_mesh::DEFAULT_RELATIVE_TOLERANCE * size;
    let (mesh_a, mesh_b) = (a.tessellate(tol(size_a))?, b.tessellate(tol(size_b))?);
    // Faces closer than the tessellations' weld distance (twice the kernel's tolerance) touch.
    let skin = mesh_a.weld_distance.max(mesh_b.weld_distance);
    let gaps = facing_gaps(&planar_faces(a, &mesh_a), &planar_faces(b, &mesh_b), skin, max_gap);
    let interference = fieldcraft_geometry::check::interference(&[a, b])?;
    let overlap = interference.findings.iter().find(|f| f.value > f.limit).map(|f| f.value);
    if gaps.is_empty() && overlap.is_none() {
        return Err(EngineError::Params(format!(
            "`{body}` and `{to}` neither overlap nor face each other across a gap of at most {}: nothing to fit",
            crate::units::shown_length(s, max_gap)
        )));
    }
    let before = a.measure()?.volume;
    // A body wholly inside the other is a copy, or a part modelled inside another: nothing of it
    // would be left to fit.
    if overlap.is_some_and(|v| v >= before * (1.0 - WHOLE)) {
        return Err(EngineError::Params(format!(
            "`{body}` lies wholly inside `{to}` (a copy of it, or a part modelled inside it): cutting the overlap would leave nothing; leave `{body}` out of the analysis instead (model.body.leave_out), or fit `{to}` to it"
        )));
    }
    // The fit is kept in the model and applied with the design's other changes whenever it is
    // built (datum::partitioned): saved with the model, and there again when it is opened.
    let name: String = super::opt(p, "name")?
        .unwrap_or_else(|| (1..).map(|k| format!("Fit{k}")).find(|n| s.model.fits().iter().all(|f| &f.name != n)).unwrap_or_else(|| "Fit".into()));
    let si = |mm: f64| crate::units::geometry().to_si(fieldcraft_model::units::Quantity::Length, mm).unwrap_or(f64::NAN);
    let fit = fieldcraft_model::BodyFit {
        name: name.clone(),
        body: body.clone(),
        to: to.clone(),
        offsets: gaps.iter().map(|(f, g, _, _)| fieldcraft_model::FaceOffset { face: f.clone(), distance: si(*g) }).collect(),
        cut: overlap.is_some(),
    };
    let mut trial = s.model.clone();
    trial.set_fit(fit)?;
    let fitted = super::datum::partitioned(&design, &trial)?;
    if let Some(e) = fitted.errors.iter().find(|e| e.feature == format!("fit {name}")) {
        return Err(EngineError::Params(format!("`{body}` cannot be fitted to `{to}`: {}", e.message)));
    }
    let after = fitted.source_body(&body).map(|b| b.measure().map(|m| m.volume)).transpose()?.unwrap_or(f64::NAN);
    let mut warnings = Vec::new();
    // What the change should be from what was found: the gaps' slabs added, the overlap taken.
    // The whole face moves, not only the part over the other body.
    let expected: f64 = gaps.iter().map(|(_, g, _, face)| g * face).sum::<f64>() - overlap.unwrap_or(0.0);
    if (after - before - expected).abs() > 0.01 * expected.abs().max(f64::MIN_POSITIVE) {
        warnings.push(format!(
            "`{body}` changed by {} where the gaps and the overlap found make {}: look at the result before going on",
            crate::units::shown_volume(s, after - before),
            crate::units::shown_volume(s, expected)
        ));
    }
    let mut reply = json!({});
    if !preview {
        s.model = trial;
        reply = super::virtual_faces::reapply(s, &[format!("fit {name}")], std::slice::from_ref(&body), reply)?;
    }
    let moved = gaps.iter().map(|(_, g, _, _)| *g).fold(0.0, f64::max);
    let mut out = json!({
        "name": name,
        "body": body,
        "to": to,
        "gaps": gaps.iter().map(|(f, g, area, face)| json!({"face": f, "gap": g, "area": area, "face_area": face, "volume": g * face})).collect::<Vec<_>>(),
        "overlap": overlap.map(|v| json!({"volume": v})),
        "volume": {"before": before, "after": after, "change": after - before, "change_percent": 100.0 * (after - before) / before},
        "moved": moved,
        "applied": !preview,
        "warnings": warnings,
    });
    // What reapplying cleared (the body's mesh) and the sets it left stale.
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

    fn opened(script: serde_json::Value) -> (crate::tests::TempDir, crate::Session) {
        let (_d, mut native) = super::super::datum::tests::scripted(script);
        let dir = crate::tests::TempDir::new();
        let path = dir.path().join("a.step");
        native.execute("geometry.export.step", &json!({"path": path.to_str().unwrap()})).unwrap();
        let mut s = crate::Session::default();
        s.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).unwrap();
        s.execute("geometry.open", &json!({"path": path.to_str().unwrap()})).unwrap();
        (dir, s)
    }

    fn plate_and_block(z: f64) -> serde_json::Value {
        json!([
            {"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 100, "width": 60, "height": 10, "body_name": "Base"}},
            {"command": "solid.box", "params": {"corner": [40, 0, z], "length": 20, "width": 60, "height": 40, "body_name": "Block"}},
        ])
    }

    fn volume(s: &crate::Session, body: &str) -> f64 {
        s.design.as_ref().unwrap().source_body(body).unwrap().measure().unwrap().volume
    }

    /// A 0.1 mm gap: the preview says the block's bottom moves 0.1 mm (120 mm³) and changes
    /// nothing; fitting moves it, the plate stays, and undo brings the gap back.
    #[test]
    fn a_gap_is_closed_with_its_volume_said_and_undone() {
        let (_d, mut s) = opened(plate_and_block(10.1));
        let (block, base) = (volume(&s, "Block"), volume(&s, "Base"));
        let r = s.execute("geometry.bodies.fit", &json!({"body": "Block", "to": "Base", "preview": true})).unwrap();
        assert_eq!(r["gaps"].as_array().map(Vec::len), Some(1), "{r}");
        assert!((r["gaps"][0]["gap"].as_f64().unwrap() - 0.1).abs() < 1e-6, "{r}");
        assert!((r["volume"]["change"].as_f64().unwrap() - 120.0).abs() < 1e-3, "{r}");
        assert_eq!(volume(&s, "Block"), block, "a preview changes nothing");
        s.execute("geometry.bodies.fit", &json!({"body": "Block", "to": "Base"})).unwrap();
        assert!((volume(&s, "Block") - block - 120.0).abs() < 1e-3);
        assert_eq!(volume(&s, "Base"), base);
        let c = s.execute("geometry.check", &json!({})).unwrap();
        assert_eq!(c["counts"]["interference"], 0, "{c}");
        s.execute("edit.undo", &json!({})).unwrap();
        assert_eq!(volume(&s, "Block"), block, "undo brings the gap back");
    }

    /// The fit is kept in the model: saved, opened again, and the block is fitted again from
    /// the STEP file (its mesh made after the fit sees the closed gap).
    #[test]
    fn a_fit_survives_save_and_open() {
        let (d, mut s) = opened(plate_and_block(10.1));
        let block = volume(&s, "Block");
        let r = s.execute("geometry.bodies.fit", &json!({"body": "Block", "to": "Base"})).unwrap();
        assert_eq!(r["name"], "Fit1", "{r}");
        assert_eq!(s.model.fits().len(), 1);
        let path = d.path().join("fitted.fieldcraft");
        s.execute("file.save", &json!({"path": path.to_str().unwrap()})).unwrap();
        let mut again = crate::Session::default();
        again.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
        assert_eq!(again.model.fits(), s.model.fits());
        assert!((volume(&again, "Block") - block - 120.0).abs() < 1e-3, "the gap is closed again on opening");
        let c = again.execute("geometry.check", &json!({})).unwrap();
        assert_eq!(c["counts"]["interference"], 0, "{c}");
    }

    /// Two fits of one body add up: the block closed onto the base below it, then onto a wall
    /// 0.2 mm beside it; both are in the block, and kept on opening.
    #[test]
    fn a_second_fit_on_the_same_body_adds_to_the_first() {
        let (d, mut s) = opened(json!([
            {"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 100, "width": 60, "height": 10, "body_name": "Base"}},
            {"command": "solid.box", "params": {"corner": [40, 0, 10.1], "length": 20, "width": 60, "height": 40, "body_name": "Block"}},
            {"command": "solid.box", "params": {"corner": [60.2, 0, 10], "length": 10, "width": 60, "height": 40, "body_name": "Wall"}},
        ]));
        let block = volume(&s, "Block");
        s.execute("geometry.bodies.fit", &json!({"body": "Block", "to": "Base"})).unwrap();
        let r = s.execute("geometry.bodies.fit", &json!({"body": "Block", "to": "Wall"})).unwrap();
        assert_eq!(r["name"], "Fit2", "{r}");
        // +0.1 × 20 × 60 below, then +0.2 × 60 × 40.1 (the block's side after the first fit).
        let expected = block + 120.0 + 0.2 * 60.0 * 40.1;
        assert!((volume(&s, "Block") - expected).abs() < 1e-3, "{} vs {expected}", volume(&s, "Block"));
        let path = d.path().join("two.fieldcraft");
        s.execute("file.save", &json!({"path": path.to_str().unwrap()})).unwrap();
        let mut again = crate::Session::default();
        again.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
        assert!((volume(&again, "Block") - expected).abs() < 1e-3, "both fits again on opening");
    }

    /// A duplicate is taken out: gone from the design and the check, its set left with the
    /// others' geometry, kept out on opening; restore brings it back, and so does undo.
    #[test]
    fn a_duplicate_is_removed_and_restored() {
        let (d, mut s) = opened(json!([
            {"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 100, "width": 60, "height": 10, "body_name": "Base"}},
            {"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 100, "width": 60, "height": 10, "body_name": "Copy"}},
        ]));
        s.execute("model.set.create", &json!({"name": "all", "geometry": [{"body": "Base"}, {"body": "Copy"}]})).unwrap();
        let r = s.execute("geometry.body.remove", &json!({"bodies": ["Copy"]})).unwrap();
        assert_eq!(r["used_by"]["sets_changed"], json!(["all"]), "{r}");
        assert!(s.design.as_ref().unwrap().body("Copy").is_none());
        assert_eq!(s.model.set("all").unwrap().geometry.len(), 1);
        let c = s.execute("geometry.check", &json!({})).unwrap();
        assert_eq!(c["counts"]["interference"], 0, "{c}");
        let path = d.path().join("removed.fieldcraft");
        s.execute("file.save", &json!({"path": path.to_str().unwrap()})).unwrap();
        let mut again = crate::Session::default();
        again.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
        assert!(again.design.as_ref().unwrap().body("Copy").is_none(), "still out on opening");
        s.execute("edit.undo", &json!({})).unwrap();
        assert!(s.design.as_ref().unwrap().body("Copy").is_some(), "undo brings it back");
        s.execute("edit.redo", &json!({})).unwrap();
        s.execute("geometry.body.restore", &json!({"bodies": ["Copy"]})).unwrap();
        assert!(s.design.as_ref().unwrap().body("Copy").is_some(), "restore brings it back");
    }

    /// The design without its fits is the one before them, and a detail removed after a fit
    /// keeps the fit.
    #[test]
    fn a_fit_stays_under_a_later_detail_removal() {
        let (_d, mut s) = opened(plate_and_block(9.8));
        let block = volume(&s, "Block");
        s.execute("geometry.bodies.fit", &json!({"body": "Block", "to": "Base"})).unwrap();
        let unfitted = s.design.as_deref().unwrap().unfitted();
        assert!((unfitted.source_body("Block").unwrap().measure().unwrap().volume - block).abs() < 1e-6);
        s.execute("geometry.defeature.remove", &json!({"body": "Base", "groups": [["F1:face:0"]]})).ok();
        assert!((volume(&s, "Block") - (block - 240.0)).abs() < 1e-3, "the fit is still there");
    }

    /// Every pair in one call: a block into the plate and one above it are both fitted; a beam
    /// whose whole bottom face moves says no false alarm.
    #[test]
    fn every_pair_the_check_shows_is_fitted_in_one_call() {
        let (_d, mut s) = opened(json!([
            {"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 100, "width": 60, "height": 10, "body_name": "Base"}},
            {"command": "solid.box", "params": {"corner": [10, 0, 9.8], "length": 20, "width": 60, "height": 30, "body_name": "Left"}},
            {"command": "solid.box", "params": {"corner": [70, 0, 10.1], "length": 20, "width": 60, "height": 30, "body_name": "Right"}},
        ]));
        let r = s.execute("geometry.bodies.fit", &json!({"all": true})).unwrap();
        assert_eq!(r["fitted"].as_array().map(Vec::len), Some(2), "{r}");
        assert!(r["fitted"].as_array().unwrap().iter().all(|f| f["warnings"] == json!([])), "{r}");
        let c = s.execute("geometry.check", &json!({})).unwrap();
        assert_eq!(c["counts"]["interference"], 0, "{c}");
    }

    /// A 0.2 mm overlap: cut out of the block (240 mm³ less), the plate unchanged, no overlap left.
    #[test]
    fn an_overlap_is_cut_out_of_the_body() {
        let (_d, mut s) = opened(plate_and_block(9.8));
        let block = volume(&s, "Block");
        let r = s.execute("geometry.bodies.fit", &json!({"body": "Block", "to": "Base"})).unwrap();
        assert!((r["overlap"]["volume"].as_f64().unwrap() - 240.0).abs() < 1e-3, "{r}");
        assert!((volume(&s, "Block") - (block - 240.0)).abs() < 1e-3);
        assert_eq!(r["warnings"], json!([]), "{r}");
        let c = s.execute("geometry.check", &json!({})).unwrap();
        assert_eq!(c["counts"]["interference"], 0, "{c}");
    }

    /// A body wholly inside the other is not cut away: the reply says to leave it out.
    #[test]
    fn a_copy_inside_the_other_is_not_cut_away() {
        let (_d, mut s) = opened(json!([
            {"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 100, "width": 60, "height": 10, "body_name": "Base"}},
            {"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 100, "width": 60, "height": 10, "body_name": "Copy"}},
        ]));
        let e = s.execute("geometry.bodies.fit", &json!({"body": "Copy", "to": "Base"})).unwrap_err().to_string();
        assert!(e.contains("wholly inside") && e.contains("leave"), "{e}");
    }

    /// Parts that touch, or are far apart, have nothing to fit.
    #[test]
    fn touching_parts_have_nothing_to_fit() {
        let (_d, mut s) = opened(plate_and_block(10.0));
        let e = s.execute("geometry.bodies.fit", &json!({"body": "Block", "to": "Base"})).unwrap_err().to_string();
        assert!(e.contains("nothing to fit"), "{e}");
    }
}
