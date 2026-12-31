//! Beam Line (fork prototype): a line of beam or rod elements through typed points, in one step.
//!
//! A newcomer building a crane beam by hand made each node (six actions a node), each straight
//! member between two of them, and a set for every node a support or a load acts on: 61 of the
//! walk's 119 actions. This command takes the points, the divisions of each span and the element
//! kind, reuses a node already at a point, and names the line's elements and each point as sets
//! (`Line-1`, `Line-1-p1`, …) for the section, the supports and the loads to pick.
//!
//! A beam's section orientation is the course's trap: the section's vector is the profile's
//! width direction (local y, `fieldcraft_fem::beam`), so the default (0, 0, 1) lays a horizontal
//! I beam on its side. Here the user says where the profile's **height** points (up, Z, by
//! default) and each element gets its own orientation, `y = height × x`, which wins over the
//! section's. A height along the beam (a column with height up) is refused, naming the span.

use fieldcraft_model::{ElementKind, MAX_ELEMENTS, MAX_NODES, Set};
use serde_json::{Value, json};

use super::mesh::{member_divisions, member_kind, plan_internal_nodes};
use super::{opt, points};
use crate::{CommandKind, CommandSpec, EngineError, Result, Session};

/// Two points closer than this fraction of the line's size are one place: a node there is
/// shared, and two points there are refused (coordinates typed to six digits).
const SHARE: f64 = 1e-6; // unit-factors: relative to the line's size

/// At most this many points on one line.
pub const MAX_POINTS: usize = 1000;

pub const MEMBER_LINE: CommandSpec = CommandSpec {
    id: "mesh.member.line",
    label: "Beam Line",
    params: r#"{"points": [[0, 0, 0], [3, 0, 0], [6, 0, 0]], "divisions": 10, "kind": "beam2" | "rod2", "height": "up" | "x" | "y" | "z" | "in_plane" | [x, y, z], "name": "Line-1"} - a line of equal-length beam2 or rod2 elements through 2 to 1000 points, `divisions` per span; a node already at a point is shared. A beam's profile height points along `height` (default up, Z; "in_plane": across each span in the plane of the points, as in a portal frame), set per element as its orientation (width = height × axis); a span along `height`, or "in_plane" with points on one line or out of one plane, is refused. With `name`, the elements and their nodes become set `name` and each point set `name-p1`, `name-p2`, …; one undo step"#,
    form: Some(super::forms::MEMBER_LINE),
    kind: CommandKind::Model,
    requires: &[],
    run: member_line,
};

/// The span's unit axis from `a` to `b`, and the element orientation (profile width) that turns
/// the profile's height towards `height`: `height × axis`, `None` when they are parallel.
pub fn width_for(a: [f64; 3], b: [f64; 3], height: [f64; 3]) -> Option<[f64; 3]> {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let hl = (height[0] * height[0] + height[1] * height[1] + height[2] * height[2]).sqrt();
    if !(len > 0.0 && hl > 0.0 && len.is_finite() && hl.is_finite()) {
        return None;
    }
    let (x, h) = (d.map(|c| c / len), height.map(|c| c / hl));
    let y = [h[1] * x[2] - h[2] * x[1], h[2] * x[0] - h[0] * x[2], h[0] * x[1] - h[1] * x[0]];
    let n = (y[0] * y[0] + y[1] * y[1] + y[2] * y[2]).sqrt();
    // The solver's own test of an orientation along the beam (the sine of the angle between them).
    (n > fieldcraft_model::line_axis::ORIENTATION_PARALLEL).then(|| y.map(|c| c / n))
}

/// Where a beam's profile height points: along a direction, or in the plane of the line's points
/// (a portal frame: columns and rafters all bend in the frame's plane).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Height {
    Along([f64; 3]),
    InPlane,
}

/// The `height` parameter: `[x, y, z]`, or "up" (Z, the default), "x", "y", "z" or "in_plane".
pub fn height_of(v: Option<&Value>) -> std::result::Result<Height, String> {
    match v {
        None | Some(Value::Null) => Ok(Height::Along([0.0, 0.0, 1.0])),
        Some(Value::String(t)) => match t.as_str() {
            "up" | "z" | "" => Ok(Height::Along([0.0, 0.0, 1.0])),
            "x" => Ok(Height::Along([1.0, 0.0, 0.0])),
            "y" => Ok(Height::Along([0.0, 1.0, 0.0])),
            "in_plane" => Ok(Height::InPlane),
            _ => Err("height must be up, x, y, z, in_plane or [x, y, z]".into()),
        },
        Some(Value::Array(a)) => match a.as_slice() {
            [x, y, z] => match (x.as_f64(), y.as_f64(), z.as_f64()) {
                (Some(x), Some(y), Some(z)) if [x, y, z].iter().all(|c| c.is_finite()) => Ok(Height::Along([x, y, z])),
                _ => Err("height must be three finite numbers".into()),
            },
            _ => Err("height must be three numbers".into()),
        },
        Some(_) => Err("height must be up, x, y, z, in_plane or [x, y, z]".into()),
    }
}

/// Each span's element orientation (profile width) for `height`, or the span (from 1) that
/// cannot take it and why.
pub fn span_widths(pts: &[[f64; 3]], height: Height) -> std::result::Result<Vec<[f64; 3]>, (usize, String)> {
    match height {
        Height::Along(h) if h.iter().all(|c| *c == 0.0) => Err((1, "the profile height is no direction (0, 0, 0)".into())),
        Height::Along(h) => pts
            .windows(2)
            .enumerate()
            .map(|(i, w)| {
                width_for(w[0], w[1], h).ok_or((i + 1, format!("span {} runs along the profile's height: choose another height direction", i + 1)))
            })
            .collect(),
        Height::InPlane => {
            let n = plane_normal(pts)?;
            // Width along the plane's normal for every span: the height, axis × width, lies in
            // the plane, across the span.
            Ok(vec![n; pts.len().saturating_sub(1)])
        }
    }
}

/// The unit normal of the plane the points lie in.
fn plane_normal(pts: &[[f64; 3]]) -> std::result::Result<[f64; 3], (usize, String)> {
    let sub = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let norm = |a: [f64; 3]| (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    let first = *pts.first().ok_or((1, "a line needs points".to_string()))?;
    let size = pts.iter().map(|p| norm(sub(*p, first))).fold(0.0, f64::max);
    let far = pts.iter().copied().max_by(|a, b| norm(sub(*a, first)).total_cmp(&norm(sub(*b, first)))).unwrap_or(first);
    let d = sub(far, first);
    // The point furthest from the line first-far spans the plane with it.
    let off = pts.iter().map(|p| cross(d, sub(*p, first))).max_by(|a, b| norm(*a).total_cmp(&norm(*b))).unwrap_or([0.0; 3]);
    if !(size > 0.0) || norm(off) <= 1e-6 * size * size {
        return Err((1, "the points lie on one line, so they span no plane: choose a height direction".into()));
    }
    let n = off.map(|c| c / norm(off));
    if let Some(i) = pts.iter().position(|p| {
        let v = sub(*p, first);
        (v[0] * n[0] + v[1] * n[1] + v[2] * n[2]).abs() > 1e-6 * size
    }) {
        return Err((i.max(1), format!("point {} is out of the plane of the others: choose a height direction", i + 1)));
    }
    Ok(n)
}

fn member_line(s: &mut Session, p: &Value) -> Result<Value> {
    let pts = points(p, "points", MAX_POINTS)?;
    if pts.len() < 2 {
        return Err(EngineError::invalid("points", "a line needs at least two points"));
    }
    let kind = member_kind(p)?;
    let spans = pts.len() - 1;
    let room = MAX_ELEMENTS.saturating_sub(s.model.elements().len()) / spans;
    let count = member_divisions(p, 1, 0, room)?;
    if (count + 1).saturating_mul(spans) > MAX_NODES.saturating_sub(s.model.nodes().len()) {
        return Err(EngineError::Params("the line exceeds the node limit".into()));
    }
    let height = height_of(p.get("height")).map_err(|e| EngineError::invalid("height", e))?;
    let name: Option<String> = opt(p, "name")?;
    if let Some(n) = &name {
        fieldcraft_model::check_name("set", n)?;
        for k in std::iter::once(n.clone()).chain((1..=pts.len()).map(|i| format!("{n}-p{i}"))) {
            if s.model.sets().contains_key(&k) {
                return Err(EngineError::invalid("name", format!("a set `{k}` already exists")));
            }
        }
    }
    // Every span's orientation first, so a refused one changes nothing.
    // Points closer than the node-sharing tolerance would share a node: refused, as is a line
    // that comes back to a point it passed.
    let size = pts.iter().flat_map(|a| pts.iter().map(move |b| dist(*a, *b))).fold(0.0, f64::max);
    if !(size.is_finite() && size > 0.0) {
        return Err(EngineError::invalid("points", "the points must be finite and apart"));
    }
    let near = SHARE * size;
    for (i, a) in pts.iter().enumerate() {
        if let Some(j) = pts.iter().skip(i + 1).position(|b| dist(*a, *b) <= near) {
            return Err(EngineError::invalid("points", format!("points {} and {} are at the same place", i + 1, i + 2 + j)));
        }
    }
    let widths: Vec<Option<[f64; 3]>> = match kind {
        ElementKind::Beam2 => span_widths(&pts, height).map_err(|(_, why)| EngineError::invalid("height", why))?.into_iter().map(Some).collect(),
        _ => vec![None; spans],
    };
    // A node already at a point (within SHARE of the line's size) is shared.
    // One pass over the mesh: only nodes near some point are candidates.
    let candidates: Vec<(u32, [f64; 3])> =
        s.model.nodes().iter().filter(|(_, n)| pts.iter().any(|q| dist(n.xyz, *q) <= near)).map(|(l, n)| (*l, n.xyz)).collect();
    let mut point_nodes = Vec::with_capacity(pts.len());
    let mut next = s.model.last_node_label();
    for &q in &pts {
        let found = candidates.iter().find(|(_, x)| dist(*x, q) <= near).map(|(l, _)| *l);
        let label = match found {
            Some(l) => l,
            None => {
                next = next.checked_add(1).ok_or_else(|| EngineError::Params("node labels exhausted".into()))?;
                s.model.set_node(next, q)?;
                next
            }
        };
        point_nodes.push(label);
    }
    let (mut all_nodes, mut elements) = (vec![point_nodes[0]], Vec::new());
    let mut next_element = s.model.last_element_label();
    for (i, w) in pts.windows(2).enumerate() {
        let internal = plan_internal_nodes(w[0], w[1], count)?;
        let mut chain = vec![point_nodes[i]];
        for xyz in internal {
            next = next.checked_add(1).ok_or_else(|| EngineError::Params("node labels exhausted".into()))?;
            s.model.set_node(next, xyz)?;
            chain.push(next);
        }
        chain.push(point_nodes[i + 1]);
        for ends in chain.windows(2) {
            next_element = next_element.checked_add(1).ok_or_else(|| EngineError::Params("element labels exhausted".into()))?;
            s.model.set_element(next_element, kind, ends.to_vec())?;
            if let Some(y) = widths.get(i).copied().flatten() {
                s.model.set_beam_orientation(next_element, y)?;
            }
            elements.push(next_element);
        }
        all_nodes.extend_from_slice(&chain[1..]);
    }
    let mut sets = Vec::new();
    if let Some(n) = &name {
        s.model.add_set(n, Set { nodes: all_nodes.clone(), elements: elements.clone(), ..Default::default() })?;
        sets.push(n.clone());
        for (i, l) in point_nodes.iter().enumerate() {
            let k = format!("{n}-p{}", i + 1);
            s.model.add_set(&k, Set { nodes: vec![*l], ..Default::default() })?;
            sets.push(k);
        }
    }
    // Known limits of the prototype, said where they bite.
    let warnings: Vec<&str> = if kind == ElementKind::Beam2 {
        vec![
            "each beam carries its own orientation from the profile height: a section's Orientation does not change these beams, and an Abaqus export refuses beams whose orientation differs from their section's",
        ]
    } else {
        Vec::new()
    };
    Ok(json!({"nodes": all_nodes, "elements": elements, "points": point_nodes, "sets": sets, "warnings": warnings}))
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The crane beam: three points, ten elements a span, sets for the line and its points, and
    /// every element's profile height up (local z along global Z), as the course needs.
    #[test]
    fn a_crane_beam_in_one_step() {
        let mut s = Session::default();
        let r = s
            .execute("mesh.member.line", &json!({"points": [[0, 0, 0], [3, 0, 0], [6, 0, 0]], "divisions": 10, "kind": "beam2", "name": "Line-1"}))
            .unwrap();
        assert_eq!(s.model.elements().len(), 20);
        assert_eq!(s.model.nodes().len(), 21);
        assert_eq!(r["sets"], json!(["Line-1", "Line-1-p1", "Line-1-p2", "Line-1-p3"]));
        assert_eq!(s.model.sets()["Line-1-p2"].nodes, vec![r["points"][1].as_u64().unwrap() as u32]);
        for (label, e) in s.model.elements() {
            let xyz: Vec<[f64; 3]> = e.nodes.iter().map(|n| s.model.node(*n).unwrap().xyz).collect();
            let y = s.model.beam_orientation(*label).unwrap();
            let (axes, _) = fieldcraft_fem::beam::beam_axes(&xyz, y).unwrap();
            let z = axes[2];
            assert!((z[2] - 1.0).abs() < 1e-12, "element {label}: height along {z:?}");
        }
        // Again on the same points: the nodes at the points are shared, the names refused.
        assert!(
            s.execute("mesh.member.line", &json!({"points": [[0, 0, 0], [3, 0, 0]], "divisions": 2, "kind": "beam2", "name": "Line-1"})).is_err()
        );
        let r = s.execute("mesh.member.line", &json!({"points": [[0, 0, 0], [0, 3, 0]], "divisions": 2, "kind": "beam2"})).unwrap();
        assert_eq!(r["points"][0], json!(1));
    }

    /// A column with its profile height up is refused, changing nothing; a rod needs no height.
    #[test]
    fn a_height_along_the_line_is_refused() {
        let mut s = Session::default();
        let e = s.execute("mesh.member.line", &json!({"points": [[0, 0, 0], [0, 0, 3]], "divisions": 4, "kind": "beam2"})).unwrap_err();
        assert!(e.to_string().contains("span 1"), "{e}");
        assert!(s.model.nodes().is_empty());
        s.execute("mesh.member.line", &json!({"points": [[0, 0, 0], [0, 0, 3]], "divisions": 4, "kind": "beam2", "height": [1, 0, 0]})).unwrap();
        s.execute("mesh.member.line", &json!({"points": [[1, 0, 0], [1, 0, 3]], "divisions": 4, "kind": "rod2"})).unwrap();
    }

    /// Hostile input is refused and changes nothing.
    #[test]
    fn hostile_lines_change_nothing() {
        let mut s = Session::default();
        for p in [
            json!({"points": [[0, 0, 0]], "divisions": 2, "kind": "beam2"}),
            json!({"points": [[0, 0, 0], [0, 0, 0]], "divisions": 2, "kind": "beam2"}),
            json!({"points": [[0, 0, 0], [1, 0, 0]], "divisions": 0, "kind": "beam2"}),
            json!({"points": [[0, 0, 0], [1, 0, 0]], "divisions": 4_000_000_000_u64, "kind": "beam2"}),
            json!({"points": [[0, 0, 0], [1, 0, 0]], "divisions": 2, "kind": "hex8"}),
            json!({"points": [[0, 0, 0], [1, 0, 0]], "divisions": 2, "kind": "beam2", "height": [0, 0, 0]}),
            json!({"points": [[0, 0, 0], ["x", 0, 0]], "divisions": 2, "kind": "beam2"}),
            json!({"points": [[0, 0, 0], [1, 0, 0]], "divisions": 2, "kind": "beam2", "name": ""}),
            json!({"points": [[0, 0, 0], [1e-9, 0, 0], [1000, 0, 0]], "divisions": 2, "kind": "beam2"}),
            json!({"points": [[0, 0, 0], [1, 0, 0], [0, 0, 0]], "divisions": 2, "kind": "beam2"}),
            json!({"points": [[0, 0, 0], [1e300, 0, 0]], "divisions": 2, "kind": "beam2", "height": [0, 0, 1e-300]}),
        ] {
            assert!(s.execute("mesh.member.line", &p).is_err(), "{p}");
            assert!(s.model.nodes().is_empty() && s.model.sets().is_empty(), "{p}");
        }
    }
}
