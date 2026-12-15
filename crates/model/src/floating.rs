//! Parts of the mesh that nothing holds: a body meshed on its own that shares no nodes, tie,
//! coupling, contact or spring with anything a boundary condition holds. In a static or buckling
//! step such a part can move as a rigid body, so its stiffness is singular and the solve stops
//! at one of its nodes; the check names the part before that.
//!
//! The parts are the connected components of a graph over the nodes (union–find with path
//! halving and union by size: R. E. Tarjan, "Efficiency of a good but not linear set union
//! algorithm", J. ACM 22(2):215–225, 1975). An element joins its nodes; a tie, a contact pair
//! and a coupling join every node of the sets (and reference point) they name; a spring joins
//! its two ends (a dashpot carries no static force). That is generous: a tie may in the end
//! connect only some of its secondary nodes, and a contact transmits force only where it
//! closes. So a part reported here is certainly free, and a part not reported may still be a
//! mechanism (held in too few directions): the solver names those at their node.

use std::collections::{BTreeMap, BTreeSet};

use crate::check::Resolved;
use crate::contact::ContactSurfaces;
use crate::discrete::ResolvedSpring;
use crate::{Model, Step};

/// A part nothing holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FloatingPart {
    /// The bodies its elements fill (sorted); empty for a mesh without geometry tags.
    pub bodies: Vec<String>,
    /// Its elements, in label order.
    pub elements: Vec<u32>,
}

/// Union–find over dense indices.
struct Components {
    parent: Vec<u32>,
    size: Vec<u32>,
}

impl Components {
    fn new(n: usize) -> Self {
        Components { parent: (0..n).map(|i| u32::try_from(i).unwrap_or(u32::MAX)).collect(), size: vec![1; n] }
    }

    fn find(&mut self, mut i: u32) -> u32 {
        // Path halving; an index out of range is its own root.
        loop {
            let Some(&p) = self.parent.get(i as usize) else { return i };
            if p == i {
                return i;
            }
            let gp = self.parent.get(p as usize).copied().unwrap_or(p);
            if let Some(slot) = self.parent.get_mut(i as usize) {
                *slot = gp;
            }
            i = gp;
        }
    }

    fn union(&mut self, a: u32, b: u32) {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra == rb {
            return;
        }
        let (sa, sb) = (self.size.get(ra as usize).copied().unwrap_or(1), self.size.get(rb as usize).copied().unwrap_or(1));
        let (big, small) = if sa >= sb { (ra, rb) } else { (rb, ra) };
        if let Some(slot) = self.parent.get_mut(small as usize) {
            *slot = big;
        }
        if let Some(slot) = self.size.get_mut(big as usize) {
            *slot = sa.saturating_add(sb);
        }
    }
}

/// The model's nodes (mesh nodes and reference points) joined into parts; built once and asked
/// per step.
pub(crate) struct Parts {
    index: BTreeMap<u32, u32>,
    components: Components,
    /// Every connection is a general contact over all exterior faces: anything may touch
    /// anything, so no part is certainly free.
    everything_touches: bool,
}

impl Parts {
    pub(crate) fn new(model: &Model, resolved: &Resolved, springs: &[ResolvedSpring]) -> Parts {
        let mut labels: BTreeSet<u32> = model.elements().values().flat_map(|e| e.nodes.iter().copied()).collect();
        labels.extend(resolved.reference_point_nodes.values().copied());
        let index: BTreeMap<u32, u32> = labels.iter().enumerate().map(|(i, &l)| (l, u32::try_from(i).unwrap_or(u32::MAX))).collect();
        let mut parts = Parts { components: Components::new(index.len()), index, everything_touches: false };
        let set_nodes = |name: &str| resolved.sets.get(name).map(|s| s.nodes.as_slice()).unwrap_or_default();
        for e in model.elements().values() {
            parts.join(&e.nodes);
        }
        for t in model.ties().values() {
            parts.join_all(&[set_nodes(&t.main), set_nodes(&t.secondary)]);
        }
        for c in model.contacts().values() {
            match &c.surfaces {
                ContactSurfaces::Pair { main, secondary } => parts.join_all(&[set_nodes(main), set_nodes(secondary)]),
                ContactSurfaces::General { surface: Some(s) } => parts.join(set_nodes(s)),
                ContactSurfaces::General { surface: None } => parts.everything_touches = true,
            }
        }
        for c in model.couplings().values() {
            let rp = resolved.reference_point_nodes.get(&c.reference_point).copied();
            parts.join_all(&[rp.as_slice(), set_nodes(&c.set)]);
        }
        // A dashpot carries no static force.
        for s in springs.iter().filter(|s| !s.dashpot) {
            if let Some(second) = s.second {
                parts.join(&[s.first, second]);
            }
        }
        parts
    }

    fn join(&mut self, labels: &[u32]) {
        self.join_all(&[labels]);
    }

    fn join_all(&mut self, groups: &[&[u32]]) {
        let mut first = None;
        for &l in groups.iter().flat_map(|g| g.iter()) {
            let Some(&i) = self.index.get(&l) else { continue };
            match first {
                None => first = Some(i),
                Some(f) => self.components.union(f, i),
            }
        }
    }

    /// The parts with elements that nothing active in `step` holds: no structural boundary
    /// condition and no grounded spring on any of their nodes. Largest first.
    pub(crate) fn floating(&mut self, model: &Model, resolved: &Resolved, springs: &[ResolvedSpring], step: &Step) -> Vec<FloatingPart> {
        if self.everything_touches {
            return Vec::new();
        }
        let mut held = BTreeSet::new();
        let bcs = step.boundary_conditions.iter().filter_map(|b| model.boundary_conditions().get(b)).filter(|b| !b.dofs().is_empty());
        for bc in bcs {
            for &n in resolved.target_nodes(bc.target()) {
                if let Some(&i) = self.index.get(&n) {
                    held.insert(self.components.find(i));
                }
            }
        }
        for s in springs.iter().filter(|s| s.second.is_none() && !s.dashpot) {
            if let Some(&i) = self.index.get(&s.first) {
                held.insert(self.components.find(i));
            }
        }
        let mut free: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        for (&label, e) in model.elements() {
            let Some(&i) = e.nodes.first().and_then(|n| self.index.get(n)) else { continue };
            let root = self.components.find(i);
            if !held.contains(&root) {
                free.entry(root).or_default().push(label);
            }
        }
        let classification = model.classification();
        let mut parts: Vec<FloatingPart> = free
            .into_values()
            .map(|elements| {
                let bodies: BTreeSet<String> = elements
                    .iter()
                    .filter_map(|e| classification.elements().get(e)?.region)
                    .filter_map(|r| classification.entity(r))
                    .map(|g| g.body.clone())
                    .collect();
                FloatingPart { bodies: bodies.into_iter().collect(), elements }
            })
            .collect();
        parts.sort_by(|a, b| b.elements.len().cmp(&a.elements.len()).then_with(|| a.elements.cmp(&b.elements)));
        parts
    }
}

/// The check's warning for a part nothing holds: what it is and what to do.
pub(crate) fn message(part: &FloatingPart) -> String {
    let n = part.elements.len();
    let elements = if n == 1 { "1 element".to_string() } else { format!("{n} elements") };
    let what = match part.bodies.as_slice() {
        [] => format!("elements {} ({elements})", crate::check::first_labels(&part.elements)),
        [one] => format!("body `{one}` ({elements})"),
        many => {
            let shown: Vec<String> = many.iter().take(3).map(|b| format!("`{b}`")).collect();
            let more = many.len().saturating_sub(3);
            let tail = if more > 0 { format!(" and {more} more") } else { String::new() };
            format!("bodies {}{tail} ({elements})", shown.join(", "))
        }
    };
    format!(
        "{what} is not connected to anything held: no shared node, tie, coupling, contact or spring links it to a boundary condition, so it can move as a rigid body and the stiffness is singular; tie it to its neighbour (Find Contacts, Tie), merge coincident nodes, or hold it"
    )
}
