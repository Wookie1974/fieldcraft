//! Hardening curves over the temperature through the commands, in the display units.

use fieldcraft_engine::Session;
use serde_json::json;

#[test]
fn a_heated_bar_takes_the_curve_between_the_two_given() {
    let mut s = Session::default();
    let curve = |y: f64| json!([{"strain": 0, "stress": y}, {"strain": 0.1, "stress": y + 100.0}]);
    for (command, params) in [
        (
            "mesh.block",
            json!({"body": "Bar", "kind": "hex8", "corners": [[0,0,0],[10,0,0],[10,10,0],[0,10,0],[0,0,10],[10,0,10],[10,10,10],[0,10,10]], "divisions": [1, 1, 1], "faces": {"6": "x0", "4": "x1", "3": "y0", "1": "z0"}}),
        ),
        ("model.set.create", json!({"name": "all", "geometry": [{"body": "Bar"}]})),
        ("model.set.create", json!({"name": "x0", "geometry": [{"body": "Bar", "face": "x0"}]})),
        ("model.set.create", json!({"name": "x1", "geometry": [{"body": "Bar", "face": "x1"}]})),
        ("model.set.create", json!({"name": "y0", "geometry": [{"body": "Bar", "face": "y0"}]})),
        ("model.set.create", json!({"name": "z0", "geometry": [{"body": "Bar", "face": "z0"}]})),
        (
            "model.material.create",
            json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 200000, "poisson": 0.3}, "thermal": {"conductivity": 50, "reference_temperature": 20},
            "plastic": {"type": "table", "points": curve(250.0)}, "temperature_dependent": {"hardening": [{"temperature": 20, "points": curve(250.0)}, {"temperature": 420, "points": curve(150.0)}]}}),
        ),
        ("model.section.create", json!({"name": "solid", "set": "all", "material": "Steel", "kind": {"type": "solid"}})),
        ("model.boundary_condition.create", json!({"name": "x", "type": "symmetry", "target": {"set": "x0"}, "plane": "x"})),
        ("model.boundary_condition.create", json!({"name": "y", "type": "symmetry", "target": {"set": "y0"}, "plane": "y"})),
        ("model.boundary_condition.create", json!({"name": "z", "type": "symmetry", "target": {"set": "z0"}, "plane": "z"})),
        (
            "model.boundary_condition.create",
            json!({"name": "pull", "type": "displacement", "target": {"set": "x1"}, "values": [0.2, null, null, null, null, null]}),
        ),
        ("model.load.create", json!({"name": "warm", "type": "temperature", "target": {"set": "all"}, "value": 220})),
        (
            "model.step.create",
            json!({"name": "Pull", "procedure": {"type": "nonlinear_static", "nonlinear_geometry": false}, "boundary_conditions": ["x", "y", "z", "pull"], "loads": ["warm"]}),
        ),
    ] {
        s.execute(command, &params).unwrap_or_else(|e| panic!("{command}: {e}"));
    }
    let m = s.model.material("Steel").unwrap().temperature_dependent.clone().unwrap();
    assert_eq!((m.hardening[1].temperature, m.hardening[1].points[0].stress), (693.15, 150e6));
    s.execute("solve.nonlinear", &json!({})).unwrap();
    let probe = s.execute("solve.probe", &json!({"step": "Pull", "at": [[10, 0, 0]]})).unwrap();
    // Half-way: 200 MPa and 1000 MPa of hardening, at 2 % strain: σ = 200 + E_t (0.02 − 200/E).
    let want = 200.0 + 200000.0 * 1000.0 / 201000.0 * (0.02 - 0.001);
    let got = probe["nodes"][0]["stress"][0].as_f64().unwrap();
    assert!((got - want).abs() < 1e-6 * want, "{got} vs {want}: {probe}");
}
