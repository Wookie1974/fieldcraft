//! Steps in wall thickness: a wall whose thickness steps on one side has two midsurface sheets
//! whose halfway planes lie half the step apart, so their rims at the step run one over the other
//! and nothing joins them (#2282). A short strip of elements across the gap joins them, one of the
//! two idealisations #2282 names (the other puts both sheets on one plane with offset sections):
//! the strip is as thick as the thicker wall and about as long as the gap, so it carries force and
//! moment across the step all but rigidly, as the solid between the two halfway planes does.
//!
//! Two free curves are joined only where the step is plain:
//! - each is one open row of element edges, with as many nodes as the other;
//! - node for node they lie the same distance apart (within a tenth), at most `reach`;
//! - the gap runs along the sheets' normals (within 30°), the sheets are parallel (within 10°),
//!   so a slot in a sheet's own plane is never closed;
//! - the caller, who knows the walls' thicknesses, accepts the pair ([`bridge_steps`]'s `joins`).
//!
//! Anything else keeps its free curves, and the caller reports them as before.

use crate::Result;
use crate::vec3::{cross, dist, dot, mid, norm, sub};

use super::{P, ShellMesh, index};

/// A step joined: the two curves, how far apart they are and the strip's elements.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub curves: [u32; 2],
    pub gap: f64,
    /// The strip's quadrilaterals, by their index among the mesh's quadrilaterals.
    pub elements: std::ops::Range<usize>,
}

/// Most free curves looked at for steps (pairs are compared all against all).
pub const MAX_STEP_CURVES: usize = 2000;
/// Most element edges along one free curve looked at for a step.
pub const MAX_ROW_EDGES: usize = 100_000;

/// How much the gap along a pair may vary, as a share of its mean: parallel rims.
const EVEN: f64 = 0.1;
/// The cosine of the largest angle between the gap and a sheet's normal (30°).
const ALONG_NORMAL: f64 = 0.866;
/// The cosine of the largest angle between the two sheets (10°).
const PARALLEL: f64 = 0.985;

/// The ordered nodes of a free curve's element edges, when they make one open row, with the face
/// and normal of its first element.
struct Row {
    nodes: Vec<u32>,
    face: u32,
    normal: P,
}

fn corners(mesh: &ShellMesh, t: u32) -> Option<&[u32]> {
    let t = t as usize;
    match mesh.quads.get(t) {
        Some(q) => Some(&q[..]),
        None => mesh.triangles.get(t.checked_sub(mesh.quads.len())?).map(|t| &t[..]),
    }
}

fn face_of(mesh: &ShellMesh, t: u32) -> Option<u32> {
    let t = t as usize;
    match mesh.quad_face.get(t) {
        Some(f) => Some(*f),
        None => mesh.tri_face.get(t.checked_sub(mesh.quads.len())?).copied(),
    }
}

fn unit(v: P) -> Option<P> {
    let n = norm(v);
    (n > 0.0 && n.is_finite()).then(|| v.map(|x| x / n))
}

fn element_normal(mesh: &ShellMesh, t: u32) -> Option<P> {
    let c = corners(mesh, t)?;
    let p = |i: usize| mesh.points.get(*c.get(i)? as usize).copied();
    let (a, b, d) = (p(0)?, p(1)?, p(c.len() - 1)?);
    unit(cross(sub(b, a), sub(d, a)))
}

fn row(mesh: &ShellMesh, edges: &[(u32, u8)]) -> Option<Row> {
    if edges.len() > MAX_ROW_EDGES {
        return None;
    }
    let mut links: Vec<(u32, u32)> = Vec::with_capacity(edges.len());
    for &(t, k) in edges {
        let c = corners(mesh, t)?;
        let i = usize::from(k).checked_sub(1)?;
        links.push((*c.get(i)?, *c.get((i + 1) % c.len())?));
    }
    // Each node's edges: an open row has two ends (nodes in one edge only) and no node in more
    // than two.
    let mut at: std::collections::BTreeMap<u32, Vec<usize>> = std::collections::BTreeMap::new();
    for (i, &(a, b)) in links.iter().enumerate() {
        at.entry(a).or_default().push(i);
        at.entry(b).or_default().push(i);
    }
    if at.values().any(|e| e.len() > 2) {
        return None;
    }
    let ends: Vec<u32> = at.iter().filter(|(_, e)| e.len() == 1).map(|(v, _)| *v).collect();
    let &start = ends.first().filter(|_| ends.len() == 2)?;
    let mut nodes = vec![start];
    let mut used = vec![false; links.len()];
    let mut first_edge = None;
    for _ in 0..links.len() {
        let last = *nodes.last()?;
        let &i = at.get(&last)?.iter().find(|&&i| !used.get(i).copied().unwrap_or(true))?;
        if let Some(u) = used.get_mut(i) {
            *u = true;
        }
        first_edge.get_or_insert(i);
        let &(a, b) = links.get(i)?;
        nodes.push(if a == last { b } else { a });
    }
    let &(t, _) = edges.get(first_edge?)?;
    Some(Row { nodes, face: face_of(mesh, t)?, normal: element_normal(mesh, t)? })
}

/// The gap between two rows node for node, `b` read forwards or backwards, when it is even.
fn paired(mesh: &ShellMesh, a: &Row, b: &Row, reach: f64) -> Option<(Vec<u32>, f64)> {
    if a.nodes.len() != b.nodes.len() || a.nodes.len() < 2 {
        return None;
    }
    let at = |v: u32| mesh.points.get(v as usize).copied();
    [false, true].into_iter().find_map(|reverse| {
        let other: Vec<u32> = if reverse { b.nodes.iter().rev().copied().collect() } else { b.nodes.clone() };
        let gaps: Vec<f64> = a.nodes.iter().zip(&other).map(|(&u, &v)| Some(dist(at(u)?, at(v)?))).collect::<Option<_>>()?;
        let mean = gaps.iter().sum::<f64>() / gaps.len() as f64;
        let even = gaps.iter().all(|g| (g - mean).abs() <= EVEN * mean);
        // Each node's gap runs along both sheets' normals.
        let across = a.nodes.iter().zip(&other).all(|(&u, &v)| {
            let (Some(p), Some(q)) = (at(u), at(v)) else { return false };
            unit(sub(q, p)).is_some_and(|d| dot(d, a.normal).abs() >= ALONG_NORMAL && dot(d, b.normal).abs() >= ALONG_NORMAL)
        });
        (mean > 0.0 && mean <= reach && even && across).then_some((other, mean))
    })
}

/// Join the steps of `mesh`: free curves one over the other, at most `reach` apart, that
/// `joins(first face, second face, gap)` accepts by naming the face the strip takes (its
/// section). The strip's quadrilaterals are added after the mesh's own (triangles' indices in
/// the curve edges and lists move on by as many); a second-order mesh gets their mid-side nodes,
/// the rims' own and one new per rung. A mesh of triangles only is left as it is. An error leaves
/// the mesh half changed: the caller fails the whole mesh.
pub fn bridge_steps(mesh: &mut ShellMesh, reach: f64, joins: impl Fn(u32, u32, f64) -> Option<u32>) -> Result<Vec<Step>> {
    if mesh.quads.is_empty() || !(reach > 0.0 && reach.is_finite()) {
        return Ok(Vec::new());
    }
    // Free curves: one face, their element edges.
    let mut on_curve: std::collections::BTreeMap<u32, Vec<(u32, u8)>> = std::collections::BTreeMap::new();
    for &(t, k, c) in &mesh.curve_edges {
        if mesh.curves.get(c as usize).is_some_and(|curve| curve.faces.len() == 1 && !curve.closed) {
            on_curve.entry(c).or_default().push((t, k));
        }
    }
    if on_curve.len() > MAX_STEP_CURVES {
        return Ok(Vec::new());
    }
    let rows: Vec<(u32, Row)> = on_curve.iter().filter_map(|(&c, edges)| Some((c, row(mesh, edges)?))).collect();
    let mut taken = vec![false; rows.len()];
    let mut found: Vec<(u32, u32, Vec<u32>, Vec<u32>, f64, u32)> = Vec::new();
    for (i, (ca, a)) in rows.iter().enumerate() {
        for (j, (cb, b)) in rows.iter().enumerate().skip(i + 1) {
            if taken.get(i).copied().unwrap_or(true) || taken.get(j).copied().unwrap_or(true) || dot(a.normal, b.normal).abs() < PARALLEL {
                continue;
            }
            let Some((other, gap)) = paired(mesh, a, b, reach) else { continue };
            let Some(face) = joins(a.face, b.face, gap) else { continue };
            for k in [i, j] {
                if let Some(t) = taken.get_mut(k) {
                    *t = true;
                }
            }
            found.push((*ca, *cb, a.nodes.clone(), other, gap, face));
        }
    }
    if found.is_empty() {
        return Ok(Vec::new());
    }
    let second = !mesh.quad_mids.is_empty() && mesh.quad_mids.len() == mesh.quads.len();
    // A second-order mesh's existing mid-side nodes, by the edge's two corners.
    let mut mids: std::collections::BTreeMap<(u32, u32), u32> = std::collections::BTreeMap::new();
    if second {
        let corner_mids = mesh.quads.iter().map(|q| &q[..]).zip(mesh.quad_mids.iter().map(|m| &m[..]));
        let tri_mids = mesh.triangles.iter().map(|t| &t[..]).zip(mesh.tri_mids.iter().map(|m| &m[..]));
        for (c, m) in corner_mids.chain(tri_mids) {
            for (k, &v) in m.iter().enumerate() {
                if let (Some(&a), Some(&b)) = (c.get(k), c.get((k + 1) % c.len())) {
                    mids.insert((a.min(b), a.max(b)), v);
                }
            }
        }
    }
    let old_quads = mesh.quads.len();
    let mut steps = Vec::with_capacity(found.len());
    for (ca, cb, a, b, gap, face) in found {
        let first = mesh.quads.len();
        // A mid-side node per rung across the gap.
        let mut rung: Vec<u32> = Vec::new();
        if second {
            for (&u, &v) in a.iter().zip(&b) {
                let (Some(p), Some(q)) = (mesh.points.get(u as usize).copied(), mesh.points.get(v as usize).copied()) else {
                    return Err(crate::Error::Failed("a step's rim node is not in the mesh".into()));
                };
                rung.push(index(mesh.points.len())?);
                mesh.points.push(mid(p, q));
            }
        }
        for i in 0..a.len() - 1 {
            let (Some(&a0), Some(&a1), Some(&b0), Some(&b1)) = (a.get(i), a.get(i + 1), b.get(i), b.get(i + 1)) else { continue };
            mesh.quads.push([a0, a1, b1, b0]);
            mesh.quad_face.push(face);
            if second {
                let along = |u: u32, v: u32| mids.get(&(u.min(v), u.max(v))).copied();
                let (Some(m1), Some(m3), Some(&r0), Some(&r1)) = (along(a0, a1), along(b1, b0), rung.get(i), rung.get(i + 1)) else {
                    return Err(crate::Error::Failed("a step's rim edge without its mid-side node".into()));
                };
                mesh.quad_mids.push([m1, r1, m3, r0]);
            }
        }
        steps.push(Step { curves: [ca, cb], gap, elements: first..mesh.quads.len() });
    }
    // The triangles come after the quadrilaterals: their indices move on.
    let added = index(mesh.quads.len() - old_quads)?;
    let old = index(old_quads)?;
    for (t, _, _) in &mut mesh.curve_edges {
        if *t >= old {
            *t += added;
        }
    }
    for t in &mut mesh.report.straightened_elements {
        if *t >= old {
            *t += added;
        }
    }
    Ok(steps)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::Curve;

    /// Two strips of quadrilaterals along y, the first at z = 0 for x in [-2, 0], the second at
    /// z = `dz` for x in [`dx`, 2 + `dx`], each with its rim at the gap as a free curve.
    fn two_sheets(dz: f64, dx: f64, n: usize) -> ShellMesh {
        let mut m = ShellMesh::default();
        for (sheet, (x0, z)) in [(-2.0, 0.0), (dx, dz)].into_iter().enumerate() {
            let base = m.points.len() as u32;
            for j in 0..=n {
                for i in 0..2 {
                    m.points.push([x0 + 2.0 * i as f64, j as f64, z]);
                }
            }
            for j in 0..n as u32 {
                let (a, b, c, d) = (base + 2 * j, base + 2 * j + 1, base + 2 * j + 3, base + 2 * j + 2);
                m.quads.push([a, b, c, d]);
                m.quad_face.push(sheet as u32);
                // The rim: x = 0 for the first sheet (edge b–c, 2), x = dx for the second (d–a, 4).
                let t = m.quads.len() as u32 - 1;
                m.curve_edges.push((t, if sheet == 0 { 2 } else { 4 }, sheet as u32));
            }
            m.curves.push(Curve { faces: vec![sheet as u32], points: vec![], closed: false });
        }
        m
    }

    #[test]
    fn a_step_is_joined_by_one_strip() {
        let mut m = two_sheets(1.0, 0.0, 4);
        let steps = bridge_steps(&mut m, 3.0, |_, b, _| Some(b)).unwrap();
        assert_eq!(steps.len(), 1);
        assert_eq!(steps[0].elements, 8..12);
        assert!((steps[0].gap - 1.0).abs() < 1e-12);
        // Every strip quadrilateral joins a node of each sheet on both sides.
        for q in &m.quads[8..] {
            let zs: Vec<f64> = q.iter().map(|&v| m.points[v as usize][2]).collect();
            assert_eq!(zs.iter().filter(|z| **z == 0.0).count(), 2);
            assert_eq!(zs.iter().filter(|z| **z == 1.0).count(), 2);
        }
        assert!(m.quad_face[8..].iter().all(|&f| f == 1));
    }

    /// Rims side by side in the sheets' own plane (a slot), too far apart, or refused by the
    /// caller: nothing is joined.
    #[test]
    fn slots_far_rims_and_refusals_stay_open() {
        for (dz, dx, reach) in [(0.0, 1.0, 3.0), (5.0, 0.0, 3.0), (1.0, 0.8, 3.0)] {
            let mut m = two_sheets(dz, dx, 4);
            let before = m.clone();
            assert!(bridge_steps(&mut m, reach, |_, b, _| Some(b)).unwrap().is_empty(), "{dz} {dx}");
            assert_eq!(m, before);
        }
        let mut m = two_sheets(1.0, 0.0, 4);
        assert!(bridge_steps(&mut m, 3.0, |_, _, _| None).unwrap().is_empty());
    }

    #[test]
    fn rows_of_different_counts_stay_open() {
        let mut m = two_sheets(1.0, 0.0, 4);
        // Drop the second sheet's last rim edge: 4 nodes against 5.
        m.curve_edges.pop();
        assert!(bridge_steps(&mut m, 3.0, |_, b, _| Some(b)).unwrap().is_empty());
    }
}
