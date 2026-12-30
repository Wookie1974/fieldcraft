//! What a solve strained past the hardening curve its material gives.
//!
//! A tabulated curve is constant after its last point ([`Plastic::Table`]), so a result past it
//! follows behaviour nobody gave: real metal goes on hardening, or necks and breaks. The solve says
//! where that happened, as it does for temperature tables read beyond their ranges.
//!
//! And a stress above what the material carries: the material law holds the stress to the hardening
//! curve at the integration points only. The nodal stress a result shows is extrapolated from them,
//! and past yield it can lie well above the curve. The solve says so where it reads its largest stress.

use std::collections::BTreeMap;

use crate::units::format_number;
use crate::{Model, Plastic, Resolved};

/// Relative round-off of a plastic strain at the end of its curve.
const ROUND_OFF: f64 = 1e-9; // unit-factors: relative

/// The last plastic strain of a hardening curve that ends while it still changes. A
/// curve of one point, or one whose last two stresses are equal, is flat by choice.
fn end(plastic: &Plastic) -> Option<f64> {
    let Plastic::Table { points } = plastic else { return None };
    let [.., before, last] = points.as_slice() else { return None };
    (before.stress != last.stress).then_some(last.strain)
}

/// One warning per material whose curve ended before the plastic strain it reached: `strains` are
/// (element label, equivalent plastic strain) pairs, one element's together.
pub fn past_curves(model: &Model, resolved: &Resolved, strains: impl Iterator<Item = (u32, f64)>) -> Vec<String> {
    let ends: BTreeMap<&str, f64> = model.materials().iter().filter_map(|(name, m)| Some((name.as_str(), end(m.plastic.as_ref()?)?))).collect();
    let Some(least) = ends.values().copied().min_by(f64::total_cmp) else { return Vec::new() };
    let beyond = |strain: f64, end: f64| strain > end * (1.0 + ROUND_OFF);
    // The largest strain of each element past the shortest curve.
    let mut reached: BTreeMap<u32, f64> = BTreeMap::new();
    for (element, strain) in strains.filter(|(_, strain)| beyond(*strain, least)) {
        let most = reached.entry(element).or_insert(strain);
        *most = most.max(strain);
    }
    if reached.is_empty() {
        return Vec::new();
    }
    // Per material, the elements past its curve and the worst of them.
    let mut past: BTreeMap<&str, (usize, u32, f64)> = BTreeMap::new();
    for section in model.sections().values() {
        let Some((name, end)) = ends.get_key_value(section.material.as_str()) else { continue };
        for &element in resolved.sets.get(&section.set).map(|s| s.elements.as_slice()).unwrap_or_default() {
            let Some(&strain) = reached.get(&element).filter(|strain| beyond(**strain, *end)) else { continue };
            let (count, worst, most) = past.entry(name).or_insert((0, element, strain));
            *count += 1;
            if strain > *most {
                (*worst, *most) = (element, strain);
            }
        }
    }
    past.into_iter()
        .filter_map(|(material, (count, element, most))| {
            let end = ends.get(material)?;
            let elements = if count == 1 { "1 element".to_string() } else { format!("{count} elements") };
            Some(format!(
                "material `{material}`: the plastic strain passes the last point of its hardening curve ({}) in {elements}, most in element {element} ({}). Past it the yield stress stays at the curve's last value, which the curve does not say: extend the curve with test data, or do not use the result there",
                format_number(*end),
                format_number(most)
            ))
        })
        .collect()
}

/// How far above the hardening curve a nodal stress may lie before it is worth a word: 5 %, the
/// accuracy O. C. Zienkiewicz and J. Z. Zhu call sufficient in engineering (*Int. J. Numer. Methods
/// Eng.* 24 (1987) 337–357).
const NOTABLE: f64 = 0.05;

/// The yield stress at an equivalent plastic strain, at the reference rate and room temperature (the
/// most a static Johnson–Cook material carries: heat only softens it). For
/// kinematic hardening it is the most a stress path of that plastic strain can reach.
fn yield_stress(plastic: &Plastic, strain: f64) -> f64 {
    match plastic {
        Plastic::Bilinear { yield_stress, hardening_modulus, .. } => yield_stress + hardening_modulus * strain,
        Plastic::Table { points } => {
            let after = points.partition_point(|p| p.strain <= strain);
            match (after.checked_sub(1).and_then(|i| points.get(i)), points.get(after)) {
                (Some(a), Some(b)) => a.stress + (b.stress - a.stress) * (strain - a.strain) / (b.strain - a.strain),
                (Some(a), None) | (None, Some(a)) => a.stress,
                (None, None) => 0.0,
            }
        }
        Plastic::JohnsonCook { a, b, n, .. } => a + b * libm::pow(strain.max(0.0), *n),
    }
}

/// A warning when the largest nodal von Mises stress (`largest`: the node and its stress) is above what
/// the elements around the node can carry at the plastic strain they reached (`strains`, as for
/// [`past_curves`]). `None` where one of them is elastic, or yielded nowhere.
pub fn above_curve(model: &Model, resolved: &Resolved, largest: (u32, f64), strains: impl Iterator<Item = (u32, f64)>) -> Option<String> {
    let (node, stress) = largest;
    let mut around: BTreeMap<u32, Vec<f64>> =
        model.elements().iter().filter(|(_, e)| e.nodes.contains(&node)).map(|(label, _)| (*label, Vec::new())).collect();
    for (element, strain) in strains {
        if let Some(points) = around.get_mut(&element) {
            points.push(strain);
        }
    }
    if around.values().flatten().all(|strain| *strain == 0.0) {
        return None;
    }
    let mut most: Option<(&str, f64)> = None;
    for section in model.sections().values() {
        let elements = resolved.sets.get(&section.set).map(|s| s.elements.as_slice()).unwrap_or_default();
        for points in elements.iter().filter_map(|e| around.remove(e)) {
            let plastic = model.material(&section.material)?.plastic.as_ref()?;
            // Point by point: a curve may fall, and then the least strained point carries the most.
            let carries = points.iter().map(|strain| yield_stress(plastic, *strain)).max_by(f64::total_cmp)?;
            if most.is_none_or(|(_, before)| carries > before) {
                most = Some((&section.material, carries));
            }
        }
    }
    let (material, carries) = most?;
    let over = stress / carries - 1.0;
    (over > NOTABLE && over.is_finite()).then(|| {
        format!(
            "the largest von Mises stress, at node {node}, is {:.0} % above what material `{material}` can carry there: nodal stresses are extrapolated from inside the elements, where the material does stay on its hardening curve. Do not read it as a real stress; judge yielding by the plastic strain, or use a finer mesh there",
            100.0 * over
        )
    })
}
