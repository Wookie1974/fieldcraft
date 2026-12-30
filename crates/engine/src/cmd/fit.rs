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
    params: r#"{"body": "Block" (the part that changes), "to": "Base" (the part it should touch, unchanged), "max_gap"?: 1.0 (a length: the largest gap closed; default 0.3 of geometry.check's default size, so what Check Geometry calls near faces), "preview"?: false} — makes `body` touch `to` on the B-rep (fork prototype): each planar face of `body` that faces a planar face of `to` across a gap of at most `max_gap` (parallel and opposite, their areas overlapping seen along the normal) is moved onto it (SolidCraft's Offset Face), and where the two overlap, the overlap is cut out of `body` (Combine, cut, `to` kept). With `preview` nothing changes. Replies `gaps` ([{face, gap, area, volume}]), `overlap` ({volume} or null), `volume` ({before, after, change, change_percent} of `body`), `moved` (the largest face movement), `applied` and `warnings`. Faces of `body` may be named anew: sets on them are listed by the next mesh as stale. One undo step"#,
    form: Some(super::forms::FIT_BODIES),
    kind: CommandKind::Model,
    requires: &[Requirement::Design],
    run: fit,
};

/// Planar within this: every triangle's normal within this of the face's mean (1 − cos).
const PLANAR: f64 = 1e-9; // unit-factors: a cosine difference
/// Opposite within this (1 + cos of the angle between the normals).
const OPPOSITE: f64 = 1e-9; // unit-factors: a cosine difference
/// The default largest gap as a fraction of the smaller body's diagonal: geometry.check's gap
/// fraction (0.3) of its default size (a twentieth of the smallest body's diagonal).
const DEFAULT_GAP: f64 = 0.3 / 20.0; // unit-factors: fractions of a size

/// A planar face of a tessellation: its name, outward unit normal, centroid and triangles.
struct Planar {
    name: String,
    normal: [f64; 3],
    centre: [f64; 3],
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
            out.push(Planar { name: face.name.clone(), normal, centre: c.map(|v| v / area), tris });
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
fn facing_gaps(a: &[Planar], b: &[Planar], skin: f64, max_gap: f64) -> Vec<(String, f64, f64)> {
    let mut out: Vec<(String, f64, f64)> = Vec::new();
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
                out.push((fa.name.clone(), gap, over));
            }
        }
    }
    out
}

fn fit(s: &mut Session, p: &Value) -> Result<Value> {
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
    if overlap.is_some_and(|v| v >= before * (1.0 - 1e-6)) {
        return Err(EngineError::Params(format!(
            "`{body}` lies wholly inside `{to}` (a copy of it, or a part modelled inside it): cutting the overlap would leave nothing; leave `{body}` out of the analysis instead (model.body.leave_out), or fit `{to}` to it"
        )));
    }
    let mut next = (*design).clone();
    let mut warnings = Vec::new();
    if !gaps.is_empty() {
        let moves: Vec<(String, f64)> = gaps.iter().map(|(f, g, _)| (f.clone(), *g)).collect();
        match next.with_faces_offset(&body, &moves)? {
            Ok(d) => next = d,
            Err(why) => return Err(EngineError::Params(format!("the gap between `{body}` and `{to}` cannot be closed: {why}"))),
        }
    }
    if overlap.is_some() {
        match next.with_overlap_cut(&body, &to)? {
            Ok(d) => next = d,
            Err(why) => return Err(EngineError::Params(format!("the overlap of `{body}` with `{to}` cannot be cut out: {why}"))),
        }
    }
    let after = next.source_body(&body).map(|b| b.measure().map(|m| m.volume)).transpose()?.unwrap_or(f64::NAN);
    // What the change should be from what was found: the gaps' slabs added, the overlap taken.
    let expected: f64 = gaps.iter().map(|(_, g, area)| g * area).sum::<f64>() - overlap.unwrap_or(0.0);
    if (after - before - expected).abs() > 0.01 * expected.abs().max(f64::MIN_POSITIVE) {
        warnings.push(format!(
            "`{body}` changed by {} where the gaps and the overlap found make {}: look at the result before going on",
            crate::units::shown_volume(s, after - before),
            crate::units::shown_volume(s, expected)
        ));
    }
    if !preview {
        s.design = Some(std::sync::Arc::new(next));
    }
    let moved = gaps.iter().map(|(_, g, _)| *g).fold(0.0, f64::max);
    Ok(json!({
        "body": body,
        "to": to,
        "gaps": gaps.iter().map(|(f, g, area)| json!({"face": f, "gap": g, "area": area, "volume": g * area})).collect::<Vec<_>>(),
        "overlap": overlap.map(|v| json!({"volume": v})),
        "volume": {"before": before, "after": after, "change": after - before, "change_percent": 100.0 * (after - before) / before},
        "moved": moved,
        "applied": !preview,
        "warnings": warnings,
    }))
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
