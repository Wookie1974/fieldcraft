//! The yield strength a factor of safety divides by: each element's, from its section's material, at
//! the temperature of the solved step where the material has a table of it
//! ([`fieldcraft_model::TemperatureDependent::yield_strength`]).
//!
//! A node takes the temperature the solver took: the step's own (a coupled step's solution or its
//! temperature loads), or else its initial one, or else the material's stress-free temperature. A
//! step without any temperature keeps the constant beside the table, and says so.

use std::collections::{BTreeMap, BTreeSet};

use fieldcraft_model::{Material, Model, TableRange, TemperatureDependent, TemperatureTable};

use crate::results::Kind;
use crate::{EngineError, Result, StepResult};

/// The yield strength over one element: the least of its sections'.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ElementYield<'a> {
    /// The least constant one; infinite when every section's material has a table.
    constant: f64,
    /// Each table with the temperatures at the element's nodes.
    tables: Vec<(&'a TemperatureTable, Vec<f64>)>,
}

impl ElementYield<'_> {
    /// One strength all over the element.
    #[cfg(test)]
    pub(crate) fn constant(strength: f64) -> Self {
        ElementYield { constant: strength, tables: Vec::new() }
    }

    /// The strength where `interpolate` takes nodal values to a point; `None` where it has none.
    pub(crate) fn at(&self, interpolate: impl Fn(&[f64]) -> Option<f64>) -> Option<f64> {
        self.tables.iter().try_fold(self.constant, |least, (table, nodal)| Some(least.min(table.value(interpolate(nodal)?))))
    }

    /// The strength at the element's node `i`.
    pub(crate) fn at_node(&self, i: usize) -> Option<f64> {
        self.at(|nodal| nodal.get(i).copied())
    }
}

/// The temperatures of a solved step by node: its field and its initial ones.
pub(crate) struct Temperatures {
    field: BTreeMap<u32, f64>,
    initial: BTreeMap<u32, f64>,
}

impl Temperatures {
    /// Those of the result's step; `None` when it has none.
    fn of(model: &Model, r: &StepResult) -> Result<Option<Temperatures>> {
        let Kind::Static(result) = r.kind() else { return Ok(None) };
        if result.nonlinear.is_some() {
            return Err(EngineError::Params(format!(
                "step `{}` is nonlinear, where a yield strength that follows the temperature is not supported yet",
                r.step()
            )));
        }
        let step = model.step(r.step()).ok_or_else(|| EngineError::Params(format!("step `{}` does not exist", r.step())))?;
        let field = match &result.temperature {
            Some(t) => result.nodes.iter().copied().zip(t.iter().copied()).collect(),
            None => {
                let resolved = model.resolve_sector()?;
                fieldcraft_model::step_temperatures(model, &resolved, step, |label| model.node(label).map(|n| n.xyz))?.unwrap_or_default()
            }
        };
        let initial = if fieldcraft_model::initial::left_out(model, step).is_some() { BTreeMap::new() } else { model.initial_state()?.0 };
        Ok((!field.is_empty() || !initial.is_empty()).then_some(Temperatures { field, initial }))
    }

    /// The temperatures at `nodes`, which a material named `name` reads its table at.
    fn nodal(&self, nodes: &[u32], name: &str, material: &Material) -> Result<Vec<f64>> {
        let reference = material.thermal.map(|t| t.reference_temperature);
        nodes
            .iter()
            .map(|n| {
                self.field.get(n).or_else(|| self.initial.get(n)).copied().or(reference).ok_or_else(|| {
                    EngineError::Params(format!(
                        "the yield strength of material `{name}` follows the temperature, but the step gives node {n} none; extend the temperature load, or give the material a stress-free temperature (`thermal`)"
                    ))
                })
            })
            .collect()
    }
}

fn table(material: &Material) -> Option<&TemperatureTable> {
    material.temperature_dependent.as_ref().and_then(|d| d.yield_strength.as_ref())
}

/// The temperatures of the result's step, when a material in use has a yield strength table to read
/// at them.
fn temperatures(model: &Model, r: &StepResult) -> Result<Option<Temperatures>> {
    let tabled = model.sections().values().any(|s| model.material(&s.material).is_some_and(|m| table(m).is_some()));
    if tabled { Temperatures::of(model, r) } else { Ok(None) }
}

/// Each element's yield strength by its sections. Refuses a material without one on an element with
/// a result node.
pub(crate) fn element_yields<'a>(model: &'a Model, r: &StepResult) -> Result<BTreeMap<u32, ElementYield<'a>>> {
    with_temperatures(model, r.nodes(), temperatures(model, r)?.as_ref())
}

pub(crate) fn with_temperatures<'a>(model: &'a Model, nodes: &[u32], temperatures: Option<&Temperatures>) -> Result<BTreeMap<u32, ElementYield<'a>>> {
    let mut yields = BTreeMap::new();
    let mut missing = BTreeSet::new();
    for section in model.sections().values() {
        let set = model.resolve_set(&section.set)?;
        let material = model.material(&section.material);
        for label in set.elements {
            let Some(element) = model.element(label) else { continue };
            let in_result = element.nodes.iter().any(|n| nodes.binary_search(n).is_ok());
            let Some((material, strength)) = material.and_then(|m| Some((m, m.strength?))) else {
                if in_result {
                    missing.insert(section.material.as_str());
                }
                continue;
            };
            let least = yields.entry(label).or_insert(ElementYield { constant: f64::INFINITY, tables: Vec::new() });
            match (table(material), temperatures) {
                (Some(table), Some(t)) if in_result => least.tables.push((table, t.nodal(&element.nodes, &section.material, material)?)),
                _ => least.constant = least.constant.min(strength.yield_strength),
            }
        }
    }
    if !missing.is_empty() {
        return Err(EngineError::Params(format!(
            "factor of safety requires yield strength for materials: {}",
            missing.into_iter().collect::<Vec<_>>().join(", ")
        )));
    }
    Ok(yields)
}

/// The least yield strength of the elements at each node; NaN at a node of no section.
pub(crate) fn node_yields(model: &Model, nodes: &[u32], yields: &BTreeMap<u32, ElementYield>) -> Vec<f64> {
    let mut out = vec![f64::NAN; nodes.len()];
    for (label, strength) in yields {
        for (i, node) in model.element(*label).into_iter().flat_map(|e| &e.nodes).enumerate() {
            if let (Some(least), Some(at)) = (nodes.binary_search(node).ok().and_then(|k| out.get_mut(k)), strength.at_node(i)) {
                *least = least.min(at);
            }
        }
    }
    out
}

/// What the reader of a factor of safety should know of the tables it read: a step without
/// temperatures, and temperatures outside a table (worded by `show`, from kelvin).
pub(crate) fn notes(model: &Model, r: &StepResult, show: impl Fn(f64) -> String) -> Result<Vec<String>> {
    let temperatures = temperatures(model, r)?;
    let mut spans: BTreeMap<&str, [f64; 2]> = BTreeMap::new();
    let mut out = BTreeSet::new();
    for section in model.sections().values() {
        let Some((material, table)) = model.material(&section.material).and_then(|m| Some((m, table(m)?))) else { continue };
        let Some(t) = &temperatures else {
            out.insert(format!(
                "the step has no temperatures, so material `{}` keeps the yield strength given beside its temperature table",
                section.material
            ));
            continue;
        };
        for label in model.resolve_set(&section.set)?.elements {
            let Some(element) = model.element(label).filter(|e| e.nodes.iter().any(|n| r.nodes().binary_search(n).is_ok())) else { continue };
            for kelvin in t.nodal(&element.nodes, &section.material, material)? {
                let [low, high] = spans.entry(&section.material).or_insert([f64::INFINITY, f64::NEG_INFINITY]);
                (*low, *high) = (low.min(kelvin), high.max(kelvin));
            }
        }
        if let Some([low, high]) = spans.get(section.material.as_str()) {
            let one = TemperatureDependent { yield_strength: Some(table.clone()), ..TemperatureDependent::default() };
            let range: Option<TableRange> = one.range(&section.material, *low, *high);
            out.extend(range.map(|range| range.message(&show)));
        }
    }
    Ok(out.into_iter().collect())
}
