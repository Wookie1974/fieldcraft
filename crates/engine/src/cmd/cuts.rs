//! Suggested cuts for a brick mesh (fork prototype, round 30): planes that set each hole running
//! across a part's own direction in a slab of its own, so every cell runs one way and
//! Partitioned Mesh can sweep it. The part's shape is never changed: the suggestions are datum
//! planes the user sees, moves or deletes, and `mesh.cuts.accept` partitions by them (in memory,
//! as `geometry.partition`). Cuts at concave edges and fillets are the automatic route of #1265
//! and are not suggested here.
//!
//! The rule (for a body whose faces all run along the principal axes):
//! - **The part's direction** `d`: an axis every round face that is not a hole runs along (a
//!   fillet, a boss, an outer round), the one with the most holes along it, then the one the
//!   part is thinnest across.
//! - **Holes** are concave cylinders (a whole round of material around them), grouped by axis
//!   line and radius. A hole along `d` stays in the sweep. A hole along `a ≠ d` gets two planes
//!   normal to `n = a × d` (a principal axis), at the hole's centre ± 2r: the cut leaves a ring
//!   of material one radius thick round the hole, the 1:1 ring of an O-grid (Thompson, Soni and
//!   Weatherill, *Handbook of Grid Generation*, CRC Press 1999, ch. 13), so the slab's
//!   cross-section can be meshed round the hole.
//! - A plane that would fall inside another hole's band (its extent along `n`) or the other
//!   plane's ring moves to the middle of the gap between the two; a plane outside the body is
//!   left out.

use serde_json::{Value, json};

use crate::requirement::Requirement;
use crate::{CommandKind, CommandSpec, EngineError, Result, Session};

pub const SUGGEST: CommandSpec = CommandSpec {
    id: "mesh.cuts.suggest",
    label: "Suggest Cuts",
    params: r#"{"body"?: "Part" (default the design's only body), "preview"?: true} — suggests planes that set each hole running across the part's own direction in a slab of its own, so every piece runs one way and meshes in bricks (Partitioned Mesh); cuts at concave edges and fillets are not suggested. With preview (the default) each suggestion is made a datum plane `Cut-<n>` (shown in the viewport; move it with geometry.datum.edit or delete it), the part itself unchanged; then mesh.cuts.accept. Replies {body, direction, holes: [{axis, centre, radius}], cuts: [{datum, axis, offset, why}], left: [{hole, why}] (holes no plane helps, such as a hole through a round bar)}, lengths in the display unit (mm in the geometry's frame)"#,
    form: Some(super::forms::CUTS_SUGGEST),
    kind: CommandKind::Model,
    requires: &[Requirement::Design],
    run: suggest,
};

pub const ACCEPT: CommandSpec = CommandSpec {
    id: "mesh.cuts.accept",
    label: "Accept Cuts",
    params: r#"{"datums"?: ["Cut-1", "Cut-2"] (default every datum plane named Cut-<n>)} — partitions the design by each datum plane in turn (as geometry.partition, partition `P-<datum>`), the part's shape unchanged; then mesh the pieces with mesh.cells. Replies {partitions: [{datum, partition, cells}]}"#,
    form: Some(super::forms::CUTS_ACCEPT),
    kind: CommandKind::Model,
    requires: &[Requirement::Design, Requirement::DatumPlane],
    run: accept,
};

/// A hole: its principal axis, a point on its axis, its radius and its extent along each axis.
#[derive(Debug, Clone)]
pub(super) struct Hole {
    pub axis: usize,
    pub centre: [f64; 3],
    pub radius: f64,
    pub lo: [f64; 3],
    pub hi: [f64; 3],
}

/// The suggestion for one body: its direction, holes and cuts `(axis, offset, why)`.
pub(super) struct Suggestion {
    pub direction: usize,
    pub holes: Vec<Hole>,
    pub cuts: Vec<(usize, f64, String)>,
    /// Holes no plane can set in a slab of its own, and why.
    pub left: Vec<(usize, String)>,
}

const AXES: [&str; 3] = ["x", "y", "z"];
/// A unit normal or axis runs along a principal axis when that component is within this of 1.
const PRINCIPAL: f64 = 1e-9; // unit-factors: the tolerance of a direction cosine
/// Lengths agree (radii, axis lines, planes) within this fraction of their scale.
const RELATIVE: f64 = 1e-6; // unit-factors: a relative tolerance

/// The rule of the module docs on `shape` (lengths in the geometry's millimetres).
pub(super) fn suggest_for(shape: &fieldcraft_geometry::Shape) -> std::result::Result<Suggestion, String> {
    let mesh = shape.tessellate(0.02).map_err(|e| format!("the body does not tessellate: {e}"))?;
    let surfaces = shape.face_surfaces().map_err(|e| format!("the body's faces: {e}"))?;
    let at = |v: u32| mesh.positions.get(v as usize).copied().unwrap_or([0.0; 3]);
    let principal = |n: [f64; 3]| (0..3).find(|&k| n.get(k).is_some_and(|c| c.abs() > 1.0 - PRINCIPAL));
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in &mesh.positions {
        for q in 0..3 {
            lo[q] = lo[q].min(p[q]);
            hi[q] = hi[q].max(p[q]);
        }
    }
    // Per face: its triangles' centroids and normals.
    let mut tris: Vec<Vec<([f64; 3], [f64; 3])>> = vec![Vec::new(); surfaces.len()];
    for (t, &f) in mesh.triangles.iter().zip(&mesh.tri_face) {
        let [a, b, c] = t.map(at);
        let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
        let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let centroid = [(a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0, (a[2] + b[2] + c[2]) / 3.0];
        if let Some(list) = tris.get_mut(f as usize) {
            list.push((centroid, n));
        }
    }
    let mut holes: Vec<Hole> = Vec::new();
    let mut rounds: Vec<usize> = Vec::new();
    // The outer rounds: (axis, a point on it, radius, extent along it).
    let mut outer: Vec<(usize, [f64; 3], f64, f64, f64)> = Vec::new();
    for (f, surface) in surfaces.iter().enumerate() {
        match surface {
            Some(fieldcraft_geometry::FaceSurface::Cylinder { origin, axis, radius }) => {
                let k = principal(*axis).ok_or_else(|| format!("a round face (face {f}) runs along no principal axis"))?;
                let list = tris.get(f).map(Vec::as_slice).unwrap_or(&[]);
                // Concave (a hole's wall): the outward normals point towards the axis.
                let toward: f64 = list
                    .iter()
                    .map(|(c, n)| {
                        let mut r = [c[0] - origin[0], c[1] - origin[1], c[2] - origin[2]];
                        r[k] = 0.0;
                        n[0] * r[0] + n[1] * r[1] + n[2] * r[2]
                    })
                    .sum();
                if toward >= 0.0 {
                    rounds.push(k);
                    let (a, b) = list.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), (c, _)| (a.min(c[k]), b.max(c[k])));
                    outer.push((k, *origin, *radius, a, b));
                    continue;
                }
                let (mut hlo, mut hhi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
                for (c, _) in list {
                    hlo[k] = hlo[k].min(c[k]);
                    hhi[k] = hhi[k].max(c[k]);
                }
                for q in (0..3).filter(|&q| q != k) {
                    hlo[q] = origin[q] - radius;
                    hhi[q] = origin[q] + radius;
                }
                // The pieces of one hole (a seam splits a round face) are one hole.
                let same = holes.iter_mut().find(|h| {
                    h.axis == k
                        && (h.radius - radius).abs() <= RELATIVE * radius.max(1.0)
                        && (0..3).filter(|&q| q != k).all(|q| (h.centre[q] - origin[q]).abs() <= RELATIVE * radius.max(1.0))
                });
                match same {
                    Some(h) => {
                        h.lo[k] = h.lo[k].min(hlo[k]);
                        h.hi[k] = h.hi[k].max(hhi[k]);
                    }
                    None => holes.push(Hole { axis: k, centre: *origin, radius: *radius, lo: hlo, hi: hhi }),
                }
            }
            Some(fieldcraft_geometry::FaceSurface::Plane { normal, .. }) => {
                principal(*normal).ok_or_else(|| format!("a flat face (face {f}) is not square to the principal axes"))?;
            }
            None => {}
            Some(_) => return Err(format!("face {f} is neither flat nor a cylinder: suggestions are for prismatic parts")),
        }
    }
    // The part's direction: every round that is not a hole runs along it.
    let direction = (0..3)
        .filter(|&k| rounds.iter().all(|&r| r == k))
        .max_by(|&a, &b| {
            let count = |k: usize| holes.iter().filter(|h| h.axis == k).count();
            count(a).cmp(&count(b)).then((hi[b] - lo[b]).total_cmp(&(hi[a] - lo[a])))
        })
        .ok_or_else(|| "its rounds run along more than one axis".to_string())?;
    let mut cuts: Vec<(usize, f64, String)> = Vec::new();
    let mut left: Vec<(usize, String)> = Vec::new();
    for (i, h) in holes.iter().enumerate().filter(|(_, h)| h.axis != direction) {
        let n = 3 - h.axis - direction;
        // A hole through a round face (a cross-drilled shaft): a slab of a round bar is curved
        // across the hole and does not sweep, whatever planes cut it.
        let through_round = outer.iter().any(|&(k, o, r, a, b)| {
            let q = 3 - k - h.axis;
            k == direction && (h.centre[q] - o[q]).abs() < r && h.centre[k] + h.radius > a && h.centre[k] - h.radius < b
        });
        if through_round {
            left.push((i, format!("the hole along {} runs through a round face along {}: a slab of a round bar is curved across the hole and no plane makes it sweep (it needs a block layout round the hole)", AXES.get(h.axis).unwrap_or(&"?"), AXES.get(direction).unwrap_or(&"?"))));
            continue;
        }
        let c = h.centre[n];
        for side in [-1.0, 1.0] {
            let mut at = c + side * 2.0 * h.radius;
            // The nearest other hole's band on this side across `n`: a plane past its edge moves
            // to the middle of the gap between this hole's wall and that band.
            let wall = c + side * h.radius;
            let edges = holes.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, o)| if side > 0.0 { o.lo[n] } else { o.hi[n] });
            let nearest = edges.filter(|&e| (e - wall) * side > 0.0).min_by(|a, b| ((a - wall) * side).total_cmp(&((b - wall) * side)));
            if let Some(e) = nearest
                && (at - e) * side >= 0.0
            {
                at = 0.5 * (wall + e);
            }
            if at > lo[n] + RELATIVE * (hi[n] - lo[n]) && at < hi[n] - RELATIVE * (hi[n] - lo[n]) {
                let why = format!(
                    "sets the hole along {} at {} = {:.3} (radius {:.3}) in a slab of its own",
                    AXES.get(h.axis).unwrap_or(&"?"),
                    AXES.get(n).unwrap_or(&"?"),
                    c,
                    h.radius
                );
                if !cuts.iter().any(|(k, o, _)| *k == n && (o - at).abs() <= RELATIVE * (hi[n] - lo[n])) {
                    cuts.push((n, at, why));
                }
            }
        }
    }
    cuts.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    Ok(Suggestion { direction, holes, cuts, left })
}

fn suggest(s: &mut Session, p: &Value) -> Result<Value> {
    let design = s.design.as_deref().ok_or_else(|| EngineError::Params("open a design first".into()))?;
    let body: Option<String> = super::opt(p, "body")?;
    let preview: bool = super::opt(p, "preview")?.unwrap_or(true);
    let shape = match &body {
        Some(b) => design.body(b).ok_or_else(|| EngineError::Params(format!("no body `{b}` in the design")))?,
        None => match design.bodies.as_slice() {
            [one] => one,
            _ => return Err(EngineError::Params("the design has several bodies: name one with `body`".into())),
        },
    };
    let name = shape.name.clone();
    let sug = suggest_for(shape).map_err(|e| EngineError::Params(format!("no cuts suggested for `{name}`: {e}")))?;
    // mesh.* commands run in the geometry's frame (millimetres); the boundary converts.
    let len = |mm: f64| mm;
    let holes: Vec<Value> =
        sug.holes.iter().map(|h| json!({"axis": AXES.get(h.axis), "centre": h.centre.map(len), "radius": len(h.radius)})).collect();
    let mut cuts = Vec::new();
    for (i, (k, off, why)) in sug.cuts.iter().enumerate() {
        let datum = format!("Cut-{}", i + 1);
        if preview {
            let plane = ["yz", "zx", "xy"].get(*k).copied().unwrap_or("yz");
            super::datum::datum_plane(s, &json!({"name": datum, "by": {"type": "offset", "plane": plane, "offset": *off}}))?;
        }
        cuts.push(json!({"datum": if preview { json!(datum) } else { Value::Null }, "axis": AXES.get(*k), "offset": len(*off), "why": why}));
    }
    let left: Vec<Value> = sug.left.iter().map(|(i, why)| json!({"hole": i + 1, "why": why})).collect();
    Ok(json!({"body": name, "direction": AXES.get(sug.direction), "holes": holes, "cuts": cuts, "left": left}))
}

fn accept(s: &mut Session, p: &Value) -> Result<Value> {
    let named: Option<Vec<String>> = super::opt(p, "datums")?;
    let datums: Vec<String> = match named {
        Some(d) => d,
        None => s.model.datums().keys().filter(|n| n.strip_prefix("Cut-").is_some_and(|r| r.parse::<u32>().is_ok())).cloned().collect(),
    };
    if datums.is_empty() {
        return Err(EngineError::Params("no datum plane named Cut-<n>: run mesh.cuts.suggest first, or name the datums".into()));
    }
    let mut out = Vec::new();
    for d in datums {
        let partition = format!("P-{d}");
        let r = super::datum::partition(s, &json!({"name": partition, "datum": d}))?;
        out.push(json!({"datum": d, "partition": partition, "cells": r.get("cells").cloned().unwrap_or(Value::Null)}));
    }
    Ok(json!({"partitions": out}))
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    /// A 120 x 20 x 12 bar with holes along z near its ends and one along y in the middle, as
    /// SolidCraft makes it and a STEP file brings it.
    fn lever() -> (crate::tests::TempDir, crate::Session) {
        let script = json!([
            {"command": "solid.box", "params": {"corner": [0.0, 0.0, 0.0], "length": 120.0, "width": 20.0, "height": 12.0, "body_name": "Part"}},
            {"command": "solid.cylinder", "params": {"base": [10.0, 10.0, -1.0], "radius": 4.0, "height": 14.0, "axis": "Z", "operation": "cut", "targets": ["Part"]}},
            {"command": "solid.cylinder", "params": {"base": [110.0, 10.0, -1.0], "radius": 4.0, "height": 14.0, "axis": "Z", "operation": "cut", "targets": ["Part"]}},
            {"command": "solid.cylinder", "params": {"base": [60.0, -1.0, 6.0], "radius": 3.0, "height": 22.0, "axis": "Y", "operation": "cut", "targets": ["Part"]}}
        ]);
        let (_d, mut native) = super::super::datum::tests::scripted(script);
        let dir = crate::tests::TempDir::new();
        let path = dir.path().join("lever.step");
        native.execute("geometry.export.step", &json!({"path": path.to_str().unwrap()})).unwrap();
        let mut s = crate::Session::default();
        s.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).unwrap();
        s.execute("geometry.open", &json!({"path": path.to_str().unwrap()})).unwrap();
        (dir, s)
    }

    /// The cross hole gets two planes at its centre ± 2r; accepted, the three pieces mesh in
    /// hex20 sharing their nodes on both cuts, and the mesh fills the part.
    #[test]
    fn a_cross_hole_is_set_in_a_slab_and_the_pieces_share_their_nodes() {
        let (_d, mut s) = lever();
        let r = s.execute("mesh.cuts.suggest", &json!({})).unwrap();
        assert_eq!(r["direction"], "z", "{r}");
        let cuts: Vec<(String, f64)> =
            r["cuts"].as_array().unwrap().iter().map(|c| (c["axis"].as_str().unwrap().to_string(), c["offset"].as_f64().unwrap())).collect();
        assert_eq!(cuts.len(), 2, "{r}");
        assert!(cuts.iter().zip([54.0, 66.0]).all(|((a, o), want)| a == "x" && (o - want).abs() < 1e-6), "{cuts:?}");
        assert_eq!(s.model.datums().len(), 2);
        let a = s.execute("mesh.cuts.accept", &json!({})).unwrap();
        assert_eq!(a["partitions"].as_array().unwrap().len(), 2);
        let m = s.execute("mesh.cells", &json!({"default": "hex", "size": 3.0, "order": 2})).unwrap();
        let cells = m["cells"].as_array().unwrap();
        assert_eq!(cells.len(), 3);
        assert!(cells.iter().all(|c| c["kind"] == "hex20"), "{m}");
        let joined: Vec<&Value> = m["interfaces"].as_array().unwrap().iter().map(|i| &i["joined"]).collect();
        assert!(joined.len() == 2 && joined.iter().all(|j| *j == "merged"), "{joined:?}");
        // The part: the bar less its three holes.
        let pi = std::f64::consts::PI;
        let part = 120.0 * 20.0 * 12.0 - 2.0 * pi * 16.0 * 12.0 - pi * 9.0 * 20.0;
        let mesh: f64 = cells.iter().filter_map(|c| c["quality"]["volume"].as_f64()).sum();
        assert!(((mesh - part) / part).abs() < 1e-3, "{mesh} vs {part}");
    }

    /// A hole through a round bar is named, not cut; a part whose rounds run two ways is refused.
    #[test]
    fn a_hole_through_a_round_bar_is_left_with_its_reason() {
        let script = json!([
            {"command": "solid.cylinder", "params": {"base": [0.0, 0.0, 0.0], "radius": 10.0, "height": 60.0, "axis": "Z", "body_name": "Part"}},
            {"command": "solid.cylinder", "params": {"base": [-20.0, 0.0, 30.0], "radius": 3.0, "height": 40.0, "axis": "X", "operation": "cut", "targets": ["Part"]}}
        ]);
        let (_d, native) = super::super::datum::tests::scripted(script);
        let mut s = native;
        let r = s.execute("mesh.cuts.suggest", &json!({})).unwrap();
        assert!(r["cuts"].as_array().unwrap().is_empty(), "{r}");
        let why = r["left"][0]["why"].as_str().unwrap_or_default();
        assert!(why.contains("round face"), "{r}");
        assert!(s.model.datums().is_empty());
    }
}
