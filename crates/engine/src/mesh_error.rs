//! How much higher the largest stress of a linear static step may be than shown, for the mesh's own
//! error: one figure from one solve.
//!
//! The exact stress has no steps between elements of one material and thickness. The finite element
//! one has, and the nodal averages smooth them over. The distance of the elements' own stresses
//! from the averages is the error measure of O. C. Zienkiewicz and J. Z. Zhu, *A simple error
//! estimator and adaptive procedure for practical engineering analysis*, Int. J. Numer. Meth. Eng.
//! 24:337-357, 1987. It is read here at every node and added [`TIMES`] (or [`TIMES_QUADRATIC`]) to the stress there: where
//! the sum passes the largest stress shown, that one may be too low, or the largest may be elsewhere
//! (a coarse mesh misses the bending at a clamped edge and shows the wall beside it). It is no error
//! bound: two elements through a wall have few neighbours to disagree with, and one has none. That one is counted
//! from the mesh instead ([`one_through`]).
//!
//! In a sharp inner corner ([`fieldcraft_model::corners`]), and at a node that is pushed or held
//! alone, no mesh is fine enough, as the exact stress is infinite. Those get words of their own.

use std::collections::BTreeMap;

use fieldcraft_fem::rotation::{Mat3, rotate};
use fieldcraft_model::{BoundaryCondition, ElementKind, Load, Model, SectionKind};
use fieldcraft_solver::StaticResult;
use serde_json::{Value, json};

use crate::Result;

/// How much higher the largest stress may be, as a share of it, before the mesh is called too coarse
/// for it. A choice, measured with [`TIMES`] on meshes of parts with known stresses
/// (worked-examples/trust/mesh on the fork branch claude/worked-examples).
const COARSE: f64 = 0.10;

/// How many times the disagreement the stress may be off, for linear elements. A choice from the same
/// meshes: with 2 the warning finds most stresses that are more than 10 % off.
const TIMES: f64 = 2.0;

/// The same for elements with nodes in the middle of their edges, but not for tetrahedra. Their stresses
/// agree far better with one another for the same error, so 2 finds few of them. Those of quadratic
/// tetrahedra disagree as much as linear elements do while the average is right.
const TIMES_QUADRATIC: f64 = 4.0;

/// How many times as large the outer side of a wall may be as the inner one before one element through it is
/// called too few. In a thick tube under pressure the hoop stress is proportional to 1 + b²/r² (Lamé; S. P.
/// Timoshenko and J. N. Goodier, *Theory of Elasticity*, 3rd ed., §28). An element that shows the mean of the two
/// sides is then (k² − 1) / 2 (k² + 1) too low at the inner one, k = b/a: that is [`COARSE`] at
/// k² = (1 + 2 COARSE) / (1 − 2 COARSE) = 1.5.
const WIDENS: f64 = 1.224_744_871_391_589;

/// How much higher the stress in a sharp corner must be than everywhere else to decide the largest
/// one, as [`crate::fatigue::decided_by_a_corner`] has it for a life (4 % of stress).
const CORNER_DECIDES: f64 = 1.04;

/// The cosine of the angle between the normals of two shell elements up to which they are one
/// smooth surface: 40 degrees, a tube of 9 flat elements.
const SMOOTH: f64 = 0.766_044_443_118_978;

/// Which side of its elements the stress is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Side {
    Solid,
    Top,
    Bottom,
}

/// Why the stress at a place never settles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Endless {
    Corner,
    OneNodeLoaded,
    OneNodeHeld,
}

/// What [`at_the_peak`] found.
#[derive(Debug, Clone, PartialEq)]
pub struct MeshError {
    /// The node where the largest stress is, or may be.
    pub node: u32,
    side: Side,
    /// The von Mises stress there, averaged over the elements that continue one another smoothly.
    stress: f64,
    /// How much higher than the largest stress of the step it may be there, as a share of that.
    pub may_rise: f64,
    /// The largest von Mises stress of the step, of both sides of every shell.
    largest: f64,
    /// Whether the largest stress itself is at this node.
    largest_here: bool,
    endless: Option<Endless>,
    /// Whether the elements there have second order already.
    quadratic: bool,
    /// The element at the largest stress that makes up the whole wall, if one does.
    wall: Option<OneThrough>,
}

/// One element's stresses on one side, with what decides which neighbours it may be compared with.
struct Patch<'a> {
    nodes: &'a [u32],
    side: Side,
    stress: &'a [[f64; 6]],
    /// Its section's number: another material or thickness may have a step in its stress.
    section: usize,
    /// How many times its disagreement with its neighbours counts.
    times: f64,
    normal: Option<[f64; 3]>,
}

impl Patch<'_> {
    /// The stress `s` of `other` as this element would have it, where `other` continues it smoothly, so
    /// that their exact stresses agree where they meet; `None` where it does not. Flat shell elements
    /// on a curved surface each have the stress in their own plane: the neighbour's is turned into
    /// this one's.
    fn seen_from_here(&self, other: &Patch, s: &[f64; 6]) -> Option<[f64; 6]> {
        if self.section != other.section {
            return None;
        }
        match (self.normal, other.normal) {
            (None, None) => Some(*s),
            (Some(a), Some(b)) => {
                // Neighbours numbered the other way round: one's top is the other's underside.
                let b = if self.side == other.side { b } else { b.map(|x| -x) };
                let along: f64 = a.iter().zip(b).map(|(x, y)| x * y).sum();
                (along >= SMOOTH).then(|| rotate(&turn(b, a, along), s))
            }
            _ => None,
        }
    }
}

/// The smallest rotation that takes the unit vector `from` to `to`; `along` is their scalar product,
/// not -1 (Rodrigues' formula).
fn turn(from: [f64; 3], to: [f64; 3], along: f64) -> Mat3 {
    let [x, y, z] = fieldcraft_fem::frame::cross(from, to);
    let k = 1.0 / (1.0 + along);
    [
        [along + k * x * x, k * x * y - z, k * x * z + y],
        [k * x * y + z, along + k * y * y, k * y * z - x],
        [k * x * z - y, k * y * z + x, along + k * z * z],
    ]
}

fn times(kind: ElementKind) -> f64 {
    if kind.is_quadratic() && kind != ElementKind::Tet10 { TIMES_QUADRATIC } else { TIMES }
}

fn patches<'a>(model: &'a Model, r: &'a StaticResult) -> Result<Vec<Patch<'a>>> {
    // Sections that give the same material and thickness are one.
    let mut kinds: Vec<(&str, u64)> = Vec::new();
    let mut section_of: BTreeMap<u32, usize> = BTreeMap::new();
    for s in model.sections().values() {
        let thickness = match &s.kind {
            SectionKind::Shell { thickness, .. } | SectionKind::PlaneStress { thickness } => *thickness,
            _ => 0.0,
        };
        let key = (s.material.as_str(), thickness.to_bits());
        let k = kinds.iter().position(|x| *x == key).unwrap_or_else(|| {
            kinds.push(key);
            kinds.len() - 1
        });
        section_of.extend(model.resolve_set(&s.set)?.elements.iter().map(|e| (*e, k)));
    }
    let mut out = Vec::new();
    for e in &r.elements {
        let Some((m, k)) = model.element(e.label).zip(section_of.get(&e.label)) else { continue };
        // A truss's stress lies along it alone, whatever the mesh.
        if m.kind.dimension() > 1 {
            out.push(Patch { nodes: &m.nodes, side: Side::Solid, stress: &e.nodal, section: *k, times: times(m.kind), normal: None });
        }
    }
    for e in &r.shells {
        let Some((m, k)) = model.element(e.label).zip(section_of.get(&e.label)) else { continue };
        let [_, _, n] = e.stress.axes;
        for (side, stress) in [(Side::Top, &e.stress.top), (Side::Bottom, &e.stress.bottom)] {
            out.push(Patch { nodes: &m.nodes, side, stress, section: *k, times: times(m.kind), normal: Some(n) });
        }
    }
    Ok(out)
}

/// Where the largest stress of a linear static step is or may be, and by how much it may be higher.
/// `None` without a stress.
pub fn at_the_peak(model: &Model, r: &StaticResult) -> Result<Option<MeshError>> {
    let patches = patches(model, r)?;
    let mut at: BTreeMap<u32, Vec<(usize, [f64; 6])>> = BTreeMap::new();
    for (i, p) in patches.iter().enumerate() {
        for (n, s) in p.nodes.iter().zip(p.stress) {
            at.entry(*n).or_default().push((i, *s));
        }
    }
    // The average at a node over the elements that continue the patch there.
    let average = |p: &Patch, node: u32| {
        let (mut sum, mut count) = ([0.0; 6], 0.0);
        for (k, s) in at.get(&node).into_iter().flatten() {
            if let Some(s) = patches.get(*k).and_then(|q| p.seen_from_here(q, s)) {
                sum.iter_mut().zip(s).for_each(|(a, b)| *a += b);
                count += 1.0;
            }
        }
        (count > 0.0).then(|| sum.map(|x| x / count))
    };
    // How much the stress of each element may be off: its mean distance from the averages at its nodes,
    // times its factor.
    let apart: Vec<f64> = patches
        .iter()
        .map(|p| {
            let (mut total, mut count) = (0.0, 0.0);
            for (n, s) in p.nodes.iter().zip(p.stress) {
                let Some(mean) = average(p, *n) else { continue };
                let mut apart = *s;
                apart.iter_mut().zip(mean).for_each(|(a, b)| *a -= b);
                total += fieldcraft_fem::von_mises(&apart);
                count += 1.0;
            }
            if count > 0.0 { p.times * total / count } else { 0.0 }
        })
        .collect();
    let corners = model.sharp_corners();
    // The largest stress, the largest away from sharp corners, and the largest there may be.
    let (mut peak, mut away) = ((0.0_f64, 0, Side::Solid), 0.0_f64);
    let mut highest = (0.0_f64, 0.0_f64, 0, Side::Solid);
    for p in &patches {
        for n in p.nodes {
            let Some(v) = average(p, *n).map(|s| fieldcraft_fem::von_mises(&s)).filter(|v| v.is_finite()) else { continue };
            let (mut total, mut count) = (0.0, 0.0);
            for (k, s) in at.get(n).into_iter().flatten() {
                if patches.get(*k).is_some_and(|q| p.seen_from_here(q, s).is_some()) {
                    total += apart.get(*k).copied().unwrap_or(0.0);
                    count += 1.0;
                }
            }
            let may = v + if count > 0.0 { total / count } else { 0.0 };
            if v > peak.0 {
                peak = (v, *n, p.side);
            }
            if may > highest.0 {
                highest = (may, v, *n, p.side);
            }
            if !corners.near.contains(n) {
                away = away.max(v);
            }
        }
    }
    let (largest, peak_node, peak_side) = peak;
    if largest <= 0.0 {
        return Ok(None);
    }
    let (may, stress, node, side) = highest;
    let may_rise = (may / largest - 1.0).max(0.0);
    let found = |node, side, stress, endless| {
        let quadratic = model.elements().values().filter(|e| e.nodes.contains(&node)).all(|e| e.kind.is_quadratic());
        MeshError {
            node,
            side,
            stress,
            may_rise,
            largest,
            largest_here: node == peak_node,
            endless,
            quadratic,
            wall: (peak_side == Side::Solid).then(|| one_through(model, &r.step, peak_node)).flatten(),
        }
    };
    if corners.near.contains(&peak_node) && largest > CORNER_DECIDES * away || corners.near.contains(&node) && may_rise > COARSE {
        let (node, side, stress) = if corners.near.contains(&peak_node) { (peak_node, peak_side, largest) } else { (node, side, stress) };
        return Ok(Some(found(node, side, stress, Some(Endless::Corner))));
    }
    if let Some(endless) = alone(model, &r.step, peak_node) {
        return Ok(Some(found(peak_node, peak_side, largest, Some(endless))));
    }
    Ok(Some(found(node, side, stress, None)))
}

/// Whether the step pushes or holds the node `node` by itself. A row of neighbours each pushed or held
/// alone is a spread load written node by node, and does not count.
fn alone(model: &Model, step: &str, node: u32) -> Option<Endless> {
    let step = model.step(step)?;
    let only = |set: Option<&str>| {
        let nodes = set.and_then(|name| model.resolve_set_partial(name)).map(|s| s.nodes).unwrap_or_default();
        nodes.first().copied().filter(|_| nodes.len() == 1)
    };
    let pushed: Vec<u32> = step
        .loads
        .iter()
        .filter_map(|l| match model.load(l)? {
            Load::Force { target, .. } | Load::Moment { target, .. } => only(target.set()),
            _ => None,
        })
        .collect();
    let held: Vec<u32> = step.boundary_conditions.iter().filter_map(|b| only(model.boundary_condition(b)?.target().set())).collect();
    let single = |list: &[u32]| {
        let beside = |n: &u32| *n != node && model.elements().values().any(|e| e.nodes.contains(&node) && e.nodes.contains(n));
        list.contains(&node) && !list.iter().any(beside)
    };
    // The nodes beside a pushed one share its elements, and with a coarse mesh one of them may show the
    // largest stress.
    let beside = |list: &[u32]| match list {
        [n] => model.elements().values().any(|e| e.nodes.contains(&node) && e.nodes.contains(n)),
        _ => false,
    };
    if single(&pushed) || beside(&pushed) { Some(Endless::OneNodeLoaded) } else { single(&held).then_some(Endless::OneNodeHeld) }
}

/// One element from one free side of the part to the other ([`one_through`]).
#[derive(Debug, Clone, Copy, PartialEq)]
struct OneThrough {
    element: u32,
    /// How many times as large the larger of the two sides is: in a curved wall of inner radius a and
    /// outer radius b, b/a.
    widens: f64,
}

/// An element at `node` with two opposite sides on the part's surface, the node on one of them: counted from
/// the mesh alone. Of several the one whose sides differ most. Sides held by the step's supports are none (a
/// symmetry plane, the two ends of a slice), nor are those of shells. Triangles, tetrahedra and pyramids have
/// no opposite sides and are not judged.
fn one_through(model: &Model, step: &str, node: u32) -> Option<OneThrough> {
    // The directions each node is held in.
    let mut held: BTreeMap<u32, Vec<[f64; 3]>> = BTreeMap::new();
    for bc in model.step(step)?.boundary_conditions.iter().filter_map(|b| model.boundary_condition(b)) {
        let axis = |k: usize| std::array::from_fn(|i| if i == k { 1.0 } else { 0.0 });
        let along: Vec<[f64; 3]> = match bc {
            BoundaryCondition::Fixed { .. } => (0..3).map(axis).collect(),
            BoundaryCondition::Displacement { values, .. } => (0..3).filter(|k| values[*k].is_some()).map(axis).collect(),
            BoundaryCondition::Symmetry { plane, .. } => plane.unit_normal().into_iter().collect(),
            _ => continue,
        };
        for n in bc.target().set().and_then(|set| model.resolve_set_partial(set)).map(|s| s.nodes).unwrap_or_default() {
            held.entry(n).or_default().extend(&along);
        }
    }
    let revolved = model.sections().values().any(|s| matches!(s.kind, SectionKind::Axisymmetric { .. }));
    let mut best: Option<OneThrough> = None;
    for (label, e) in model.elements().iter().filter(|(_, e)| e.nodes.contains(&node)) {
        let sides: &[&[usize]] = match e.kind.dimension() {
            3 => e.kind.faces(),
            2 => e.kind.edges(),
            _ => continue,
        };
        let corners = e.kind.corner_count();
        let sides: Vec<Vec<u32>> =
            sides.iter().map(|side| side.iter().filter(|k| **k < corners).filter_map(|k| e.nodes.get(*k).copied()).collect()).collect();
        let free = |side: &[u32]| {
            !across(model, side).is_some_and(|d| side.iter().all(|n| held.get(n).is_some_and(|h| h.iter().any(|a| dot(a, &d).abs() > 0.5))))
                && !model.elements().iter().any(|(other, o)| other != label && side.iter().all(|n| o.nodes.contains(n)))
        };
        for (i, a) in sides.iter().enumerate() {
            for b in sides.iter().skip(i + 1) {
                if a.iter().any(|n| b.contains(n)) || !(a.contains(&node) || b.contains(&node)) || !free(a) || !free(b) {
                    continue;
                }
                let (Some(x), Some(y)) = (extent(model, a, revolved), extent(model, b, revolved)) else { continue };
                let widens = x.max(y) / x.min(y);
                if widens.is_finite() && best.is_none_or(|w| widens > w.widens) {
                    best = Some(OneThrough { element: *label, widens });
                }
            }
        }
    }
    best
}

fn dot(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// The vector across a side, by its corners, as long as the side is large: an edge of a model in the XY plane
/// turned by a right angle, a face's area along its normal.
fn area(model: &Model, corners: &[u32]) -> Option<[f64; 3]> {
    let p = corners.iter().map(|n| model.node(*n).map(|n| n.xyz)).collect::<Option<Vec<_>>>()?;
    let (first, rest) = p.split_first()?;
    let from: Vec<[f64; 3]> = rest.iter().map(|q| std::array::from_fn(|k| q[k] - first[k])).collect();
    if let [[x, y, _]] = from[..] {
        return Some([y, -x, 0.0]);
    }
    let twice = from.windows(2).filter_map(|w| Some(fieldcraft_fem::frame::cross(*w.first()?, *w.get(1)?)));
    Some(twice.fold([0.0; 3], |a, b| std::array::from_fn(|k| a[k] + 0.5 * b[k])))
}

/// The size of a side; of an edge of a body of revolution about Y the surface it sweeps, per radian.
fn extent(model: &Model, corners: &[u32], revolved: bool) -> Option<f64> {
    let a = area(model, corners)?;
    let radius = || Some(corners.iter().map(|n| model.node(*n).map(|n| n.xyz[0])).sum::<Option<f64>>()? / corners.len() as f64);
    Some(dot(&a, &a).sqrt() * if revolved { radius()? } else { 1.0 })
}

/// The unit normal of a side.
fn across(model: &Model, corners: &[u32]) -> Option<[f64; 3]> {
    let a = area(model, corners)?;
    let length = dot(&a, &a).sqrt();
    (length > 0.0).then(|| a.map(|x| x / length))
}

impl MeshError {
    /// For the solve's reply.
    pub fn to_json(&self) -> Value {
        json!({
            "node": self.node,
            "surface": match self.side { Side::Solid => Value::Null, Side::Top => json!("top"), Side::Bottom => json!("bottom") },
            "stress": self.stress,
            "largest": self.largest,
            "may_rise": self.may_rise,
            "settles": self.endless.is_none(),
            "one_through": self.wall.map(|w| json!({"element": w.element, "widens": w.widens})),
        })
    }

    /// What to tell the user, if anything.
    pub fn warning(&self) -> Option<String> {
        let side = match self.side {
            Side::Solid => "",
            Side::Top => " (top of the shell)",
            Side::Bottom => " (underside of the shell)",
        };
        let Self { node, may_rise, .. } = self;
        let percent = 100.0 * may_rise;
        let finer = if self.quadratic { "Halve the element size there" } else { "Halve the element size there, or use second-order elements" };
        match self.endless {
            Some(Endless::Corner) => Some(format!(
                "the largest stress sits in a sharp inner corner, at node {node}{side}. The exact stress there is infinite: it rises with every finer mesh and is not the part's. Model the fillet, or read the stress beside the corner"
            )),
            Some(Endless::OneNodeLoaded) => Some(format!(
                "the largest stress, at node {node}{side}, sits at or beside a node that is pushed by itself. The exact stress there is infinite and rises with every finer mesh. Spread the force over a face, or read the stress beside it"
            )),
            Some(Endless::OneNodeHeld) => Some(format!(
                "the largest stress, at node {node}{side}, sits where one node is held by itself. The exact stress there is infinite and rises with every finer mesh. Hold a face, or read the stress beside it"
            )),
            None if *may_rise > COARSE && self.largest_here => Some(format!(
                "the mesh is coarse for the largest stress, at node {node}{side}: neighbouring elements disagree so much there that it may be about {percent:.0} % higher. {finer}, and solve again until the stress stays"
            )),
            None if *may_rise <= COARSE => self.wall.filter(|w| w.widens > WIDENS).map(|w| {
                format!(
                    "the wall at the largest stress, at node {node}, is one element thick (element {}) and its two sides differ {:.1} times in size. The stress changes much through such a wall, and one element shows little of it, without a neighbour to disagree with: use 8 linear or 4 second-order elements through the wall, and solve again until the stress stays",
                    w.element, w.widens
                )
            }),
            None => Some(format!(
                "the largest stress may be in another place than shown, and about {percent:.0} % higher: at node {node}{side} neighbouring elements disagree so much that the mesh is too coarse to tell. {finer}, and solve again until the stress stays"
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Session;

    fn run(s: &mut Session, command: &str, params: Value) -> Value {
        s.execute(command, &params).unwrap_or_else(|e| panic!("{command}: {e}"))
    }

    /// The step's `mesh_at_peak` and the warning about its largest stress.
    fn solved(s: &mut Session) -> (Value, String) {
        let r = run(s, "solve.static", json!({}));
        let warnings = r["warnings"].as_array().unwrap().iter().filter_map(Value::as_str).filter(|w| w.contains("largest stress"));
        (r["mesh_at_peak"].clone(), warnings.collect::<Vec<_>>().join("\n"))
    }

    fn named(s: &mut Session, name: &str, geometry: Value) {
        run(s, "model.set.create", json!({"name": name, "geometry": [geometry]}));
    }

    /// A bar of 100 x 10 x 10 mm in `kind`, held at one end.
    fn bar(kind: &str, divisions: [u32; 3]) -> Session {
        let mut s = Session::default();
        run(&mut s, "model.units", json!({"system": "mm-t-s-N-MPa"}));
        let corners = json!([[0, 0, 0], [100, 0, 0], [100, 10, 0], [0, 10, 0], [0, 0, 10], [100, 0, 10], [100, 10, 10], [0, 10, 10]]);
        run(&mut s, "mesh.block", json!({"body": "B", "kind": kind, "corners": corners, "divisions": divisions, "faces": {"6": "root", "4": "tip"}}));
        named(&mut s, "all", json!({"body": "B"}));
        named(&mut s, "root", json!({"body": "B", "face": "root"}));
        named(&mut s, "tip", json!({"body": "B", "face": "tip"}));
        run(&mut s, "model.material.create", json!({"name": "M", "elastic": {"type": "isotropic", "young": 200000, "poisson": 0}}));
        run(&mut s, "model.section.create", json!({"name": "s", "set": "all", "material": "M", "kind": {"type": "solid"}}));
        run(&mut s, "model.boundary_condition.create", json!({"name": "root", "type": "fixed", "target": {"set": "root"}}));
        s
    }

    fn step(s: &mut Session, load: Value) {
        run(s, "model.load.create", load);
        run(s, "model.step.create", json!({"name": "S", "procedure": {"type": "static"}, "boundary_conditions": ["root"], "loads": ["F"]}));
    }

    #[test]
    fn a_bar_in_even_tension_is_silent_and_one_bent_with_few_bricks_is_not() {
        let mut s = bar("hex8", [5, 1, 1]);
        step(&mut s, json!({"name": "F", "type": "traction", "set": "tip", "vector": [60, 0, 0]}));
        let (found, warning) = solved(&mut s);
        assert!(found["may_rise"].as_f64().unwrap() < 1e-9 && warning.is_empty(), "{found} {warning}");
        assert!((found["largest"].as_f64().unwrap() - 60.0).abs() < 1e-6);
        // 6 F L / (b h²) = 60 MPa at the root; five linear bricks show 37.
        let bent = json!({"name": "F", "type": "traction", "set": "tip", "vector": [0, 0, 1]});
        let mut s = bar("hex8", [5, 1, 1]);
        step(&mut s, bent.clone());
        let (found, warning) = solved(&mut s);
        assert!(found["may_rise"].as_f64().unwrap() > 0.3 && warning.contains("the mesh is coarse"), "{found} {warning}");
        let mut s = bar("hex20", [10, 1, 1]);
        step(&mut s, bent);
        let (found, warning) = solved(&mut s);
        assert!(found["may_rise"].as_f64().unwrap() < 0.02 && warning.is_empty(), "{found} {warning}");
    }

    #[test]
    fn one_pushed_node_never_settles_but_a_row_of_them_does() {
        let pushed = |rows: &[[f64; 3]]| {
            let mut s = bar("hex8", [10, 2, 2]);
            let mut loads = Vec::new();
            for (i, at) in rows.iter().enumerate() {
                let node =
                    s.model.nodes().iter().find(|(_, n)| n.xyz.iter().zip(at).all(|(a, b)| (a - b * 1e-3).abs() < 1e-9)).map(|(l, _)| *l).unwrap();
                let name = format!("F{i}");
                run(&mut s, "model.set.create", json!({"name": name, "nodes": [node]}));
                run(&mut s, "model.load.create", json!({"name": name, "type": "force", "target": {"set": name}, "vector": [5000, 0, 0]}));
                loads.push(name);
            }
            run(&mut s, "model.step.create", json!({"name": "S", "procedure": {"type": "static"}, "boundary_conditions": ["root"], "loads": loads}));
            solved(&mut s)
        };
        // Along the bar, so that the place of the force decides and no bending.
        let (found, warning) = pushed(&[[100.0, 5.0, 5.0]]);
        assert!(found["settles"] == json!(false) && warning.contains("pushed by itself"), "{found} {warning}");
        let (found, warning) = pushed(&[[100.0, 0.0, 5.0], [100.0, 5.0, 5.0], [100.0, 10.0, 5.0]]);
        assert!(found["settles"] == json!(true) && !warning.contains("pushed by itself"), "{found} {warning}");
    }

    /// A thick tube under pressure, inner radius 10 and outer 20 mm, one element through its wall: nothing
    /// disagrees, and the stress is far too low. A thin tube, of 10 and 11 mm, is not blamed, nor is the thick one
    /// with two elements for having one.
    #[test]
    fn one_element_through_a_thick_wall_is_said() {
        let tube = |outer: f64, through: u32| {
            let mut s = Session::default();
            run(&mut s, "model.units", json!({"system": "mm-t-s-N-MPa"}));
            for i in 0..=through {
                for (k, y) in [(0, 0.0), (1, 5.0)] {
                    let x = 10.0 + (outer - 10.0) * f64::from(i) / f64::from(through);
                    run(&mut s, "mesh.node.add", json!({"label": 2 * i + k + 1, "xyz": [x, y, 0]}));
                }
            }
            for i in 0..through {
                run(&mut s, "mesh.element.add", json!({"label": i + 1, "kind": "quad4", "nodes": [2 * i + 1, 2 * i + 3, 2 * i + 4, 2 * i + 2]}));
            }
            run(&mut s, "model.set.create", json!({"name": "all", "elements": (1..=through).collect::<Vec<_>>()}));
            run(&mut s, "model.set.create", json!({"name": "ends", "nodes": (1..=2 * through + 2).collect::<Vec<_>>()}));
            run(&mut s, "model.set.create", json!({"name": "bore", "edges": [{"element": 1, "edge": 4}]}));
            run(&mut s, "model.material.create", json!({"name": "M", "elastic": {"type": "isotropic", "young": 200000, "poisson": 0.3}}));
            run(&mut s, "model.section.create", json!({"name": "s", "set": "all", "material": "M", "kind": {"type": "axisymmetric"}}));
            run(
                &mut s,
                "model.boundary_condition.create",
                json!({"name": "root", "type": "displacement", "target": {"set": "ends"}, "values": [null, 0, null, null, null, null]}),
            );
            step(&mut s, json!({"name": "F", "type": "pressure", "set": "bore", "magnitude": 100}));
            solved(&mut s)
        };
        let (found, warning) = tube(20.0, 1);
        // Lamé, with nothing along the axis: 166.7 MPa round the bore and −100 across it, ν times their sum along: 231.3 MPa.
        assert!(found["largest"].as_f64().unwrap() < 200.0 && found["may_rise"].as_f64().unwrap() < 1e-9, "{found}");
        assert!(
            (found["one_through"]["widens"].as_f64().unwrap() - 2.0).abs() < 1e-12 && warning.contains("is one element thick"),
            "{found} {warning}"
        );
        let (found, warning) = tube(11.0, 1);
        assert!(found["one_through"]["element"] == json!(1) && warning.is_empty(), "{found} {warning}");
        let (found, warning) = tube(20.0, 2);
        assert!(found["one_through"].is_null() && !warning.contains("one element thick"), "{found} {warning}");
    }

    /// A tube of 16 flat shells under pressure has the same stress all round, each element in its own
    /// plane: no disagreement. And turning a stress with a shell turns it into its neighbour's.
    #[test]
    fn the_angle_between_flat_shells_on_a_tube_is_no_disagreement() {
        let mut s = Session::default();
        run(&mut s, "model.units", json!({"system": "mm-t-s-N-MPa"}));
        let n = 16;
        for k in 0..2 {
            for i in 0..n {
                let a = 2.0 * std::f64::consts::PI * f64::from(i) / f64::from(n);
                run(&mut s, "mesh.node.add", json!({"label": k * n + i + 1, "xyz": [100.0 * libm::cos(a), 100.0 * libm::sin(a), 20 * k]}));
            }
        }
        for i in 0..n {
            let j = (i + 1) % n;
            run(&mut s, "mesh.element.add", json!({"label": i + 1, "kind": "quad4", "nodes": [i + 1, j + 1, n + j + 1, n + i + 1]}));
        }
        let all: Vec<i32> = (1..=n).collect();
        let faces: Vec<Value> = all.iter().map(|e| json!({"element": e, "face": 1})).collect();
        run(&mut s, "model.set.create", json!({"name": "all", "elements": all}));
        run(&mut s, "model.set.create", json!({"name": "outside", "faces": faces}));
        run(&mut s, "model.set.create", json!({"name": "ring", "nodes": (1..=2 * n).collect::<Vec<i32>>()}));
        run(&mut s, "model.material.create", json!({"name": "M", "elastic": {"type": "isotropic", "young": 200000, "poisson": 0.3}}));
        run(&mut s, "model.section.create", json!({"name": "s", "set": "all", "material": "M", "kind": {"type": "shell", "thickness": 1}}));
        for (name, node, values) in [
            ("a", 1, json!([null, 0, 0, null, null, null])),
            ("b", 9, json!([null, 0, 0, null, null, null])),
            ("c", 5, json!([0, null, 0, null, null, null])),
        ] {
            run(&mut s, "model.set.create", json!({"name": name, "nodes": [node]}));
            run(&mut s, "model.boundary_condition.create", json!({"name": name, "type": "displacement", "target": {"set": name}, "values": values}));
        }
        run(&mut s, "model.load.create", json!({"name": "F", "type": "pressure", "set": "outside", "magnitude": -1}));
        run(
            &mut s,
            "model.step.create",
            json!({"name": "S", "procedure": {"type": "static"}, "boundary_conditions": ["a", "b", "c"], "loads": ["F"]}),
        );
        let (found, warning) = solved(&mut s);
        assert!(found["may_rise"].as_f64().unwrap() < 0.02 && warning.is_empty(), "{found} {warning}");

        let (a, b): ([f64; 3], [f64; 3]) = ([0.6, 0.0, 0.8], [0.0, 0.6, 0.8]);
        let along: f64 = a.iter().zip(b).map(|(x, y)| x * y).sum();
        let turned = fieldcraft_fem::rotation::apply(&turn(a, b, along), &a);
        assert!(turned.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-15), "{turned:?}");
    }

    #[test]
    fn a_sharp_corner_gets_its_own_words() {
        let mut s = Session::default();
        run(&mut s, "model.units", json!({"system": "mm-t-s-N-MPa"}));
        for (x, z, l, h, d) in [(0, 0, 20, 80, [4, 2, 16]), (0, 80, 20, 20, [4, 2, 4]), (20, 80, 60, 20, [12, 2, 4])] {
            let c = |x: i32, y: i32, z: i32| [x, y, z];
            let corners =
                [c(x, 0, z), c(x + l, 0, z), c(x + l, 10, z), c(x, 10, z), c(x, 0, z + h), c(x + l, 0, z + h), c(x + l, 10, z + h), c(x, 10, z + h)];
            let faces = if x > 0 {
                json!({"4": "tip"})
            } else if z == 0 {
                json!({"1": "root"})
            } else {
                json!({})
            };
            run(&mut s, "mesh.block", json!({"body": "B", "kind": "hex20", "corners": corners, "divisions": d, "faces": faces}));
        }
        named(&mut s, "all", json!({"body": "B"}));
        named(&mut s, "root", json!({"body": "B", "face": "root"}));
        named(&mut s, "tip", json!({"body": "B", "face": "tip"}));
        run(&mut s, "model.material.create", json!({"name": "M", "elastic": {"type": "isotropic", "young": 200000, "poisson": 0.3}}));
        run(&mut s, "model.section.create", json!({"name": "s", "set": "all", "material": "M", "kind": {"type": "solid"}}));
        run(&mut s, "model.boundary_condition.create", json!({"name": "root", "type": "fixed", "target": {"set": "root"}}));
        step(&mut s, json!({"name": "F", "type": "force", "target": {"set": "tip"}, "vector": [0, 0, -500]}));
        let (found, warning) = solved(&mut s);
        assert!(found["settles"] == json!(false) && warning.contains("sharp inner corner"), "{found} {warning}");
    }
}
