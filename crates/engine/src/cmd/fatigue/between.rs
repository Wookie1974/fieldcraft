//! `results.fatigue.between`: the fatigue life of a part whose stress goes from one solved state to
//! another and back, for what `results.fatigue` cannot say: a part that already has stress in it
//! (a tightened bolt, a press fit, after an overload), and two load cases that are not one load
//! times a factor.

use serde_json::{Value, json};

use super::node_json;
use crate::cmd::path::current_result;
use crate::cmd::results::{Want, step_for};
use crate::cmd::{opt, req};
use crate::fatigue::{NodeFatigue, evaluate_between, worse};
use crate::requirement::Requirement;
use crate::results::{Kind, Quantity, shown, shown_all};
use crate::{CommandKind, CommandSpec, EngineError, Result, Session, StepResult};
use fieldcraft_model::{MeanStress, StressMeasure};

pub const BETWEEN: CommandSpec = CommandSpec {
    id: "results.fatigue.between",
    label: "Fatigue Between Two States",
    params: r#"{"step": "Work", "frame"?: 15, "other_step"?: "Work", "other_frame"?: 20, "set"?: "fillet", "measure": "signed_von_mises" | "max_abs_principal", "mean_stress": "none" | "goodman" | "gerber" | "soderberg" | "swt", "stress_factor"?: 1, "cycles"?: 2000000} — the stress-life fatigue of a part whose stress goes from one solved state to another and back: what results.fatigue cannot take, because it scales one linear step from zero. Stress the part has all the time (a tightened bolt, a press fit, what an overload left) is in both states, so it moves the mean and not the amplitude. A state is a static step, linear or nonlinear, at a frame of it (default its end); `other_step` defaults to the same step. A frame needs stress in the step's `output`. At each node the amplitude is the `measure` of half the difference of the two stress tensors. `signed_von_mises` takes the sum of the three mean normal stresses as the mean (Sines); `max_abs_principal` reads both on the plane whose normal stress changes most. Materials need fatigue data (model.material.fatigue) and, for the mean, strengths (model.material.strength). Replies as results.fatigue does: the node of least life (`min_life`), of least safety factor, the counts, `damage` after `cycles`, and `warnings`. Only the two ends of the cycle count: what happens on the way does not. A query: not journalled"#,
    form: Some(super::super::forms::RESULTS_FATIGUE_BETWEEN),
    kind: CommandKind::Session,
    requires: &[Requirement::Result],
    run: between,
};

/// A growth of the equivalent plastic strain from one state to the other, above which the part is said to yield in
/// every cycle. A choice: a tenth of a thousandth is a twentieth of what a proof stress is measured at (0.2 %).
const YIELDS_AGAIN: f64 = 1e-4;

/// One end of the cycle.
struct State {
    step: String,
    frame: Option<usize>,
    nodes: Vec<u32>,
    stress: Vec<[f64; 6]>,
    /// At the nodes, where the step has a plastic material and keeps it.
    plastic: Option<Vec<f64>>,
}

/// The state of `step` at `frame`; `names` are the parameters an error is about.
fn state(s: &Session, step: &str, frame: Option<usize>, names: [&str; 2]) -> Result<State> {
    let result: std::sync::Arc<StepResult> = current_result(s, step)?;
    result.on_mesh("results.fatigue.between")?;
    let Kind::Static(r) = result.kind() else {
        return Err(EngineError::invalid(names[0], format!("step `{step}` is not a static step, linear or nonlinear")));
    };
    let kept = |v: &[f64]| (v.len() == r.nodes.len()).then(|| v.to_vec());
    let (stress, plastic) = match (frame, &r.nonlinear) {
        (None, _) => (r.stress.clone(), kept(&r.plastic_strain)),
        (Some(_), None) => return Err(EngineError::invalid(names[1], format!("step `{step}` is linear and has one state: leave the frame out"))),
        (Some(k), Some(h)) => {
            let last = h.frames.len().saturating_sub(1);
            let f = h.frames.get(k).ok_or_else(|| EngineError::invalid(names[1], format!("step `{step}` has frames 0 to {last}")))?;
            if f.stress.is_empty() && h.is_final_frame(k, &r.displacement) {
                (r.stress.clone(), kept(&r.plastic_strain))
            } else {
                (f.stress.clone(), kept(&f.plastic_strain))
            }
        }
    };
    if stress.len() != r.nodes.len() {
        return Err(EngineError::invalid(
            names[1],
            format!("step `{step}` keeps no stress for its frames: add `stress` to the step's output and solve it again"),
        ));
    }
    Ok(State { step: step.to_string(), frame, nodes: r.nodes.clone(), stress, plastic })
}

fn between(s: &mut Session, p: &Value) -> Result<Value> {
    fieldcraft_model::progress::check()?;
    let step = step_for(s, p, Want::Mesh("results.fatigue.between"))?;
    let measure: StressMeasure = req(p, "measure")?;
    let mean_stress: MeanStress = req(p, "mean_stress")?;
    let other: String = opt(p, "other_step")?.unwrap_or_else(|| step.clone());
    if s.latest_result(&other).is_none() {
        return Err(EngineError::invalid("other_step", format!("step `{other}` has no result; solve it first")));
    }
    let frames = [opt::<usize>(p, "frame")?, opt::<usize>(p, "other_frame")?];
    if step == other && frames[0] == frames[1] {
        return Err(EngineError::invalid("other_step", "the two states are the same: give another step, or another frame of this one"));
    }
    let positive = |key: &str| -> Result<Option<f64>> {
        match opt::<f64>(p, key)? {
            Some(v) if !(v > 0.0 && v.is_finite()) => Err(EngineError::invalid(key, "must be a positive number")),
            v => Ok(v),
        }
    };
    let (stress_factor, cycles) = (positive("stress_factor")?.unwrap_or(1.0), positive("cycles")?);
    let (a, b) = (state(s, &step, frames[0], ["step", "frame"])?, state(s, &other, frames[1], ["other_step", "other_frame"])?);
    if a.nodes != b.nodes {
        return Err(EngineError::invalid("other_step", format!("step `{other}` was solved on other nodes than step `{step}`")));
    }
    let only: Option<Vec<usize>> = match opt::<String>(p, "set")? {
        Some(name) => Some(s.model.resolve_set(&name)?.nodes.iter().filter_map(|n| a.nodes.binary_search(n).ok()).collect()),
        None => None,
    };
    let (found, mut warnings) = evaluate_between(&s.model, &a.nodes, [&a.stress, &b.stress], measure, (mean_stress, stress_factor), only.as_deref())?;

    let display = s.units().clone();
    let pressure = |x: f64| shown(Quantity::Pressure, x, &display);
    let xyz = |label: u32| s.model.node(label).map(|n| shown_all(Quantity::Length, n.xyz, &display));
    let worst = found.iter().filter(|(_, n)| n.point.damage > 0.0).fold(None, |best: Option<&(u32, NodeFatigue)>, x| match best {
        Some(b) if !worse(&x.1.point, &b.1.point) => best,
        _ => Some(x),
    });
    let least = found
        .iter()
        .filter_map(|(l, n)| n.point.safety_factor.map(|f| (*l, f)))
        .fold(None, |best: Option<(u32, f64)>, x| if best.is_some_and(|b| b.1 <= x.1) { best } else { Some(x) });
    let count = |f: &dyn Fn(&NodeFatigue) -> bool| found.iter().filter(|(_, n)| f(n)).count();
    let (infinite, failures, yielding) = (count(&|n| n.point.damage == 0.0), count(&|n| n.point.static_failure), count(&|n| n.above_yield));
    if yielding > 0 {
        warnings.push(format!(
            "at {yielding} node(s) the stress changes by more than twice the yield strength, so the part yields one way and back in every cycle: stress-life does not apply there (strain-life would)"
        ));
    }
    // What both states have in common may have yielded once; what grows between them yields every time.
    let place = |i: usize| a.nodes.get(i).copied();
    if let (Some(x), Some(y)) = (&a.plastic, &b.plastic) {
        let looked: Vec<usize> = only.clone().unwrap_or_else(|| (0..a.nodes.len()).collect());
        let grows = || looked.iter().filter_map(|&i| Some((i, (x.get(i)? - y.get(i)?).abs()))).filter(|(_, g)| *g > YIELDS_AGAIN);
        let grown = grows().fold(None, |best: Option<(usize, f64)>, g| if best.is_some_and(|b| b.1 >= g.1) { best } else { Some(g) });
        if let Some((i, g)) = grown {
            warnings.push(format!(
                "at {} node(s) the part yields on the way from one state to the other (the plastic strain grows by up to {g:.2e}, at node {}). The cycle is not elastic the first time; compare two states after it has settled, such as the next loading and unloading in the same step",
                grows().count(),
                place(i).unwrap_or_default()
            ));
        }
    }
    if failures > 0 {
        warnings.push(format!(
            "{failures} node(s) are static failures (a mean at or past the strength of the correction, or a stress at or above the ultimate strength): life 0"
        ));
    }
    if found.is_empty() {
        warnings.push("no node of the selection has fatigue data".into());
    }
    Ok(json!({
        "step": a.step,
        "frame": a.frame,
        "other_step": b.step,
        "other_frame": b.frame,
        "measure": measure,
        "mean_stress": mean_stress,
        "stress_factor": stress_factor,
        "cycles": cycles,
        "nodes": {"assessed": found.len(), "infinite_life": infinite, "static_failures": failures, "yielding_in_each_cycle": yielding},
        "min_life": worst.map(|(l, n)| {
            let mut v = node_json(n, &pressure, true);
            v["node"] = json!(l);
            v["xyz"] = json!(xyz(*l));
            v["damage_after_cycles"] = json!(cycles.map(|c| c * n.point.damage));
            v
        }),
        "min_safety_factor": least.map(|(l, f)| {
            let n = found.iter().find(|(x, _)| *x == l).map(|(_, n)| n);
            json!({"node": l, "xyz": xyz(l), "value": if f == f64::INFINITY { json!("infinite") } else { json!(f) },
                "stress_amplitude": n.map(|n| pressure(n.point.amplitude)), "mean_stress": n.map(|n| pressure(n.point.mean))})
        }),
        "warnings": warnings,
        "units": {"stress": crate::results::unit_of(Quantity::Pressure, &display), "xyz": crate::results::unit_of(Quantity::Length, &display)},
        "method": "stress-life (S-N) between two states of stress; one cycle goes from the one to the other and back",
    }))
}

#[cfg(test)]
mod tests;
