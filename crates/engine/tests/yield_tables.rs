//! The factor of safety with a yield strength that follows the temperature: a bar in uniform tension
//! whose temperature varies along it, so the factor is σ_y(T(x)) / σ in closed form.

use fieldcraft_engine::Session;
use serde_json::{Value, json};

/// 200 × 20 × 20 mm, ν = 0 and no expansion, pulled with 50 MPa; `warm` is the temperature load (none
/// for a cold step) and `extra` merges into the material.
fn bar(warm: Option<&str>, procedure: Value, extra: Value) -> Session {
    let mut s = Session::default();
    let mut material = json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0}, "strength": {"yield": 235},
        "temperature_dependent": {"yield": [[20, 235], [220, 185], [420, 95]]}});
    for (k, v) in extra.as_object().unwrap() {
        material[k] = v.clone();
    }
    let mut commands = vec![
        (
            "mesh.block",
            json!({"body": "Bar", "kind": "hex8", "corners": [[0,0,0],[200,0,0],[200,20,0],[0,20,0],[0,0,20],[200,0,20],[200,20,20],[0,20,20]], "divisions": [8, 1, 1], "faces": {"6": "x0", "4": "x1"}}),
        ),
        ("model.set.create", json!({"name": "all", "geometry": [{"body": "Bar"}]})),
        ("model.set.create", json!({"name": "x0", "geometry": [{"body": "Bar", "face": "x0"}]})),
        ("model.set.create", json!({"name": "x1", "geometry": [{"body": "Bar", "face": "x1"}]})),
        ("model.material.create", material),
        ("model.section.create", json!({"name": "solid", "set": "all", "material": "Steel", "kind": {"type": "solid"}})),
        ("model.boundary_condition.create", json!({"name": "root", "type": "fixed", "target": {"set": "x0"}})),
        ("model.load.create", json!({"name": "pull", "type": "traction", "set": "x1", "vector": [50, 0, 0]})),
    ];
    let mut loads = vec!["pull"];
    if let Some(expression) = warm {
        let load = json!({"name": "warm", "type": "temperature_field", "target": {"set": "all"}, "expression": expression, "length_unit": "mm", "temperature_unit": "°C"});
        commands.push(("model.load.create", load));
        loads.push("warm");
    }
    commands.push(("model.step.create", json!({"name": "Pull", "procedure": procedure, "boundary_conditions": ["root"], "loads": loads})));
    for (command, params) in commands {
        s.execute(command, &params).unwrap_or_else(|e| panic!("{command}: {e}"));
    }
    s
}

fn contour(s: &mut Session) -> Result<Value, String> {
    s.execute("results.contour", &json!({"step": "Pull", "field": "safety_factor"})).map_err(|e| e.to_string())
}

fn bounds(reply: &Value) -> [f64; 2] {
    ["min", "max"].map(|end| reply["contour"]["range"][end]["value"].as_f64().unwrap())
}

#[test]
fn the_factor_follows_the_temperature_along_a_bar() {
    // 20 °C at the root and 420 °C at the end: 235/50 there and 95/50 here.
    let mut s = bar(Some("20 + 2 * x"), json!({"type": "static"}), json!({}));
    s.execute("solve.static", &json!({})).unwrap();
    let reply = contour(&mut s).unwrap();
    let [low, high] = bounds(&reply);
    assert!((low - 1.9).abs() < 1e-9 && (high - 4.7).abs() < 1e-9, "{reply}");
    assert!(reply.get("warnings").is_none(), "{reply}");
    // Between the nodes, on both slopes of the table: x = 30 (80 °C) and x = 160 (340 °C).
    let path =
        s.execute("results.path", &json!({"step": "Pull", "field": "safety_factor", "points": [[30, 7, 11], [160, 7, 11]], "samples": 2})).unwrap();
    for (value, want) in path["values"].as_array().unwrap().iter().zip([(235.0 - 60.0 * 0.25) / 50.0, (185.0 - 120.0 * 0.45) / 50.0]) {
        assert!((value.as_f64().unwrap() - want).abs() < 1e-9, "{path} vs {want}");
    }
    // An edited table makes the result stale, like the constant.
    s.execute("model.material.strength", &json!({"name": "Steel", "yield": 240})).unwrap();
    assert!(contour(&mut s).is_err());
}

#[test]
fn a_coupled_step_gives_its_own_temperatures() {
    let thermal = json!({"thermal": {"conductivity": 50}});
    let mut s = bar(None, json!({"type": "coupled_temperature_displacement"}), thermal);
    for (name, set, value) in [("cold", "x0", 20), ("hot", "x1", 420)] {
        s.execute("model.boundary_condition.create", &json!({"name": name, "type": "temperature", "target": {"set": set}, "value": value})).unwrap();
    }
    let step = json!({"name": "Pull", "procedure": {"type": "coupled_temperature_displacement"}, "boundary_conditions": ["root", "cold", "hot"], "loads": ["pull"]});
    s.execute("model.step.edit", &step).unwrap();
    s.execute("solve.static", &json!({})).unwrap();
    let reply = contour(&mut s).unwrap();
    let [low, high] = bounds(&reply);
    assert!((low - 1.9).abs() < 1e-7 && (high - 4.7).abs() < 1e-7, "{reply}");
}

#[test]
fn the_reply_warns_where_the_table_was_not_followed() {
    // No temperatures: the constant, said.
    let mut s = bar(None, json!({"type": "static"}), json!({}));
    s.execute("solve.static", &json!({})).unwrap();
    let reply = contour(&mut s).unwrap();
    assert!((bounds(&reply)[0] - 4.7).abs() < 1e-9 && reply["warnings"][0].as_str().unwrap().contains("no temperatures"), "{reply}");
    // Beyond the table: its end value, said in the display units.
    let mut s = bar(Some("20 + 3 * x"), json!({"type": "static"}), json!({}));
    s.execute("solve.static", &json!({})).unwrap();
    let reply = contour(&mut s).unwrap();
    let warning = reply["warnings"][0].as_str().unwrap();
    assert!((bounds(&reply)[0] - 1.9).abs() < 1e-9 && warning.contains("620 °C") && warning.contains("yield strength"), "{reply}");
}

#[test]
fn a_nonlinear_step_and_the_fatigue_assessment_refuse_the_table() {
    let mut s = bar(Some("20 + 2 * x"), json!({"type": "nonlinear_static"}), json!({}));
    s.execute("solve.nonlinear", &json!({})).unwrap();
    let e = contour(&mut s).unwrap_err();
    assert!(e.contains("nonlinear") && e.contains("not supported yet"), "{e}");
    let fatigue = json!({"fatigue": {"curve": {"type": "basquin", "coefficient": 900, "exponent": -0.1}}});
    let mut s = bar(Some("20 + 2 * x"), json!({"type": "static"}), fatigue);
    s.execute("solve.static", &json!({})).unwrap();
    let refused = s
        .execute(
            "model.fatigue.set",
            &json!({"step": "Pull", "loading": {"type": "constant_amplitude", "max": 1, "min": -1}, "measure": "signed_von_mises", "mean_stress": "none"}),
        )
        .and_then(|_| s.execute("results.fatigue", &json!({"step": "Pull"})));
    let e = refused.unwrap_err().to_string();
    assert!(e.contains("`Steel`") && e.contains("yield strength"), "{e}");
}
