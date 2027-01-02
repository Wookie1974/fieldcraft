//! A quadratic sweep's cross-section, its free nodes moved for its eight-node quadrilaterals: the
//! shell mesher smooths the section's corners as linear quadrilaterals, but a hex20 column takes
//! its section edges along a curve with their middles on the curve, which bends the elements
//! beside a tight arc. Each free node next to such an element goes, by compass search, to where
//! the smallest scaled Jacobian of its eight-node quadrilaterals is largest (the max–min
//! objective of Freitag, *On combining Laplacian and optimization-based mesh smoothing
//! techniques*, AMD 220, ASME 1997), measured at the element's eight nodes and its centre through
//! the serendipity shape functions, leaving out the corner opposite the node, whose Jacobian the
//! node does not change (Zienkiewicz, Taylor and Zhu, *The Finite Element Method: Its
//! Basis and Fundamentals*, 7th ed., 2013, §6.5). A move is kept only when it raises that
//! smallest value and every linear corner still turns left, decided exactly.

use std::collections::HashMap;

use super::arrangement::Q;
use crate::predicates::{Sign, orient2d_finite, snap_to_domain};
use crate::{Error, Result};

/// Sweeps over the free nodes.
const SWEEPS: usize = 3;
/// Compass-search steps per node (the planar mesher's).
const SEARCH_STEPS: usize = 48;

/// The reference coordinates of the serendipity quadrilateral's nodes: corners, then the middles
/// of edges 0–1, 1–2, 2–3, 3–0.
const NODES: [[f64; 2]; 8] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0], [0.0, -1.0], [1.0, 0.0], [0.0, 1.0], [-1.0, 0.0]];

/// The derivatives of the eight serendipity shape functions at (ξ, η).
fn shape_derivatives(xi: f64, eta: f64) -> [[f64; 2]; 8] {
    let mut d = [[0.0; 2]; 8];
    for (k, &[a, b]) in NODES.iter().enumerate() {
        d[k] = if k < 4 {
            [0.25 * a * (1.0 + eta * b) * (2.0 * xi * a + eta * b), 0.25 * b * (1.0 + xi * a) * (xi * a + 2.0 * eta * b)]
        } else if a == 0.0 {
            [-xi * (1.0 + eta * b), 0.5 * b * (1.0 - xi * xi)]
        } else {
            [0.5 * a * (1.0 - eta * eta), -eta * (1.0 + xi * a)]
        };
    }
    d
}

/// The smallest scaled Jacobian of the eight-node quadrilateral `p` (corners counterclockwise,
/// then the edge middles), at its nodes and centre, but for corner `skip` if given (the one
/// corner whose Jacobian does not depend on the corner opposite it).
fn quad8_scaled_jacobian(p: &[Q; 8], skip: Option<usize>) -> f64 {
    let mut least = f64::INFINITY;
    for (s, &[xi, eta]) in NODES.iter().chain(std::iter::once(&[0.0, 0.0])).enumerate() {
        if Some(s) == skip {
            continue;
        }
        let d = shape_derivatives(xi, eta);
        let (mut jx, mut jy) = ([0.0; 2], [0.0; 2]);
        for (k, q) in p.iter().enumerate() {
            jx = [jx[0] + d[k][0] * q[0], jx[1] + d[k][0] * q[1]];
            jy = [jy[0] + d[k][1] * q[0], jy[1] + d[k][1] * q[1]];
        }
        let det = jx[0] * jy[1] - jx[1] * jy[0];
        let scale = jx[0].hypot(jx[1]) * jy[0].hypot(jy[1]);
        least = least.min(if scale > 0.0 { det / scale } else { -1.0 });
    }
    least
}

/// Move the free nodes of the section's quadrilaterals `quads` (per region) for their eight-node
/// elements, whose middles are `mids` on curve edges and the chords' middles elsewhere. A node on
/// an edge only one quadrilateral of its region uses, or on a curve edge, or of a triangle, stays.
/// Returns the nodes moved.
pub(crate) fn improve(nodes: &mut [Q], quads: &[Vec<[u32; 4]>], tris: &[Vec<[u32; 3]>], mids: &HashMap<(u32, u32), (Q, usize)>) -> Result<usize> {
    let n = nodes.len();
    let mut fixed = vec![false; n];
    let mut incident: Vec<Vec<(usize, usize)>> = vec![Vec::new(); n];
    for (r, region) in quads.iter().enumerate() {
        let mut uses: HashMap<(u32, u32), usize> = HashMap::new();
        for q in region {
            for k in 0..4 {
                let (a, b) = (q[k], q[(k + 1) % 4]);
                *uses.entry((a.min(b), a.max(b))).or_default() += 1;
            }
        }
        for (&(a, b), &u) in &uses {
            if u == 1 || mids.contains_key(&(a, b)) {
                for v in [a, b] {
                    if let Some(f) = fixed.get_mut(v as usize) {
                        *f = true;
                    }
                }
            }
        }
        for (i, q) in region.iter().enumerate() {
            for &v in q {
                incident.get_mut(v as usize).ok_or_else(|| Error::Failed("a section node index".into()))?.push((r, i));
            }
        }
    }
    for v in tris.iter().flatten().flatten() {
        if let Some(f) = fixed.get_mut(*v as usize) {
            *f = true;
        }
    }
    // A node belongs to one region unless it is on a curve, which fixes it; so only the free
    // nodes of quadrilaterals with a curved middle move.
    let curved = |q: &[u32; 4]| (0..4).any(|k| mids.contains_key(&(q[k].min(q[(k + 1) % 4]), q[k].max(q[(k + 1) % 4]))));
    let element = |nodes: &[Q], q: &[u32; 4]| -> Option<[Q; 8]> {
        let c = [nodes.get(q[0] as usize)?, nodes.get(q[1] as usize)?, nodes.get(q[2] as usize)?, nodes.get(q[3] as usize)?].map(|p| *p);
        let mut p = [[0.0; 2]; 8];
        p[..4].copy_from_slice(&c);
        for k in 0..4 {
            let (a, b) = (q[k], q[(k + 1) % 4]);
            p[4 + k] = match mids.get(&(a.min(b), a.max(b))) {
                Some(&(m, _)) => m,
                None => [0.5 * (c[k][0] + c[(k + 1) % 4][0]), 0.5 * (c[k][1] + c[(k + 1) % 4][1])],
            };
        }
        Some(p)
    };
    // The worst of `v`'s elements with `v` at `at`, or `None` when a linear corner turns over.
    let patch = |nodes: &mut [Q], v: usize, at: Q| -> Result<Option<f64>> {
        let old = nodes.get(v).copied().ok_or_else(|| Error::Failed("a section node index".into()))?;
        if let Some(x) = nodes.get_mut(v) {
            *x = at;
        }
        let mut least = f64::INFINITY;
        let mut valid = true;
        for &(r, i) in incident.get(v).map(Vec::as_slice).unwrap_or(&[]) {
            let Some(q) = quads.get(r).and_then(|qs| qs.get(i)) else { continue };
            let Some(p) = element(nodes, q) else { continue };
            for k in 0..4 {
                if orient2d_finite(p[(k + 3) % 4], p[k], p[(k + 1) % 4])? != Sign::Positive {
                    valid = false;
                }
            }
            // The corner opposite `v` is measured from nodes `v` does not move.
            let opposite = q.iter().position(|&u| u as usize == v).map(|k| (k + 2) % 4);
            least = least.min(quad8_scaled_jacobian(&p, opposite));
        }
        if let Some(x) = nodes.get_mut(v) {
            *x = old;
        }
        Ok(valid.then_some(least))
    };
    let movable: Vec<usize> = (0..n)
        .filter(|&v| {
            !fixed.get(v).copied().unwrap_or(true)
                && incident.get(v).is_some_and(|inc| inc.iter().any(|&(r, i)| quads.get(r).and_then(|qs| qs.get(i)).is_some_and(curved)))
        })
        .collect();
    let mut moved = 0usize;
    const D: f64 = std::f64::consts::FRAC_1_SQRT_2;
    const DIRS: [[f64; 2]; 8] = [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0], [D, D], [-D, D], [-D, -D], [D, -D]];
    for _ in 0..SWEEPS {
        let mut any = false;
        for &v in &movable {
            let old = nodes.get(v).copied().ok_or_else(|| Error::Failed("a section node index".into()))?;
            let Some(start) = patch(nodes, v, old)? else { continue };
            // The step starts at a quarter of the longest edge from `v`.
            let mut reach = 0.0_f64;
            for &(r, i) in incident.get(v).map(Vec::as_slice).unwrap_or(&[]) {
                let Some(q) = quads.get(r).and_then(|qs| qs.get(i)) else { continue };
                for &u in q {
                    if let Some(p) = nodes.get(u as usize) {
                        reach = reach.max((p[0] - old[0]).hypot(p[1] - old[1]));
                    }
                }
            }
            let (mut at, mut best) = (old, start);
            let mut step = 0.25 * reach;
            let floor = 1e-4 * step;
            for _ in 0..SEARCH_STEPS {
                if !(step > floor) {
                    break;
                }
                let mut stepped = false;
                for d in DIRS {
                    let trial = [snap_to_domain(at[0] + step * d[0]), snap_to_domain(at[1] + step * d[1])];
                    if let Some(s) = patch(nodes, v, trial)?
                        && s > best
                    {
                        (at, best) = (trial, s);
                        stepped = true;
                        break;
                    }
                }
                if !stepped {
                    step *= 0.5;
                }
            }
            if at != old {
                if let Some(x) = nodes.get_mut(v) {
                    *x = at;
                }
                moved += 1;
                any = true;
            }
        }
        if !any {
            break;
        }
    }
    Ok(moved)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_square_quad8_scores_one() {
        let c = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let p = [c[0], c[1], c[2], c[3], [0.5, 0.0], [1.0, 0.5], [0.5, 1.0], [0.0, 0.5]];
        assert!((quad8_scaled_jacobian(&p, None) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn a_free_node_moves_away_from_a_bulging_middle() {
        // A 3 × 2 patch whose bottom middle edge bulges up (a tight arc beneath): the corners on
        // that edge open as the free nodes above them move apart.
        let mut nodes: Vec<Q> = (0..3).flat_map(|j| (0..4).map(move |i| [f64::from(i), f64::from(j)])).collect();
        let quads = vec![vec![[0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [4, 5, 9, 8], [5, 6, 10, 9], [6, 7, 11, 10]]];
        let mut mids: HashMap<(u32, u32), (Q, usize)> = HashMap::new();
        mids.insert((1, 2), ([1.5, 0.3], 0));
        let element = |nodes: &[Q], q: &[u32; 4]| {
            let c = q.map(|v| nodes[v as usize]);
            let mut p = [[0.0; 2]; 8];
            p[..4].copy_from_slice(&c);
            for k in 0..4 {
                let (a, b) = (q[k], q[(k + 1) % 4]);
                p[4 + k] =
                    mids.get(&(a.min(b), a.max(b))).map_or([0.5 * (c[k][0] + c[(k + 1) % 4][0]), 0.5 * (c[k][1] + c[(k + 1) % 4][1])], |x| x.0);
            }
            quad8_scaled_jacobian(&p, None)
        };
        let score = |nodes: &[Q]| quads[0].iter().map(|q| element(nodes, q)).fold(f64::INFINITY, f64::min);
        let before = score(&nodes);
        let moved = improve(&mut nodes, &quads, &[], &mids).unwrap();
        assert!(moved > 0);
        assert!(nodes[5][0] < 1.0 && nodes[6][0] > 2.0, "{:?} {:?}", nodes[5], nodes[6]);
        assert!(score(&nodes) > before, "{before} -> {}", score(&nodes));
    }
}
