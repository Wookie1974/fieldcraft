//! Stress-life fatigue of a solved linear static step: its fatigue assessment
//! ([`fieldcraft_model::FatigueAssessment`], `model.fatigue.set`) read at every node with the
//! fatigue data (`model.material.fatigue`) and the strengths (`model.material.strength`) of the
//! materials around it (`fieldcraft_fem::fatigue` holds the method and its sources).
//!
//! Nothing is saved: the fields are computed from the step's saved result and the saved
//! definitions when they are asked for (contours, probes, path plots, `results.fatigue`), so
//! they survive save and open with no change to the results encoding, and follow an edit of the
//! assessment or the materials' fatigue data at once, without solving again. The session keeps the
//! fields it evaluated last, until the model changes ([`Session::field_values`]).
//!
//! At each node the reference stress is the step's nodal stress (averaged over the elements
//! around the node, as the step stores it). A node on the boundary of two materials with fatigue
//! data takes the worse of the two (larger damage, smaller safety factor, which a static failure
//! in either bounds by its strength factor); a node of no element
//! whose material has fatigue data has no value.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, PoisonError, Weak};

use fieldcraft_fem::fatigue::{self as method, Cycle, Properties};
use fieldcraft_model::fatigue::Counting;
use fieldcraft_model::{Fatigue, FatigueAssessment, Loading, Model, SectionKind, Strength};
use fieldcraft_solver::StaticResult;

use crate::results::{Field, Kind, Pick};
use crate::{EngineError, Result, Session, StepResult};

/// The most node-cycle evaluations one assessment makes (nodes times materials times distinct cycles): a cap on
/// the work a hostile history can ask for.
pub const MAX_WORK: usize = 500_000_000;

/// How many node-cycle evaluations pass between two checks for a cancel.
pub(crate) const CHECK_EVERY: usize = 2048;

/// The fatigue at one node.
#[derive(Debug, Clone, PartialEq)]
pub struct NodeFatigue {
    /// The worst of the node's materials and, at shells, of their two surfaces.
    pub point: method::Point,
    /// The material that point is of.
    pub material: String,
    /// The surface of the shells that point is on (`top` or `bottom`, of the first shell of its
    /// sheet at the node); `None` without shells, and where the average with a solid at the node
    /// governs. The safety factor is the least of all, whichever surface it is of.
    pub surface: Option<&'static str>,
    /// The shell `surface` is of: the first (by label) of its sheet at the node.
    pub shell: Option<u32>,
    /// The reference stress measure (the step's stress, before the load factors).
    pub reference: f64,
    /// The step's von Mises stress times the largest load factor exceeds the yield strength:
    /// the stress is not elastic there, and the stress-life method does not apply.
    pub above_yield: bool,
}

/// A fatigue assessment evaluated over a result.
#[derive(Debug, Clone)]
pub struct Evaluation {
    /// The step's result nodes ([`StepResult::nodes`] order), each with its fatigue or `None`.
    pub nodes: Vec<(u32, Option<NodeFatigue>)>,
    /// The load factor cycles counted, combined (range and mean in load factors).
    pub cycles: Vec<Cycle>,
    /// Whether the loading is one constant amplitude cycle (life in cycles, else in blocks).
    pub constant: bool,
    /// Whether some material in use has an endurance limit (the safety factor is defined).
    pub endurance: bool,
    /// The history is counted once: its damage is of one pass, and there is no life (a block
    /// that repeats is what a life counts).
    pub once: bool,
    /// Every material in use has an ultimate strength, so the peak stress was checked against it
    /// everywhere; otherwise (some or none) the warnings say where no static check was made.
    pub static_check: bool,
    /// What the user should know about where the method may not apply.
    pub warnings: Vec<String>,
}

/// The assessment of `step` in `model`, or why there is none.
pub fn assessment<'a>(model: &'a Model, step: &str) -> Result<&'a FatigueAssessment> {
    model.fatigue(step).ok_or_else(|| EngineError::Params(format!("step `{step}` has no fatigue assessment: define one with model.fatigue.set")))
}

/// The linear static result of `r`, or why fatigue cannot read it.
pub fn linear_static(r: &StepResult) -> Result<&StaticResult> {
    match r.kind() {
        Kind::Static(s) if s.nonlinear.is_none() => Ok(s),
        Kind::Static(s) => Err(EngineError::Params(format!(
            "step `{}` is nonlinear: its stress is not proportional to its load, so its cycles cannot be scaled from it",
            s.step
        ))),
        _ => Err(EngineError::Params(format!("step `{}` is not a linear static step: fatigue reads a linear static stress field", r.step()))),
    }
}

// How many times `inputs` ran on this thread (the tests count the serialisations).
#[cfg(test)]
thread_local!(pub(crate) static INPUTS_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });

/// What the fatigue fields of `step` read besides its result, as text to compare: its assessment
/// and the materials' fatigue data and strengths. The first two are no step input (an edit keeps
/// the result current), so a plot of a fatigue field keeps this to tell when it no longer shows
/// them ([`crate::path::Plot::current`]).
pub fn inputs(model: &Model, step: &str) -> String {
    #[cfg(test)]
    INPUTS_CALLS.with(|c| c.set(c.get() + 1));
    let materials: BTreeMap<&str, (Option<&Fatigue>, Option<&Strength>)> =
        model.materials().iter().map(|(name, m)| (name.as_str(), (m.fatigue.as_ref(), m.strength.as_ref()))).collect();
    serde_json::json!({"assessment": model.fatigue(step), "materials": materials}).to_string()
}

/// The load factor cycles of `loading`, combined.
pub fn cycles(loading: &Loading) -> Vec<Cycle> {
    match loading {
        Loading::History { factors, counting: Counting::Repeated } => method::rainflow_repeated(factors),
        Loading::History { factors, counting: Counting::Once } => method::rainflow(factors),
        _ => {
            let (max, min) = loading.constant().unwrap_or((0.0, 0.0));
            method::combine(vec![Cycle { range: max - min, mean: 0.5 * (max + min), count: 1.0 }])
        }
    }
}

// How many times `node_materials` walked the elements on this thread (the tests count the walks).
#[cfg(test)]
thread_local!(pub(crate) static ELEMENT_WALKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });

// A test's hook at each cancellation check of `evaluate_within`, with the work done so far.
#[cfg(test)]
thread_local!(pub(crate) static ON_CHECK: std::cell::RefCell<Option<Box<dyn Fn(usize)>>> = const { std::cell::RefCell::new(None) });

/// The materials with fatigue data around each node of `model`'s mesh, by node label (each list
/// sorted and without repeats), and the warnings about the sections they come from.
fn node_materials(model: &Model) -> Result<(BTreeMap<u32, Vec<&str>>, Vec<String>)> {
    #[cfg(test)]
    ELEMENT_WALKS.with(|c| c.set(c.get() + 1));
    let mut out: BTreeMap<u32, BTreeSet<&str>> = BTreeMap::new();
    let mut warnings = Vec::new();
    for (name, section) in model.sections() {
        let Some(material) = model.material(&section.material) else { continue };
        if material.fatigue.is_none() {
            continue;
        }
        match section.kind {
            SectionKind::Beam { .. } | SectionKind::Rod { .. } => {
                warnings.push(format!("section `{name}` is a beam or truss: its nodes carry no stress tensor, and are not assessed"));
                continue;
            }
            _ => {}
        }
        let set = model.resolve_set(&section.set)?;
        for e in set.elements {
            for n in model.element(e).map(|e| e.nodes.as_slice()).unwrap_or_default() {
                out.entry(*n).or_default().insert(section.material.as_str());
            }
        }
    }
    Ok((out.into_iter().map(|(n, m)| (n, m.into_iter().collect())).collect(), warnings))
}

/// Whether `a` is worse than `b`: a static failure is worse than any fatigue life, whatever the
/// damage summed over the cycles; between two alike, the larger damage.
pub(crate) fn worse(a: &method::Point, b: &method::Point) -> bool {
    (a.static_failure && !b.static_failure) || (a.static_failure == b.static_failure && a.damage > b.damage)
}

/// The one of two assessments at a node that governs, with the least safety factor of both.
fn governing(a: NodeFatigue, b: NodeFatigue) -> NodeFatigue {
    let least = |a: Option<f64>, b: Option<f64>| match (a, b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    };
    let factor = least(a.point.safety_factor, b.point.safety_factor);
    let strength = least(a.point.strength_factor, b.point.strength_factor);
    let above_yield = a.above_yield || b.above_yield;
    let mut keep = if worse(&b.point, &a.point) { b } else { a };
    // A static failure in either bounds the node's safety factor, as it does a single material's
    // ([`method::Point::safety_factor`]).
    keep.point.safety_factor = factor.map(|f| strength.map_or(f, |n| f.min(n)));
    keep.point.strength_factor = strength;
    keep.above_yield = above_yield;
    keep
}

/// The nodes of the shells (`surfaces`) that a solid or 2D continuum shares: their nodal stress is an
/// average of both.
fn continuum_nodes(model: &Model, r: &StaticResult, surfaces: &BTreeMap<u32, Vec<(u32, crate::results::Surfaces)>>) -> BTreeSet<u32> {
    if surfaces.is_empty() {
        return BTreeSet::new();
    }
    let shells: BTreeSet<u32> = r.shells.iter().map(|s| s.label).collect();
    let others = model.elements().iter().filter(|(label, e)| e.kind.dimension() >= 2 && !shells.contains(label));
    others.flat_map(|(_, e)| &e.nodes).copied().filter(|n| surfaces.contains_key(n)).collect()
}

/// The fatigue assessment of `r`'s step evaluated at its nodes (all of them, or those at the
/// indices `only` into [`StepResult::nodes`]; the others get `None`).
pub fn evaluate(model: &Model, r: &StepResult, only: Option<&[usize]>) -> Result<Evaluation> {
    evaluate_within(model, r, only, MAX_WORK)
}

/// What decides which fatigue fields a result offers ([`availability`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Availability {
    /// The history is counted once: there is no life field.
    pub once: bool,
    /// Some material in use has an endurance limit: there is a safety factor field.
    pub endurance: bool,
}

/// The materials with fatigue data in the sections that carry stress, read from the sections
/// alone (no element is visited, so the cost does not grow with the mesh); refused as
/// [`evaluate`] refuses a section whose set is not on the model.
fn section_materials(model: &Model) -> Result<BTreeSet<&str>> {
    let mut used = BTreeSet::new();
    for section in model.sections().values() {
        if model.material(&section.material).is_none_or(|m| m.fatigue.is_none())
            || matches!(section.kind, SectionKind::Beam { .. } | SectionKind::Rod { .. })
        {
            continue;
        }
        if !model.sets().contains_key(&section.set) {
            return Err(fieldcraft_model::Error::NotFound(format!("set `{}`", section.set)).into());
        }
        used.insert(section.material.as_str());
    }
    Ok(used)
}

/// Each material in `used` with its S-N data and strengths, refused where `mean_stress` needs a
/// strength it lacks.
fn material_data<'a>(model: &'a Model, used: &BTreeSet<&'a str>, mean_stress: fieldcraft_model::MeanStress) -> Result<BTreeMap<&'a str, Properties>> {
    let data: BTreeMap<&str, Properties> = used
        .iter()
        .filter_map(|name| {
            let m = model.material(name)?;
            Some((*name, Properties { fatigue: m.fatigue.clone()?, strength: m.strength }))
        })
        .collect();
    for (name, f) in &data {
        method::check(f, mean_stress).map_err(|e| EngineError::Params(format!("material `{name}`: {e}: give it with model.material.strength")))?;
    }
    Ok(data)
}

/// Which fatigue fields `r` offers, and the reason there are none: what [`evaluate`] decides before
/// it reads a node, from the assessment, the sections' materials and the result's kind, without
/// visiting an element or a node (a path editor asks on every redraw).
pub fn availability(model: &Model, r: &StepResult) -> Result<Availability> {
    let a = assessment(model, r.step())?;
    let s = linear_static(r)?;
    if s.stress.len() != s.nodes.len() {
        return Err(EngineError::Params(format!("step `{}` kept no nodal stresses to assess", s.step)));
    }
    let used = section_materials(model)?;
    if used.is_empty() {
        return Err(EngineError::Params(NO_DATA.into()));
    }
    let data = material_data(model, &used, a.mean_stress)?;
    let endurance = data.values().any(|f| f.fatigue.endurance_limit.is_some());
    Ok(Availability { once: matches!(a.loading, Loading::History { counting: Counting::Once, .. }), endurance })
}

const NO_DATA: &str = "no section's material has fatigue data: give the material an S-N curve with model.material.fatigue";

/// [`evaluate`] with its work limit given (the tests lower it).
pub(crate) fn evaluate_within(model: &Model, r: &StepResult, only: Option<&[usize]>, limit: usize) -> Result<Evaluation> {
    let a = assessment(model, r.step())?;
    let s = linear_static(r)?;
    if s.stress.len() != s.nodes.len() {
        return Err(EngineError::Params(format!("step `{}` kept no nodal stresses to assess", s.step)));
    }
    let (around, mut warnings) = node_materials(model)?;
    let used: BTreeSet<&str> = around.values().flatten().copied().collect();
    if used.is_empty() {
        return Err(EngineError::Params(NO_DATA.into()));
    }
    // Each material's S-N data with its own strengths (`strength`).
    let data = material_data(model, &used, a.mean_stress)?;
    for (name, f) in &data {
        if f.ultimate().is_none() {
            warnings.push(format!(
                "material `{name}` has no ultimate strength (model.material.strength): no static check of the peak stress was made for it"
            ));
        }
    }
    let static_check = data.values().all(|f| f.ultimate().is_some());
    let cycles = cycles(&a.loading);
    let wanted: Vec<usize> = match only {
        Some(k) => k.to_vec(),
        None => (0..s.nodes.len()).collect(),
    };
    // The stress read at a node: of shells both surfaces, the damage of one says nothing of the
    // other's; where they meet solids, the average the step stores too.
    let surfaces = crate::results::shell_surfaces(model, s);
    let shared = continuum_nodes(model, s, &surfaces);
    let stresses = |label: u32, nodal: &[f64; 6]| -> Vec<(Option<(&'static str, u32)>, [f64; 6])> {
        let Some(sheets) = surfaces.get(&label) else { return vec![(None, *nodal)] };
        let mut out: Vec<(Option<(&'static str, u32)>, [f64; 6])> =
            sheets.iter().flat_map(|(shell, [top, bottom])| [(Some(("top", *shell)), *top), (Some(("bottom", *shell)), *bottom)]).collect();
        if shared.contains(&label) {
            out.push((None, *nodal));
        }
        out
    };
    // The work dispatched: every cycle once for each material with data and each stress read at
    // each node assessed.
    let per_node = |i: usize| -> usize {
        let Some(label) = s.nodes.get(i) else { return 0 };
        let materials = around.get(label).map_or(0, |m| m.iter().filter(|n| data.contains_key(*n)).count());
        let read = surfaces.get(label).map_or(1, |sheets| 2 * sheets.len() + usize::from(shared.contains(label)));
        materials.saturating_mul(read).saturating_mul(cycles.len().max(1))
    };
    let work = wanted.iter().fold(0usize, |w, i| w.saturating_add(per_node(*i)));
    if work > limit {
        return Err(EngineError::Params(format!(
            "{} nodes with {} distinct cycles at each of their materials is {work} evaluations, more than {limit}: shorten the history or assess fewer nodes",
            wanted.len(),
            cycles.len()
        )));
    }
    let peak = a.loading.peak();
    let extent = a.loading.extent();
    let mut nodes: Vec<(u32, Option<NodeFatigue>)> = s.nodes.iter().map(|n| (*n, None)).collect();
    let (mut done, mut since) = (0usize, CHECK_EVERY);
    // Cancellation is asked by the work done, as the limit counts it, not by the nodes visited.
    let mut spend = |work: usize, done: &mut usize| -> Result<()> {
        *done = done.saturating_add(work);
        since = since.saturating_add(work);
        if since >= CHECK_EVERY {
            since = 0;
            #[cfg(test)]
            ON_CHECK.with(|h| h.borrow().as_ref().map(|f| f(*done)));
            fieldcraft_model::progress::check()?;
        }
        Ok(())
    };
    for i in wanted {
        let (Some((label, slot)), Some(t)) = (nodes.get_mut(i).map(|(l, v)| (*l, v)), s.stress.get(i)) else { continue };
        let Some(materials) = around.get(&label) else { continue };
        let mut worst: Option<NodeFatigue> = None;
        for (surface, t) in stresses(label, t) {
            if t.iter().any(|x| !x.is_finite()) {
                continue;
            }
            let (m, tie) = (method::measure(a.measure, &t), method::sign_tie(&t));
            let vm = fieldcraft_fem::von_mises(&t) * peak * a.stress_factor;
            for name in materials {
                let Some(f) = data.get(name) else { continue };
                spend(cycles.len().max(1), &mut done)?;
                let p = method::assess(f, a.mean_stress, a.stress_factor, (m, tie), &cycles, extent)
                    .map_err(|e| EngineError::Params(format!("material `{name}`: {e}")))?;
                let above_yield = f.yield_strength().is_some_and(|y| vm > y);
                let (surface, shell) = surface.unzip();
                let node = NodeFatigue { point: p, material: name.to_string(), surface, shell, reference: m, above_yield };
                worst = Some(match worst {
                    Some(w) => governing(w, node),
                    None => node,
                });
            }
        }
        *slot = worst;
    }
    let endurance = data.values().any(|f| f.fatigue.endurance_limit.is_some());
    let once = matches!(a.loading, Loading::History { counting: Counting::Once, .. });
    Ok(Evaluation { nodes, constant: a.loading.constant().is_some(), cycles, endurance, once, static_check, warnings })
}

/// How far the stress measure in a sharp corner must be above that everywhere else for the corner to
/// decide the life: the 5 % of engineering accuracy (O. C. Zienkiewicz, J. Z. Zhu, *A simple error
/// estimator and adaptive procedure for practical engineering analysis*, Int. J. Numer. Methods Eng.
/// 24:337–357, 1987).
const CORNER_DECIDES: f64 = 1.05;

/// Whether the shortest life, at the node `worst` of `e`, is read in a sharp inner corner
/// ([`fieldcraft_model::corners`]) and only there: some node of its material away from every such
/// corner is assessed, and the stress measure at `worst` is clearly above that at all of those.
pub fn decided_by_a_corner(model: &Model, e: &Evaluation, worst: (u32, &NodeFatigue)) -> bool {
    let corners = model.sharp_corners();
    if !corners.near.contains(&worst.0) {
        return false;
    }
    // The nodes of its material, whichever material governs them.
    let sections = model.sections().values().filter(|section| section.material == worst.1.material);
    let elements = sections.filter_map(|section| model.resolve_set(&section.set).ok()).flat_map(|set| set.elements);
    let alike: BTreeSet<u32> = elements.filter_map(|e| model.element(e)).flat_map(|e| e.nodes.iter().copied()).collect();
    let away = e.nodes.iter().filter(|(label, _)| alike.contains(label) && !corners.near.contains(label));
    let most = away.filter_map(|(_, n)| n.as_ref()).map(|n| n.reference.abs()).reduce(f64::max);
    most.is_some_and(|most| worst.1.reference.abs() > CORNER_DECIDES * most)
}

/// Why a history counted once has no life field.
pub const ONCE_HAS_NO_LIFE: &str = "a history counted once has damage (fatigue_damage) but no life: its ranges left at the end are counted as half cycles, so 1/damage is not a number of repeats of the history; use counting `repeated` for a life in blocks";

/// Which fatigue field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quantity {
    /// log₁₀ of the life (cycles, or blocks of a history); infinite below the endurance limit.
    LogLife,
    /// Palmgren–Miner damage of one cycle or block.
    Damage,
    /// The safety factor against the endurance limit.
    SafetyFactor,
}

/// The fatigue fields of a result at its nodes ([`StepResult::nodes`] order), from one evaluation: not a number where a
/// node has no fatigue data (or, for the safety factor, no endurance limit).
#[derive(Debug)]
pub(crate) struct Fields {
    log_life: Vec<f64>,
    damage: Vec<f64>,
    safety_factor: Vec<f64>,
    once: bool,
    endurance: bool,
}

impl Fields {
    fn of(model: &Model, r: &StepResult) -> Result<Fields> {
        let e = evaluate(model, r, None)?;
        let values = |f: &dyn Fn(&NodeFatigue) -> f64| e.nodes.iter().map(|(_, v)| v.as_ref().map_or(f64::NAN, f)).collect();
        Ok(Fields {
            log_life: values(&|n| n.point.log10_life()),
            damage: values(&|n| n.point.damage),
            safety_factor: values(&|n| n.point.safety_factor.unwrap_or(f64::NAN)),
            once: e.once,
            endurance: e.endurance,
        })
    }

    fn get(&self, quantity: Quantity) -> Result<&Vec<f64>> {
        match quantity {
            Quantity::LogLife if self.once => Err(EngineError::Params(ONCE_HAS_NO_LIFE.into())),
            Quantity::SafetyFactor if !self.endurance => {
                Err(EngineError::Params("the safety factor needs an endurance limit: no material in use gives one (model.material.fatigue)".into()))
            }
            Quantity::LogLife => Ok(&self.log_life),
            Quantity::Damage => Ok(&self.damage),
            Quantity::SafetyFactor => Ok(&self.safety_factor),
        }
    }
}

/// A fatigue field at every node of `r` ([`StepResult::nodes`] order): not a number where a node
/// has no fatigue data (or, for the safety factor, no endurance limit).
pub fn field(model: &Model, r: &StepResult, quantity: Quantity) -> Result<Vec<f64>> {
    Fields::of(model, r)?.get(quantity).cloned()
}

/// The fatigue fields last evaluated, of which result and in which state of the model.
#[derive(Debug)]
pub(crate) struct Kept {
    revision: u64,
    result: Weak<StepResult>,
    fields: Arc<Fields>,
}

/// [`Kept`], shared by a session and its copies: a job on a copy leaves the fields to the session it came from.
pub(crate) type Shared = Arc<Mutex<Option<Kept>>>;

/// A field of more node-cycle evaluations than this is calculated in the background by the desktop app.
const LONG_WORK: usize = 200_000;

impl Session {
    /// The fields of `r` if they are the ones kept.
    fn kept_fatigue(&self, r: &Arc<StepResult>) -> Option<Arc<Fields>> {
        let kept = self.fatigue_fields.lock().unwrap_or_else(PoisonError::into_inner);
        let kept = kept.as_ref().filter(|k| k.revision == self.revision() && k.result.ptr_eq(&Arc::downgrade(r)))?;
        Some(kept.fields.clone())
    }

    /// The colours the contours are drawn in: the chosen scheme, or cool to warm for a
    /// difference of two results, whose zero is then white (fork prototype).
    pub fn drawn_contour_scheme(&self) -> fieldcraft_render::contour::Scheme {
        if self.results_view.as_ref().is_some_and(|v| v.minus.is_some() && v.contour.is_some()) {
            fieldcraft_render::contour::Scheme::CoolWarm
        } else {
            self.contour_scheme
        }
    }

    /// The field a results view draws at every node: [`Session::field_values`], less the same
    /// field of the view's `minus` step where it has one (fork prototype), which must be solved
    /// on the same nodes.
    pub fn view_field_values(&self, r: &Arc<StepResult>, view: &crate::results::ResultsView, field: Field) -> Result<Vec<f64>> {
        let Some(minus) = &view.minus else { return self.field_values(r, field, view.pick()) };
        // Final states only: another frame of one step less the other's final state would be read
        // as the difference of the two (mode shapes are not subtracted at all).
        if view.frame.is_some() {
            return Err(EngineError::Params(format!("a difference is drawn between final states: show step `{}` alone to pick a frame", view.step)));
        }
        let values = self.field_values(r, field, view.pick())?;
        let (other, _) = self.latest_result(minus).ok_or_else(|| EngineError::Params(format!("step `{minus}` has no result; solve it first")))?;
        if other.nodes() != r.nodes() {
            return Err(EngineError::Params(format!("step `{minus}` was solved on other nodes than step `{}`", view.step)));
        }
        let less = self.field_values(other, field, Pick::default())?;
        // The difference is shown through the field's display conversion like a value: the SI
        // value shown as zero is added back, so a temperature difference gains no offset (5 K is
        // shown as 5 °C of difference, not as -268.15 °C).
        let zero = field.stored(r, 0.0, self.units());
        Ok(values.iter().zip(&less).map(|(a, b)| a - b + zero).collect())
    }

    /// A field's value at every node of the result ([`crate::results::field_values`]). The fatigue fields are kept, all
    /// three together, until another result's are evaluated: a redraw does not evaluate them again.
    pub fn field_values(&self, r: &Arc<StepResult>, field: Field, pick: Pick) -> Result<Vec<f64>> {
        let quantity = match field {
            Field::FatigueLogLife => Quantity::LogLife,
            Field::FatigueDamage => Quantity::Damage,
            Field::FatigueSafetyFactor => Quantity::SafetyFactor,
            _ => return crate::results::field_values(&self.model, r, field, pick),
        };
        let fields = match self.kept_fatigue(r) {
            Some(fields) => fields,
            None => {
                let fields = Arc::new(Fields::of(&self.model, r)?);
                let mut kept = self.fatigue_fields.lock().unwrap_or_else(PoisonError::into_inner);
                // Asked with the fields locked: a cancelled job leaves those of the job that replaced it.
                fieldcraft_model::progress::check()?;
                *kept = Some(Kept { revision: self.revision(), result: Arc::downgrade(r), fields: fields.clone() });
                drop(kept);
                fields
            }
        };
        fields.get(quantity).cloned()
    }

    /// Whether the fatigue fields of `step`'s current result are still to be evaluated and take long enough for a
    /// background job. Quick to ask: it bounds the distinct cycles by the history's length, and the stresses read at
    /// a node of a model with shells by three (two surfaces and the average with a solid; few nodes join more sheets).
    pub fn fatigue_takes_long(&self, step: &str) -> bool {
        let Some((r, true)) = self.latest_result(step) else { return false };
        let (Ok(a), Ok(s)) = (assessment(&self.model, step), linear_static(r)) else { return false };
        let points = match &a.loading {
            Loading::History { factors, .. } => factors.len().max(1),
            _ => 1,
        };
        let read = if s.shells.is_empty() { 1 } else { 3 };
        s.nodes.len().saturating_mul(points).saturating_mul(read) > LONG_WORK && self.kept_fatigue(r).is_none()
    }

    /// Whether `results.contour` with `params` would evaluate fatigue fields for long ([`Session::fatigue_takes_long`]).
    pub fn contour_takes_long(&self, params: &serde_json::Value) -> bool {
        params.get("field").and_then(serde_json::Value::as_str).and_then(Field::parse).is_some_and(Field::is_fatigue)
            && crate::cmd::results::step_for(self, params, crate::cmd::results::Want::Any).is_ok_and(|step| self.fatigue_takes_long(&step))
    }

    /// Evaluate the fatigue field the results view shows, if it shows one, so that drawing it does not have to.
    pub fn prepare_contour(&self) -> Result<()> {
        let Some((view, field)) = self.results_view.as_ref().and_then(|v| Some((v, v.contour.filter(|f| f.is_fatigue())?))) else {
            return Ok(());
        };
        match self.latest_result(&view.step) {
            Some((r, true)) => self.field_values(r, field, view.pick()).map(|_| ()),
            _ => Ok(()),
        }
    }
}
