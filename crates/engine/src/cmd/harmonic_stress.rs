//! `results.harmonic.stress`: how large the stress of a harmonic step gets in a cycle, at every frequency of the sweep,
//! and its parts at one ([`fieldcraft_solver::harmonic_stress`]).

use serde_json::{Value, json};

use super::path::{current_result, optional_index};
use super::results::{Want, step_for};
use super::{labels, opt};
use crate::requirement::Requirement;
use crate::results::{Kind, Quantity, harmonic, shown, shown_all};
use crate::{CommandKind, CommandSpec, EngineError, Result, Session};

/// Most nodes one reply lists.
const MAX_NODES: usize = 10_000;

/// How many times the elastic stress the stress is before the reply says that the damping raises it.
const RAISED: f64 = 1.01;

pub const STRESS: CommandSpec = CommandSpec {
    id: "results.harmonic.stress",
    label: "Harmonic Stress",
    params: r#"{"step": "Shake", "set"?: "fillet" or "nodes"?: [1, 2], "frame"?: 40} — the stress of a solved harmonic step, which keeps displacements alone: found from them with the step's stiffness and its structural and stiffness-proportional damping, at the nodes, averaged over the elements there as in a static step. Everything is the largest over the whole cycle, not the stress at one moment: `peak_von_mises` is the largest von Mises stress in it (exact, also where the components peak at different times), and `stress_amplitude` (xx, yy, zz, xy, xz, yz) how far each component swings to either side. Replies `sweep`: for each frequency the largest `peak_von_mises` and its `node`, over every node or those of `set` or `nodes` (to leave out the edge of a support, say); `peak`: the largest of the sweep; and with `set` or `nodes`, `nodes`: for each of them at `frame` (a frequency by its index from 0; default that of the peak) also `stress` and `stress_imag`, the parts in step with cos ωt and with −sin ωt. Of a shell's two faces a node has the one with more, named in its `face` (`top` or `bottom`): neighbours can differ. The stress holds the part of the structural and the stiffness-proportional damping, `raised_by_damping` times the elastic stress; `warnings` says when that is more than 1 %. A static load of the part comes on top and is not in it. A model with beams is refused. The contour field `peak_von_mises` draws it. A query: not journalled"#,
    form: Some(super::forms::RESULTS_HARMONIC_STRESS),
    kind: CommandKind::Session,
    requires: &[Requirement::Result],
    run: stress,
};

fn stress(s: &mut Session, p: &Value) -> Result<Value> {
    fieldcraft_model::progress::check()?;
    let step = step_for(s, p, Want::Frames)?;
    let result = current_result(s, &step)?;
    let Kind::Harmonic(r) = result.kind() else {
        return Err(EngineError::invalid("step", format!("step `{step}` is not a harmonic step")));
    };
    let listed = match (p.get("nodes"), opt::<String>(p, "set")?) {
        (Some(_), Some(_)) => return Err(EngineError::invalid("set", "give `nodes` or `set`, not both")),
        (Some(_), None) => labels(p, "nodes", MAX_NODES)?,
        (None, Some(name)) => {
            let set = s.model.resolve_set(&name)?;
            if set.nodes.is_empty() || set.nodes.len() > MAX_NODES {
                return Err(EngineError::invalid("set", format!("set `{name}` has {} nodes; 1 to {MAX_NODES} can be listed", set.nodes.len())));
            }
            set.nodes
        }
        (None, None) => Vec::new(),
    };
    let places = listed
        .iter()
        .map(|l| r.nodes.binary_search(l).map_err(|_| EngineError::invalid("nodes", format!("node {l} is not in the results"))))
        .collect::<Result<Vec<usize>>>()?;
    let asked = optional_index(p, "frame")?;
    // Refused before the sweep is worked through.
    harmonic::frame(r, crate::results::Pick { mode: 1, frame: asked })?;

    let stresses = harmonic::stresses(&s.model, r)?;
    let display = s.units();
    let pressure = |v: f64| shown(Quantity::Pressure, v, display);
    let hz = |v: f64| shown(Quantity::Frequency, v, display);
    let (mut sweep, mut peak): (Vec<Value>, Option<(usize, f64, Value)>) = (Vec::with_capacity(r.frames.len()), None);
    for (k, f) in r.frames.iter().enumerate() {
        fieldcraft_model::progress::check()?;
        let all = stresses.at(f)?.peak_von_mises;
        let mut most: Option<(usize, f64)> = None;
        let mut take = |i: usize| {
            if let Some(&v) = all.get(i).filter(|v| v.is_finite() && most.is_none_or(|(_, m)| **v > m)) {
                most = Some((i, v));
            }
        };
        if places.is_empty() {
            (0..all.len()).for_each(&mut take)
        } else {
            places.iter().copied().for_each(&mut take)
        }
        let Some((i, v)) = most else { continue };
        let entry = json!({"frame": k, "frequency": hz(f.frequency), "node": r.nodes.get(i), "peak_von_mises": pressure(v)});
        if peak.as_ref().is_none_or(|(_, m, _)| v > *m) {
            peak = Some((k, v, entry.clone()));
        }
        sweep.push(entry);
    }
    // The whole tensor is raised alike, so one number says it.
    let raised = |k: usize| r.frames.get(k).map_or(1.0, |f| stresses.raised_by_damping(f.frequency));
    let mut warnings: Vec<String> = Vec::new();
    if let Some(k) = (0..r.frames.len()).max_by(|a, b| raised(*a).total_cmp(&raised(*b))).filter(|k| raised(*k) > RAISED) {
        warnings.push(format!(
            "the damping proportional to the stiffness and the structural damping raise the stress by up to {:.0} % (at {:.4} {}): right for a material that resists its rate of strain; where the damping stands for joints or was only fitted to one mode, divide by `raised_by_damping`",
            100.0 * (raised(k) - 1.0),
            hz(r.frames.get(k).map_or(0.0, |f| f.frequency)),
            display.symbol(Quantity::Frequency)
        ));
    }
    let mut reply = json!({
        "step": step,
        "sweep": sweep,
        "peak": peak.as_ref().map(|(_, _, e)| e),
        "units": {"pressure": display.symbol(Quantity::Pressure), "frequency": display.symbol(Quantity::Frequency)},
        "warnings": warnings,
        "note": "the largest values over the whole cycle, not the stress at one moment; a static load comes on top",
    });
    if let Some(f) = asked.or(peak.map(|(k, ..)| k)).filter(|_| !places.is_empty()).and_then(|k| r.frames.get(k)) {
        let at = stresses.at(f)?;
        let all = |v: [f64; 6]| shown_all(Quantity::Pressure, v, display);
        reply["frequency"] = json!(hz(f.frequency));
        reply["raised_by_damping"] = json!(stresses.raised_by_damping(f.frequency));
        reply["nodes"] = places
            .iter()
            .filter_map(|&i| {
                let (re, im) = (*at.stress.get(i)?, *at.stress_imag.get(i)?);
                let amplitude: [f64; 6] = std::array::from_fn(|k| libm::hypot(re[k], im[k]));
                Some(json!({
                    "node": r.nodes.get(i),
                    "face": at.face.get(i),
                    "peak_von_mises": at.peak_von_mises.get(i).map(|v| pressure(*v)),
                    "stress_amplitude": all(amplitude),
                    "stress": all(re),
                    "stress_imag": all(im),
                }))
            })
            .collect();
    }
    Ok(reply)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cube pulled by 100 MPa and sheared by 80 MPa a quarter cycle later, slowly: √3 · 80 = 138.6 is the larger, and
    /// the two are never there together. In step they make √(100² + 3 · 80²) = 171.
    fn cube(phase: f64) -> Session {
        let mut s = Session::default();
        let mut script = vec![
            json!({"command": "model.units", "params": {"system": "mm-t-s-N-MPa"}}),
            json!({"command": "mesh.block", "params": {"body": "Cube", "kind": "hex20", "divisions": [1, 1, 1],
                "corners": [[0,0,0],[10,0,0],[10,10,0],[0,10,0],[0,0,10],[10,0,10],[10,10,10],[0,10,10]], "faces": {"6": "x0", "4": "x1", "3": "y0", "5": "y1", "1": "z0"}}}),
            json!({"command": "model.set.create", "params": {"name": "all", "geometry": [{"body": "Cube"}]}}),
            json!({"command": "model.material.create", "params": {"name": "M", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0}, "density": 7.85e-9}}),
            json!({"command": "model.material.strength", "params": {"name": "M", "yield": 300}}),
            json!({"command": "model.section.create", "params": {"name": "S", "set": "all", "material": "M", "kind": {"type": "solid"}}}),
        ];
        for f in ["x0", "x1", "y0", "y1"] {
            script.push(json!({"command": "model.set.create", "params": {"name": f, "geometry": [{"body": "Cube", "face": f}]}}));
        }
        // Without sideways contraction a clamped face leaves both stresses even.
        script.push(json!({"command": "model.boundary_condition.create", "params": {"name": "held", "type": "fixed", "target": {"set": "x0"}}}));
        for (name, set, vector) in [("pull", "x1", [100, 0, 0]), ("end", "x1", [0, 80, 0]), ("top", "y1", [80, 0, 0]), ("bottom", "y0", [-80, 0, 0])]
        {
            script.push(json!({"command": "model.load.create", "params": {"name": name, "type": "traction", "set": set, "vector": vector}}));
        }
        let phases: Vec<Value> = ["end", "top", "bottom"].iter().map(|l| json!({"load": l, "phase": phase})).collect();
        script.push(json!({"command": "model.step.create", "params": {"name": "Shake", "procedure": {"type": "harmonic", "start_hz": 1, "stop_hz": 2, "points": 2, "damping": {"structural": 0.02}, "phases": phases},
            "boundary_conditions": ["held"], "loads": ["pull", "end", "top", "bottom"]}}));
        script.push(json!({"command": "solve.harmonic", "params": {"step": "Shake"}}));
        s.run_script(&Value::Array(script)).unwrap();
        s
    }

    #[test]
    fn the_peak_is_that_of_the_cycle_not_of_one_moment() {
        let quarter = std::f64::consts::FRAC_PI_2;
        for (phase, want) in [(0.0, (100f64 * 100.0 + 3.0 * 6400.0).sqrt()), (quarter, 80.0 * 3f64.sqrt())] {
            let mut s = cube(phase);
            let r = s.execute("results.harmonic.stress", &json!({"step": "Shake", "set": "x1"})).unwrap();
            let near = |v: &Value, w: f64| (v.as_f64().unwrap() - w).abs() < 1e-3;
            assert!(near(&r["peak"]["peak_von_mises"], want) && r["sweep"].as_array().unwrap().len() == 2, "{r}");
            for n in r["nodes"].as_array().unwrap() {
                assert!(near(&n["peak_von_mises"], want) && near(&n["stress_amplitude"][0], 100.0) && near(&n["stress_amplitude"][3], 80.0), "{n}");
            }
            // η = 0.02 raises the stress by 0.02 %: not worth a word.
            assert!(r["warnings"].as_array().unwrap().is_empty() && near(&r["raised_by_damping"], 1.0002) && r["nodes"][0]["face"].is_null(), "{r}");
            // The contour draws the same, says what it is, and is withheld once the model has changed.
            let c = s.execute("results.contour", &json!({"step": "Shake", "field": "peak_von_mises"})).unwrap();
            assert!(near(&c["contour"]["range"]["max"]["value"], want), "{c}");
            assert!(crate::results::Field::parse("peak_von_mises").unwrap().label().contains("over the cycle"));
            s.execute("model.material.edit", &json!({"name": "M", "elastic": {"type": "isotropic", "young": 100000, "poisson": 0}})).unwrap();
            assert!(s.execute("results.harmonic.stress", &json!({"step": "Shake"})).unwrap_err().to_string().contains("stale"));
            assert!(s.execute("results.contour", &json!({"step": "Shake", "field": "peak_von_mises"})).is_err());
        }
    }

    /// A damping that raises the stress by 12 % at 2 Hz, √(1 + 0.5²), says so.
    #[test]
    fn a_damping_that_raises_the_stress_says_so() {
        let mut s = cube(0.0);
        let damping = json!({"beta": 0.5 / (4.0 * std::f64::consts::PI)});
        s.execute(
            "model.step.edit",
            &json!({"name": "Shake", "procedure": {"type": "harmonic", "start_hz": 1, "stop_hz": 2, "points": 2, "damping": damping},
            "boundary_conditions": ["held"], "loads": ["pull"]}),
        )
        .unwrap();
        s.execute("solve.harmonic", &json!({"step": "Shake"})).unwrap();
        let r = s.execute("results.harmonic.stress", &json!({"step": "Shake", "set": "x1", "frame": 1})).unwrap();
        assert!((r["raised_by_damping"].as_f64().unwrap() - 1.25f64.sqrt()).abs() < 1e-9, "{r}");
        assert!(r["warnings"][0].as_str().unwrap().contains("raise the stress by up to 12 % (at 2.0000"), "{r}");
    }

    /// A beam anywhere in the mesh: the table, the contour and the list of fields all say that the stress is not there.
    #[test]
    fn a_model_with_beams_is_refused_aloud() {
        let mut s = Session::default();
        s.run_script(&json!([
            {"command": "mesh.node.add", "params": {"label": 1, "xyz": [0, 0, 0]}},
            {"command": "mesh.node.add", "params": {"label": 2, "xyz": [1000, 0, 0]}},
            {"command": "mesh.element.add", "params": {"label": 7, "kind": "beam2", "nodes": [1, 2]}},
            {"command": "model.material.create", "params": {"name": "M", "density": 7.85e-9, "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}}},
            {"command": "model.set.create", "params": {"name": "all", "elements": [7]}},
            {"command": "model.set.create", "params": {"name": "wall", "nodes": [1]}},
            {"command": "model.set.create", "params": {"name": "tip", "nodes": [2]}},
            {"command": "model.section.create", "params": {"name": "S", "set": "all", "material": "M", "kind": {"type": "beam", "profile": {"type": "circle", "radius": 10}, "orientation": [0, 0, 1]}}},
            {"command": "model.boundary_condition.create", "params": {"name": "held", "type": "fixed", "target": {"set": "wall"}}},
            {"command": "model.load.create", "params": {"name": "F", "type": "force", "target": {"set": "tip"}, "vector": [0, 0, 1]}},
            {"command": "model.step.create", "params": {"name": "Shake", "procedure": {"type": "harmonic", "start_hz": 1, "stop_hz": 2, "points": 2}, "boundary_conditions": ["held"], "loads": ["F"]}},
            {"command": "solve.harmonic", "params": {"step": "Shake"}},
        ]))
        .unwrap();
        let e = s.execute("results.harmonic.stress", &json!({"step": "Shake"})).unwrap_err().to_string();
        assert!(e.contains("with beams (element 7"), "{e}");
        let e = s.execute("results.contour", &json!({"step": "Shake", "field": "peak_von_mises"})).unwrap_err().to_string();
        assert!(e.contains("not supported yet in a model with beams"), "{e}");
        let (r, _) = s.latest_result("Shake").unwrap();
        assert!(crate::results::cycle_stress_lacks_beams(&s.model, r));
        assert!(!crate::results::available_in(&s.model, r).iter().any(|f| f.id() == "peak_von_mises"));
    }

    #[test]
    fn hostile_input_is_refused() {
        let mut s = cube(0.0);
        for bad in [
            json!({"step": "Nope"}),
            json!({"step": "Shake", "frame": 2}),
            json!({"step": "Shake", "frame": -1}),
            json!({"step": "Shake", "nodes": [999_999]}),
            json!({"step": "Shake", "nodes": [1], "set": "x1"}),
            json!({"step": "Shake", "set": "nope"}),
        ] {
            assert!(s.execute("results.harmonic.stress", &bad).is_err(), "{bad}");
        }
        s.execute(
            "model.step.create",
            &json!({"name": "Still", "procedure": {"type": "static"}, "boundary_conditions": ["held"], "loads": ["pull"]}),
        )
        .unwrap();
        s.execute("solve.static", &json!({"step": "Still"})).unwrap();
        assert!(s.execute("results.harmonic.stress", &json!({"step": "Still"})).is_err());
    }
}
