//! `results.weld.root`: the fatigue life of a plate's two fillet welds against cracks from the
//! weld root ([`fieldcraft_fem::weld_root`]), from what the plate carries near the joint and a
//! fatigue class the user gives. Read through the plate with the sampling of `results.linearize`,
//! so the fillets need not be in the model.

use fieldcraft_fem::frame::{cross, dot, norm, sub};
use fieldcraft_fem::rotation::apply;
use fieldcraft_fem::weld_root::{Carried, Throat, throats};
use serde::Deserialize;
use serde_json::{Value, json};

use super::linearize::{Line, sample, solid_static};
use super::{opt, req, xyz};
use crate::linearise::linearise;
use crate::requirement::Requirement;
use crate::{CommandKind, CommandSpec, EngineError, Result, Session};

pub const WELD_ROOT: CommandSpec = CommandSpec {
    id: "results.weld.root",
    label: "Weld Root Fatigue",
    params: r#"{"first": [x, y, z], "second": [x, y, z], "joint": [x, y, z], "run"?: [dx, dy, dz], "stations"?: 11, "throat": 5, "range": {"from"?: "Unloaded", "to": "Loaded"}, "class": {"range_at_2e6": "26.7 MPa", "slope": 3, "source": "project weld specification"}, "cycles"?: 2000000} — the fatigue life of a plate end joined by a fillet weld on each side, without penetration, against cracks that start at the weld root, on solid elements after linear static steps. The line from `first` to `second` goes through the plate, about one thickness from the joint, and `joint` is a point on the face it is welded to; `run` moves the line along the weld to `stations` places. Along the line the stresses are integrated to what the plate carries per length of weld (normal force, shear through the thickness and along the weld, and moment, taken on to the joint), which the two throats share by equilibrium. The nominal stress across a throat is √(σ⊥² + τ⊥²); its range goes from step `from` (none: unloaded) to step `to`, and N = 2e6 (class / range)^slope, without an endurance limit. The class is yours, for a stress in the throat: FieldCraft has no table. Replies each station's forces, the stress range in both welds and the life, and the worst. `use` is the stress range over the class: with slope 3 the damage at 2e6 cycles is its cube. The stress along the weld is reported, not assessed, and a warning says so where it is over a tenth of the stress across; the weld toe is not assessed. The fillets need not be modelled. Keep the run off places where another plate joins this one on one side, such as the strip of a flange over its web. A query: not journalled"#,
    form: Some(super::forms::RESULTS_WELD_ROOT),
    kind: CommandKind::Session,
    requires: &[Requirement::Result, Requirement::LinearStaticResult],
    run: weld_root,
};

/// Most stations along a weld.
pub const MAX_STATIONS: usize = 1001;
/// Stations through the plate.
const POINTS: usize = 41;
/// The shear along the weld, as a share of the stress across it, above which the reply says that it is not
/// assessed. A choice: at a tenth it adds half a per cent to the two together (the root of the sum of squares).
const SHEAR_NOTED: f64 = 0.1;
/// The share of a vector's length below which it counts as none.
const NONE: f64 = 1e-9; // unit-factors: relative

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Range {
    from: Option<String>,
    to: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Class {
    range_at_2e6: f64,
    slope: f64,
    source: String,
}

/// A share as a percentage, with two digits.
fn share_of(share: f64) -> String {
    format!("{:.2} %", 100.0 * share)
}

fn positive(key: &str, v: f64) -> Result<f64> {
    if v > 0.0 && v.is_finite() { Ok(v) } else { Err(EngineError::invalid(key, "must be a positive number")) }
}

/// What the plate carries over `line`, per length of weld, towards the joint (`ahead`).
fn carried(line: &Line, ahead: [f64; 3]) -> Result<Carried> {
    let out = linearise(&line.samples, line.length, line.axes)?;
    // In the line's frame, whose x is the line.
    let normal = apply(&line.axes, &ahead);
    let along = cross([1.0, 0.0, 0.0], normal);
    let traction = |t: &[f64; 6]| {
        let [xx, yy, zz, xy, xz, yz] = *t;
        [dot([xx, xy, xz], normal), dot([xy, yy, yz], normal), dot([xz, yz, zz], normal)]
    };
    let (mean, bending) = (traction(&out.membrane), traction(&out.bending));
    let t = line.length;
    Ok(Carried { normal: t * dot(mean, normal), through: t * mean[0], along: t * dot(mean, along), moment: -t * t / 6.0 * dot(bending, normal) })
}

fn weld_root(s: &mut Session, p: &Value) -> Result<Value> {
    fieldcraft_model::progress::check()?;
    let (first, second, joint) = (xyz(p, "first")?, xyz(p, "second")?, xyz(p, "joint")?);
    let throat = positive("throat", req(p, "throat")?)?;
    let range: Range = req(p, "range")?;
    let class: Class = req(p, "class")?;
    positive("class", class.range_at_2e6)?;
    positive("class", class.slope)?;
    if class.source.trim().is_empty() {
        return Err(EngineError::invalid("class", "`source` says where the class comes from"));
    }
    let cycles = opt::<Option<f64>>(p, "cycles")?.flatten().map(|n| positive("cycles", n)).transpose()?;
    let run = if p.get("run").is_some_and(|v| !v.is_null()) { xyz(p, "run")? } else { [0.0; 3] };
    let stations = match norm(run) > 0.0 {
        true => super::mesh::optional_count(p, "stations", 11, 2..=MAX_STATIONS as u64)?,
        false => 1,
    };

    // The way to the joint: what `joint` is off the line, square to it and to the weld, so that any
    // point of the joint's face will do.
    let through = sub(second, first);
    let thickness = norm(through);
    let across = through.map(|v| v / thickness);
    let to_joint = sub(joint, first);
    let mut sideways = sub(to_joint, across.map(|v| v * dot(to_joint, across)));
    if norm(run) > 0.0 {
        let along = run.map(|v| v / norm(run));
        sideways = sub(sideways, along.map(|v| v * dot(to_joint, along)));
    }
    let distance = norm(sideways);
    if !(thickness > 0.0 && distance > NONE * thickness && distance.is_finite()) {
        return Err(EngineError::invalid("joint", "is a point on the face the plate is welded to, away from the line through the plate"));
    }
    let ahead = sideways.map(|v| v / distance);
    if dot(run, ahead).abs() > NONE * norm(run) || dot(run, across).abs() > NONE * norm(run) {
        return Err(EngineError::invalid("run", "goes along the weld: square to the line through the plate and to the way to the joint"));
    }

    let mut steps = Vec::new();
    for step in range.from.iter().chain([&range.to]) {
        steps.push((step.clone(), solid_static(s, step)?));
    }
    let mut found: Vec<(Value, f64)> = Vec::with_capacity(stations);
    for k in 0..stations {
        fieldcraft_model::progress::check()?;
        let share = if stations > 1 { k as f64 / (stations - 1) as f64 } else { 0.0 };
        let moved = |x: [f64; 3]| [0, 1, 2].map(|i| x[i] + share * run[i]);
        let mut change = Carried::default();
        for (step, result) in &steps {
            let line = sample(s, step, result, [moved(first), moved(second)], POINTS)?;
            // The last step less the one before it, if there is one.
            change = carried(&line, ahead)?.since(change);
        }
        let at_joint = change.at_joint(distance);
        let welds = throats(at_joint, thickness, throat).map_err(|e| EngineError::invalid("throat", e.to_string()))?;
        let worst = welds.iter().map(|w: &Throat| w.across).fold(0.0, f64::max);
        found.push((
            json!({
                "x": share * norm(run),
                "normal": at_joint.normal,
                "through": at_joint.through,
                "along": at_joint.along,
                "moment": at_joint.moment,
                "stress_range": {"first": welds[0].across, "second": welds[1].across},
                "shear_range": {"first": welds[0].along, "second": welds[1].along},
            }),
            worst,
        ));
    }
    let Some((worst, stress)) =
        found.iter().fold(None, |best: Option<&(Value, f64)>, x| if best.is_some_and(|b| b.1 >= x.1) { best } else { Some(x) })
    else {
        return Err(EngineError::Params("there is no station to assess".into()));
    };
    let life = 2e6 * libm::pow(class.range_at_2e6 / stress, class.slope);
    // The largest shear along either weld at any station, and what it stands beside there.
    let sheared = found.iter().filter_map(|(v, across)| {
        let along = ["first", "second"].iter().filter_map(|w| v["shear_range"][*w].as_f64()).fold(0.0, f64::max);
        (along > SHEAR_NOTED * across && along > NONE * class.range_at_2e6).then_some(along)
    });
    let warnings: Vec<String> = sheared
        .reduce(f64::max)
        .map(|along| {
            format!(
                "the shear along the weld has a range of up to {} of the class and is in neither the life nor the use: assess it beside them, with its own class",
                share_of(along / class.range_at_2e6)
            )
        })
        .into_iter()
        .collect();
    let mut worst = worst.clone();
    if let Some(o) = worst.as_object_mut() {
        o.insert("life".into(), if life.is_finite() { json!(life) } else { json!("infinite") });
        o.insert("use".into(), json!(stress / class.range_at_2e6));
        if let Some(n) = cycles {
            o.insert("damage".into(), json!(n / life));
        }
    }
    Ok(json!({
        "from": range.from,
        "to": range.to,
        "thickness": thickness,
        "distance": distance,
        "throat": throat,
        "class": {"range_at_2e6": class.range_at_2e6, "slope": class.slope, "source": class.source},
        "cycles": cycles,
        "worst": worst,
        "stations": found.into_iter().map(|(v, _)| v).collect::<Vec<_>>(),
        "warnings": warnings,
    }))
}

#[cfg(test)]
mod tests;
