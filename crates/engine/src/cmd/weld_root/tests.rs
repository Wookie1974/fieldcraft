//! `results.weld.root` against equilibrium: a strip in tension, bent by an end load, and sheared
//! along the weld.

use serde_json::{Value, json};

use crate::Session;

const L: f64 = 100.0;
const T: f64 = 10.0;
const B: f64 = 20.0;
/// Newtons.
const F: f64 = 2000.0;

/// A strip 100 × 20 × 10 mm fixed at x = 0 (the joint) and loaded at its end along X, Y or Z:
/// steps `Pull`, `Side` and `Bend`.
fn strip() -> Session {
    let mut s = Session::default();
    let corners: Vec<[f64; 3]> = [0.0, T].iter().flat_map(|z| [[0.0, 0.0, *z], [L, 0.0, *z], [L, B, *z], [0.0, B, *z]]).collect();
    let mut script = vec![
        json!({"command": "model.units", "params": {"system": "mm-t-s-N-MPa"}}),
        json!({"command": "mesh.block", "params": {"body": "P", "kind": "hex20", "corners": corners, "divisions": [20, 4, 2], "faces": {"6": "joint", "4": "end"}}}),
        json!({"command": "model.set.create", "params": {"name": "all", "geometry": [{"body": "P"}]}}),
        json!({"command": "model.set.create", "params": {"name": "joint", "geometry": [{"body": "P", "face": "joint"}]}}),
        json!({"command": "model.set.create", "params": {"name": "end", "geometry": [{"body": "P", "face": "end"}]}}),
        json!({"command": "model.material.create", "params": {"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.0}}}),
        json!({"command": "model.section.create", "params": {"name": "s", "set": "all", "material": "Steel", "kind": {"type": "solid"}}}),
        json!({"command": "model.boundary_condition.create", "params": {"name": "b", "type": "fixed", "target": {"set": "joint"}}}),
    ];
    for (name, vector) in [("Pull", [F, 0.0, 0.0]), ("Side", [0.0, F, 0.0]), ("Bend", [0.0, 0.0, F])] {
        script.push(json!({"command": "model.load.create", "params": {"name": name, "type": "force", "target": {"set": "end"}, "vector": vector}}));
        script.push(json!({"command": "model.step.create", "params": {"name": name, "procedure": {"type": "static"}, "boundary_conditions": ["b"], "loads": [name]}}));
        script.push(json!({"command": "solve.static", "params": {"step": name}}));
    }
    s.run_script(&json!(script)).unwrap();
    s
}

fn params(range: Value) -> Value {
    json!({"first": [15, 0, 0], "second": [15, 0, T], "joint": [0, 7, 3], "run": [0, B, 0], "stations": 21, "throat": 4,
        "range": range, "class": {"range_at_2e6": 36, "slope": 3, "source": "test"}, "cycles": 1e5})
}

fn close(v: &Value, expected: f64, tolerance: f64) {
    let v = v.as_f64().unwrap();
    assert!((v - expected).abs() <= tolerance * expected.abs(), "{v} {expected}");
}

/// The mean of a value over the stations (trapezoidal), which equilibrium fixes.
fn mean(r: &Value, key: &str) -> f64 {
    let v: Vec<f64> = r["stations"].as_array().unwrap().iter().map(|x| x[key].as_f64().unwrap()).collect();
    (v.iter().sum::<f64>() - 0.5 * (v[0] + v[v.len() - 1])) / (v.len() - 1) as f64
}

/// F/(2 a B) in both welds (the clamped end still shows by 1e-4 at this distance), the life from the class, and the range between two steps.
#[test]
fn a_strip_in_tension_shares_its_force_over_both_welds() {
    let mut s = strip();
    let r = s.execute("results.weld.root", &params(json!({"to": "Pull"}))).unwrap();
    let stress = F / (2.0 * 4.0 * B);
    close(&r["worst"]["stress_range"]["first"], stress, 2e-4);
    close(&r["worst"]["stress_range"]["second"], stress, 2e-4);
    close(&r["worst"]["normal"], F / B, 2e-4);
    let life = 2e6 * (36.0 / stress).powi(3);
    close(&r["worst"]["life"], life, 6e-4);
    close(&r["worst"]["damage"], 1e5 / life, 6e-4);
    close(&r["worst"]["use"], stress / 36.0, 2e-4);
    assert_eq!(r["warnings"], json!([]));
    // Pushed along the weld there is no stress across its throats but the bending's; the shear is said to be left out.
    let side = s.execute("results.weld.root", &params(json!({"to": "Side"}))).unwrap();
    assert!(side["warnings"].to_string().contains("the shear along the weld has a range of up to"), "{side}");
    let none = s.execute("results.weld.root", &params(json!({"from": "Pull", "to": "Pull"}))).unwrap();
    assert_eq!(none["worst"]["life"], "infinite");
    let turned = s.execute("results.weld.root", &params(json!({"from": "Bend", "to": "Pull"}))).unwrap();
    close(&turned["worst"]["normal"], F / B, 2e-4);
    assert!(turned["worst"]["moment"].as_f64().unwrap().abs() > 1.0);
}

/// An end load F bends the strip: at the joint M = F L, whatever the distance it is read at, and
/// the welds carry the couple. Along the weld, L = F.
#[test]
fn bending_is_taken_on_to_the_joint() {
    let mut s = strip();
    for x in [10.0, 15.0, 30.0] {
        let mut p = params(json!({"to": "Bend"}));
        (p["first"][0], p["second"][0]) = (json!(x), json!(x));
        let r = s.execute("results.weld.root", &p).unwrap();
        // F at the end pushes towards the second side, which it puts in compression.
        assert!((mean(&r, "moment") * B + F * L).abs() < 5e-3 * F * L, "{x}: {}", mean(&r, "moment"));
        assert!((mean(&r, "through") * B + F).abs() < 0.02 * F, "{x}: {}", mean(&r, "through"));
        let apart = T + 4.0 / 2f64.sqrt();
        close(&r["worst"]["stress_range"]["first"], F * L / B / apart / 4.0, 0.02);
    }
    let r = s.execute("results.weld.root", &params(json!({"to": "Side"}))).unwrap();
    assert!((mean(&r, "along").abs() * B - F).abs() < 0.01 * F, "{}", mean(&r, "along"));
}

/// The two sides may be named either way, and the units follow the display system.
#[test]
fn the_sides_are_named_by_the_line() {
    let mut s = strip();
    let r = s.execute("results.weld.root", &params(json!({"to": "Bend"}))).unwrap();
    let mut p = params(json!({"to": "Bend"}));
    (p["first"], p["second"]) = (p["second"].clone(), p["first"].clone());
    let turned = s.execute("results.weld.root", &p).unwrap();
    close(&turned["worst"]["stress_range"]["first"], r["worst"]["stress_range"]["second"].as_f64().unwrap(), 1e-9);
    assert_eq!(r["units"]["force_per_length"], "N/mm");
    assert_eq!((r["thickness"].as_f64().unwrap(), r["distance"].as_f64().unwrap()), (10.0, 15.0));
}

#[test]
fn hostile_input_is_refused() {
    let mut s = strip();
    for (key, value) in [
        ("joint", json!([15, 0, 5])),
        ("throat", json!(0)),
        ("throat", json!(-3)),
        ("run", json!([0, 0, 5])),
        ("second", json!([15, 0, 0])),
        ("second", json!([15, 0, 40])),
        ("run", json!([0, 90, 0])),
        ("stations", json!(1)),
        ("stations", json!(5000)),
        ("range", json!({"to": "Nothing"})),
        ("range", json!({})),
        ("class", json!({"range_at_2e6": 0, "slope": 3, "source": "x"})),
        ("class", json!({"range_at_2e6": 36, "slope": -1, "source": "x"})),
        ("class", json!({"range_at_2e6": 36, "slope": 3, "source": " "})),
        ("cycles", json!(0)),
    ] {
        let mut p = params(json!({"to": "Pull"}));
        p[key] = value.clone();
        assert!(s.execute("results.weld.root", &p).is_err(), "{key} {value}");
    }
}
