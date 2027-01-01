//! `results.fatigue.between` against the cycle worked out by hand.

use serde_json::{Value, json};

use crate::Session;

const SU: f64 = 500.0;
const SE: f64 = 200.0;

/// A bar 100 × 10 × 10 mm along X, free to get thinner, with an endurance limit and an ultimate strength; loads `steady`
/// and `work` pull at its other end.
fn bar(yields: bool, steps: &[Value]) -> Session {
    let mut s = Session::default();
    let corners: Vec<[f64; 3]> = [0.0, 10.0].iter().flat_map(|z| [[0.0, 0.0, *z], [100.0, 0.0, *z], [100.0, 10.0, *z], [0.0, 10.0, *z]]).collect();
    let mut material = json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0}});
    if yields {
        material["plastic"] = json!({"type": "table", "points": [{"stress": 250, "strain": 0}, {"stress": 350, "strain": 0.01}]});
    }
    let mut script = vec![
        json!({"command": "model.units", "params": {"system": "mm-t-s-N-MPa"}}),
        json!({"command": "mesh.block", "params": {"body": "B", "kind": "hex8", "corners": corners, "divisions": [4, 1, 1], "faces": {"6": "root", "4": "end", "3": "side", "1": "low"}}}),
        json!({"command": "model.set.create", "params": {"name": "all", "geometry": [{"body": "B"}]}}),
        json!({"command": "model.set.create", "params": {"name": "root", "geometry": [{"body": "B", "face": "root"}]}}),
        json!({"command": "model.set.create", "params": {"name": "end", "geometry": [{"body": "B", "face": "end"}]}}),
        json!({"command": "model.material.create", "params": material}),
        json!({"command": "model.material.strength", "params": {"name": "Steel", "yield": 250, "ultimate": SU}}),
        json!({"command": "model.material.fatigue", "params": {"name": "Steel", "fatigue": {"curve": {"type": "basquin", "coefficient": 1000, "exponent": -0.1}, "endurance_limit": SE}}}),
        json!({"command": "model.section.create", "params": {"name": "s", "set": "all", "material": "Steel", "kind": {"type": "solid"}}}),
        // Free to get thinner as it yields, so that its stress is one pull along X.
        json!({"command": "model.set.create", "params": {"name": "side", "geometry": [{"body": "B", "face": "side"}]}}),
        json!({"command": "model.set.create", "params": {"name": "low", "geometry": [{"body": "B", "face": "low"}]}}),
        json!({"command": "model.boundary_condition.create", "params": {"name": "x", "type": "symmetry", "target": {"set": "root"}, "plane": "x"}}),
        json!({"command": "model.boundary_condition.create", "params": {"name": "y", "type": "symmetry", "target": {"set": "side"}, "plane": "y"}}),
        json!({"command": "model.boundary_condition.create", "params": {"name": "z", "type": "symmetry", "target": {"set": "low"}, "plane": "z"}}),
        json!({"command": "model.load.create", "params": {"name": "steady", "type": "force", "target": {"set": "end"}, "vector": [10000, 0, 0]}}),
        json!({"command": "model.load.create", "params": {"name": "work", "type": "force", "target": {"set": "end"}, "vector": [12000, 0, 0]}}),
    ];
    script.extend_from_slice(steps);
    s.run_script(&json!(script)).unwrap();
    s
}

fn close(v: &Value, want: f64) {
    let got = v.as_f64().unwrap_or_else(|| panic!("{v} is no number, {want} is expected"));
    assert!((got - want).abs() <= 1e-6 * want.abs(), "{got} against {want}");
}

/// Tightened to 100 MPa, and 120 more with the load: an amplitude of 60 on a mean of 160, where the same 120 from zero
/// is 60 on 60. In either order.
#[test]
fn a_stress_the_part_has_all_the_time_moves_the_mean_alone() {
    let step = |name: &str, loads: Value| {
        [
            json!({"command": "model.step.create", "params": {"name": name, "procedure": {"type": "static"}, "boundary_conditions": ["x", "y", "z"], "loads": loads}}),
            json!({"command": "solve.static", "params": {"step": name}}),
        ]
    };
    let mut s = bar(false, &[step("Tight", json!(["steady"])), step("Loaded", json!(["steady", "work"]))].concat());
    for measure in ["signed_von_mises", "max_abs_principal"] {
        for (a, b) in [("Tight", "Loaded"), ("Loaded", "Tight")] {
            let r = s
                .execute(
                    "results.fatigue.between",
                    &json!({"step": a, "other_step": b, "measure": measure, "mean_stress": "goodman", "cycles": 1000}),
                )
                .unwrap();
            close(&r["min_safety_factor"]["stress_amplitude"], 60.0);
            close(&r["min_safety_factor"]["mean_stress"], 160.0);
            close(&r["min_safety_factor"]["value"], 1.0 / (60.0 / SE + 160.0 / SU));
            assert_eq!((&r["min_life"], &r["nodes"]["infinite_life"]), (&Value::Null, &json!(20)), "{r}");
            assert_eq!(r["warnings"], json!([]));
        }
    }
    // Without the limit the curve is read: N = ½ (σ_ar / 1000)^(−10), σ_ar = 60 / (1 − 160 / 500).
    s.execute("model.material.fatigue", &json!({"name": "Steel", "fatigue": {"curve": {"type": "basquin", "coefficient": 1000, "exponent": -0.1}}}))
        .unwrap();
    let p = json!({"step": "Loaded", "other_step": "Tight", "set": "end", "measure": "signed_von_mises", "mean_stress": "goodman", "cycles": 1e6});
    let r = s.execute("results.fatigue.between", &p).unwrap();
    let life = 0.5 * (60.0 / (1.0 - 160.0 / SU) / 1000.0f64).powi(-10);
    close(&r["min_life"]["life"], life);
    close(&r["min_life"]["damage_after_cycles"], 1e6 / life);
    assert_eq!(r["nodes"]["assessed"], 4);
}

/// Loaded until it yields, let go by half and loaded again, in one step: from the first state to the top it yields, and
/// is told so; between half and the top it only swings.
#[test]
fn two_frames_of_a_step_that_yields() {
    let step = |output: Value| {
        json!({"command": "model.step.create", "params": {"name": "Over", "boundary_conditions": ["x", "y", "z"], "loads": ["steady", "work"], "output": output,
            "procedure": {"type": "nonlinear_static", "nonlinear_geometry": false, "initial_increment": 0.125, "max_increment": 0.125,
                "load_path": [[0, 0], [0.25, 1.3], [0.5, 0.65], [0.75, 1.3], [1, 0.65]]}}})
    };
    let solve = json!({"step": "Over"});
    let mut s = bar(true, &[step(json!(["displacement", "stress", "plastic_strain"]))]);
    let solved = s.execute("solve.nonlinear", &solve).unwrap();
    // The frames at the turning points, and the one before the last; frame 0 is the start.
    let factors: Vec<f64> =
        solved["increments"].as_array().unwrap().iter().filter(|i| i["converged"] == true).map(|i| i["load_factor"].as_f64().unwrap()).collect();
    let at = |factor: f64| (1u32..).zip(&factors).filter(|(_, f)| (**f - factor).abs() < 1e-12).map(|(k, _)| k).collect::<Vec<_>>();
    let (tops, halves, last) = (at(1.3), at(0.65), factors.len());
    let (first, top) = (tops[0], tops[1]);
    let half = *halves.iter().find(|k| **k > first).unwrap();
    let p = |frame: u32, other: Value| json!({"step": "Over", "frame": frame, "other_frame": other, "measure": "signed_von_mises", "mean_stress": "none"});
    let most = 1.3 * 220.0;
    // The last frame by its number and as the step's end are one.
    for other in [Some(last as u32), None, Some(half)] {
        let mut params = p(top, json!(other));
        if other.is_none() {
            params.as_object_mut().unwrap().remove("other_frame");
        }
        let r = s.execute("results.fatigue.between", &params).unwrap();
        close(&r["min_safety_factor"]["stress_amplitude"], most / 4.0);
        close(&r["min_safety_factor"]["mean_stress"], 0.75 * most);
        assert_eq!(r["warnings"], json!([]), "{r}");
    }
    let once = s.execute("results.fatigue.between", &p(first, json!(0))).unwrap();
    assert!(once["warnings"].to_string().contains("the part yields on the way"), "{once}");
    let refused = |s: &mut Session, p: Value| s.execute("results.fatigue.between", &p).unwrap_err().to_string();
    assert!(refused(&mut s, p(top, json!(top))).contains("the two states are the same"));
    assert!(refused(&mut s, p(top, json!(9999))).contains(&format!("frames 0 to {last}")));
    assert!(
        refused(&mut s, json!({"step": "Over", "other_step": "No", "measure": "signed_von_mises", "mean_stress": "none"})).contains("has no result")
    );
    // A step that keeps no stress for its frames says what to do.
    let mut s = bar(true, &[step(json!(["displacement"]))]);
    s.execute("solve.nonlinear", &solve).unwrap();
    assert!(refused(&mut s, p(top, json!(half))).contains("add `stress` to the step's output"));
}
