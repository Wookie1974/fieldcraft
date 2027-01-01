//! A beam or a frame of beams that nothing holds in turn: a straight beam can
//! spin about its own axis, and a frame held only at points on one line (a portal frame on two
//! pins) can fall over about that line.
//!
//! A pinned support and a roller hold a beam's movements, not its rotations. On a straight line
//! of beams in 3D nothing then holds the turn about the line itself: the stiffness is singular
//! and the solve stops on "singular at node … in rotation about X". This check says so before the
//! solve, naming the beams and what to hold. It looks only where the answer is certain: a piece of
//! mesh made only of beams, all along one line, with at least one support, in a model without
//! couplings, contacts, ties, bonds, springs or connectors (any of which may hold the twist).

use std::collections::{BTreeMap, BTreeSet};

use crate::bcs::{BoundaryCondition, Symmetry, Target};
use crate::check::ResolvedSet;
use crate::{ElementKind, Model};

/// Two directions within this of parallel (the sine of the angle between them) are one line.
const PARALLEL: f64 = 1e-9;
/// A held rotation about a global axis holds the twist when the line has at least this much of
/// that axis.
const ALONG: f64 = 1e-6;
/// At most this many pieces are named.
const LISTED: usize = 10;
/// At most this many elements are returned with each piece.
const MAX_DIAGNOSTIC_ELEMENTS: usize = 100_000;

impl Model {
    /// The straight beam pieces the boundary conditions `bcs` hold but leave free to spin about
    /// their own axis: for each, a sentence and its elements.
    pub(crate) fn spinning_beams(&self, bcs: &[&BoundaryCondition], sets: &BTreeMap<String, ResolvedSet>, planar: bool) -> Vec<(String, Vec<u32>)> {
        // A 2D model's beams turn only in its plane (plane frames, axisymmetric shell meridians):
        // they have no twist to lose.
        if planar
            || bcs.is_empty()
            || !self.elements.values().any(|e| e.kind == ElementKind::Beam2)
            || !self.cyclic_symmetries.is_empty()
            || !self.couplings.is_empty()
            || !self.contacts.is_empty()
            || !self.ties.is_empty()
            || !self.bonds.is_empty()
            || !self.springs.is_empty()
            || !self.connectors.is_empty()
        {
            return Vec::new();
        }
        // The pieces of the mesh: elements joined through shared nodes.
        let mut node_elements: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        for (l, e) in &self.elements {
            for n in &e.nodes {
                node_elements.entry(*n).or_default().push(*l);
            }
        }
        let mut seen: BTreeSet<u32> = BTreeSet::new();
        let mut out = Vec::new();
        for &start in self.elements.keys() {
            if !seen.insert(start) {
                continue;
            }
            let (mut piece, mut stack) = (vec![start], vec![start]);
            while let Some(l) = stack.pop() {
                let Some(e) = self.elements.get(&l) else { continue };
                for n in &e.nodes {
                    for &m in node_elements.get(n).into_iter().flatten() {
                        if seen.insert(m) {
                            piece.push(m);
                            stack.push(m);
                        }
                    }
                }
            }
            // Straight two-node beams only: a beam3 may be curved, and its chord says nothing.
            if !piece.iter().all(|l| self.elements.get(l).is_some_and(|e| e.kind == ElementKind::Beam2)) {
                continue;
            }
            let nodes: BTreeSet<u32> = piece.iter().filter_map(|l| self.elements.get(l)).flat_map(|e| e.nodes.iter().copied()).collect();
            // The supports on the piece: only movements held (anything else may hold the turn).
            let mut held_at: BTreeSet<u32> = BTreeSet::new();
            let mut acting: Vec<&BoundaryCondition> = Vec::new();
            let mut unsure = false;
            for bc in bcs {
                let Some(on) = bc_nodes(bc, sets) else { continue };
                let here: Vec<u32> = on.iter().copied().filter(|n| nodes.contains(n)).collect();
                if here.is_empty() {
                    continue;
                }
                match bc {
                    BoundaryCondition::Displacement { values, .. } if values.iter().any(Option::is_some) => {}
                    BoundaryCondition::Displacement { .. } => continue,
                    BoundaryCondition::Symmetry { .. } => {}
                    _ => unsure = true,
                }
                held_at.extend(here);
                acting.push(bc);
            }
            if unsure || acting.is_empty() {
                continue;
            }
            // The line the piece can turn about: its own, when it is straight; else the line
            // through every held node, when they lie on one.
            let straight = self.line_of(&piece);
            let Some(axis) = straight.or_else(|| self.line_through(&held_at)) else { continue };
            let twist_held = acting.iter().any(|bc| match bc {
                BoundaryCondition::Displacement { values, .. } => {
                    (0..3).any(|k| values.get(3 + k).copied().flatten().is_some() && axis[k].abs() > ALONG)
                }
                BoundaryCondition::Symmetry { plane, .. } => {
                    let n = match plane {
                        Symmetry::X => [1.0, 0.0, 0.0],
                        Symmetry::Y => [0.0, 1.0, 0.0],
                        Symmetry::Z => [0.0, 0.0, 1.0],
                        Symmetry::Normal(n) => unit(*n).unwrap_or([0.0; 3]),
                    };
                    // The rotations about the plane's own axes are held: all but the turn about
                    // its normal, so the twist is held unless the line is that normal.
                    sine(axis, n) > ALONG
                }
                _ => true,
            });
            if !twist_held && out.len() < LISTED {
                let mut elements = piece.clone();
                elements.sort_unstable();
                elements.truncate(MAX_DIAGNOSTIC_ELEMENTS);
                let about = dominant(axis);
                let what = if straight.is_some() {
                    format!("the straight beam of elements {} can spin about its own axis", range(&elements))
                } else {
                    format!("the frame of elements {} can turn about the line through its supports, along {about}", range(&elements))
                };
                out.push((
                    format!(
                        "{what}: its supports hold movements but no rotation about that line, so the stiffness is singular. Hold the rotation about {about} at one support (a Pinned support's \"Hold twist\", or a Displacement support's ur value)"
                    ),
                    elements,
                ));
            }
        }
        out
    }

    /// The direction of the line through the nodes `held`, when they lie on one and are not all
    /// at one point (within a millionth of their spread).
    fn line_through(&self, held: &BTreeSet<u32>) -> Option<[f64; 3]> {
        let pts: Vec<[f64; 3]> = held.iter().filter_map(|n| self.nodes.get(n)).map(|n| n.xyz).collect();
        let p0 = *pts.first()?;
        let d = |a: [f64; 3], b: [f64; 3]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
        let p1 = pts.iter().copied().max_by(|a, b| d(p0, *a).total_cmp(&d(p0, *b)))?;
        let spread = d(p0, p1);
        let axis = unit([p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]])?;
        let on_line = pts.iter().all(|p| {
            let v = [p[0] - p0[0], p[1] - p0[1], p[2] - p0[2]];
            let c = [v[1] * axis[2] - v[2] * axis[1], v[2] * axis[0] - v[0] * axis[2], v[0] * axis[1] - v[1] * axis[0]];
            (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt() <= 1e-6 * spread
        });
        on_line.then_some(axis)
    }

    /// The unit direction of a piece made only of beams, all along one straight line; `None`
    /// for anything else (a frame, a piece with shells or solids, a bent line).
    fn line_of(&self, piece: &[u32]) -> Option<[f64; 3]> {
        let mut axis: Option<[f64; 3]> = None;
        let mut origin: Option<[f64; 3]> = None;
        for l in piece {
            let e = self.elements.get(l)?;
            if !matches!(e.kind, ElementKind::Beam2 | ElementKind::Beam3) {
                return None;
            }
            let a = self.nodes.get(e.nodes.first()?)?.xyz;
            let b = self.nodes.get(e.nodes.get(1)?)?.xyz;
            let d = unit([b[0] - a[0], b[1] - a[1], b[2] - a[2]])?;
            let o = *origin.get_or_insert(a);
            match axis {
                None => axis = Some(d),
                Some(x) => {
                    if sine(x, d) > PARALLEL {
                        return None;
                    }
                    // On the same line, not a parallel one beside it.
                    if let Some(off) = unit([a[0] - o[0], a[1] - o[1], a[2] - o[2]])
                        && sine(x, off) > 1e-6
                    {
                        return None;
                    }
                }
            }
        }
        axis
    }
}

/// The nodes a boundary condition acts on, from the resolved sets; `None` for a reference point.
fn bc_nodes<'a>(bc: &BoundaryCondition, sets: &'a BTreeMap<String, ResolvedSet>) -> Option<&'a [u32]> {
    match bc.target() {
        Target::Set(name) => sets.get(name).map(|r| r.nodes.as_slice()),
        _ => None,
    }
}

fn unit(v: [f64; 3]) -> Option<[f64; 3]> {
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    (n > 0.0 && n.is_finite()).then(|| v.map(|c| c / n))
}

/// The sine of the angle between unit vectors `a` and `b`.
fn sine(a: [f64; 3], b: [f64; 3]) -> f64 {
    let c = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt()
}

/// The global axis a line runs most along, as the forms name it.
fn dominant(a: [f64; 3]) -> &'static str {
    let k = (0..3).max_by(|&i, &j| a[i].abs().total_cmp(&a[j].abs())).unwrap_or(0);
    ["X", "Y", "Z"][k]
}

/// `1-20`, or `1-5, 9` for labels not in one run.
fn range(labels: &[u32]) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut i = 0;
    while i < labels.len() && parts.len() < 6 {
        let start = labels[i];
        let mut end = start;
        while i + 1 < labels.len() && labels[i + 1] == end.saturating_add(1) {
            i += 1;
            end = labels[i];
        }
        parts.push(if start == end { start.to_string() } else { format!("{start}-{end}") });
        i += 1;
    }
    if i < labels.len() {
        parts.push("…".into());
    }
    parts.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::ResolvedSet;

    /// A straight beam on two pins: free to spin in 3D, held in 2D (no twist there); a held turn
    /// about its axis, or a curved beam3, says nothing.
    #[test]
    fn a_straight_beam_on_pins_spins_only_in_3d() {
        let mut m = Model::default();
        for (l, x) in [(1, 0.0), (2, 1.0), (3, 2.0)] {
            m.set_node(l, [x, 0.0, 0.0]).unwrap();
        }
        m.set_element(1, ElementKind::Beam2, vec![1, 2]).unwrap();
        m.set_element(2, ElementKind::Beam2, vec![2, 3]).unwrap();
        let ends = |n: u32| ResolvedSet { nodes: vec![n], ..ResolvedSet::default() };
        let sets: BTreeMap<String, ResolvedSet> = [("a".to_string(), ends(1)), ("b".to_string(), ends(3))].into();
        let pin = |set: &str, twist: Option<f64>| BoundaryCondition::Displacement {
            target: Target::Set(set.into()),
            values: [Some(0.0), Some(0.0), Some(0.0), twist, None, None],
        };
        let (a, b) = (pin("a", None), pin("b", None));
        assert_eq!(m.spinning_beams(&[&a, &b], &sets, false).len(), 1);
        assert!(m.spinning_beams(&[&a, &b], &sets, true).is_empty(), "2D");
        let held = pin("a", Some(0.0));
        assert!(m.spinning_beams(&[&held, &b], &sets, false).is_empty(), "twist held");
        let about_y =
            BoundaryCondition::Displacement { target: Target::Set("a".into()), values: [Some(0.0), Some(0.0), Some(0.0), None, Some(0.0), None] };
        assert_eq!(m.spinning_beams(&[&about_y, &b], &sets, false).len(), 1, "a turn about Y holds no twist about X");
    }
}
