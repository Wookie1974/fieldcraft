use serde_json::{Value, json};
use std::sync::Arc;

use super::*;

const YOUNG: f64 = 200_000.0;

/// A block `size` (mm) in `divisions` of `kind`, steel (E 200 GPa, ν 0.3), its faces named x0, x1,
/// y0, y1, z0, z1 and a set on each.
fn block(kind: &str, size: [f64; 3], divisions: [u32; 3]) -> Session {
    let [x, y, z] = size;
    let mut s = Session::default();
    let mut script = vec![
        json!({"command": "model.units", "params": {"system": "mm-t-s-N-MPa"}}),
        json!({"command": "mesh.block", "params": {"body": "Bar", "kind": kind, "divisions": divisions,
            "corners": [[0, 0, 0], [x, 0, 0], [x, y, 0], [0, y, 0], [0, 0, z], [x, 0, z], [x, y, z], [0, y, z]],
            "faces": {"1": "z0", "2": "z1", "3": "y0", "4": "x1", "5": "y1", "6": "x0"}}}),
        json!({"command": "model.set.create", "params": {"name": "all", "geometry": [{"body": "Bar"}]}}),
        json!({"command": "model.material.create", "params": {"name": "Steel", "elastic": {"type": "isotropic", "young": YOUNG, "poisson": 0.3}}}),
        json!({"command": "model.section.create", "params": {"name": "S", "set": "all", "material": "Steel", "kind": {"type": "solid"}}}),
    ];
    script.extend(
        ["x0", "x1", "y0", "y1", "z0", "z1"]
            .map(|f| json!({"command": "model.set.create", "params": {"name": f, "geometry": [{"body": "Bar", "face": f}]}})),
    );
    s.run_script(&Value::Array(script)).unwrap();
    s
}

/// The 100 × 20 × 10 mm bar pulled along x with 100 MPa and free to contract: εₓ = 5e-4,
/// ε_y = ε_z = −1.5e-4 everywhere.
pub(crate) fn pulled(kind: &str, divisions: [u32; 3]) -> Session {
    let mut s = block(kind, [100.0, 20.0, 10.0], divisions);
    s.run_script(&json!([
        {"command": "model.boundary_condition.create", "params": {"name": "bx", "type": "symmetry", "target": {"set": "x0"}, "plane": "x"}},
        {"command": "model.boundary_condition.create", "params": {"name": "by", "type": "symmetry", "target": {"set": "y0"}, "plane": "y"}},
        {"command": "model.boundary_condition.create", "params": {"name": "bz", "type": "symmetry", "target": {"set": "z0"}, "plane": "z"}},
        {"command": "model.load.create", "params": {"name": "Pull", "type": "pressure", "set": "x1", "magnitude": -100}},
        {"command": "model.step.create", "params": {"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": ["bx", "by", "bz"], "loads": ["Pull"]}},
        {"command": "solve.static", "params": {"step": "Load"}},
    ]))
    .unwrap();
    s
}

pub(crate) fn glue(s: &mut Session, p: Value) -> Value {
    s.execute("model.strain_gauge.create", &p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

fn readings(s: &mut Session) -> Vec<Value> {
    s.execute("results.gauges", &json!({})).unwrap()["gauges"].as_array().unwrap().clone()
}

/// `s`'s result with the displacement `u` (m) at every point (m) instead of its own.
fn displaced(s: &Session, u: impl Fn([f64; 3]) -> [f64; 3]) -> StepResult {
    let result: Arc<StepResult> = s.result("Load").unwrap().clone();
    let StepResult::Implicit(fieldcraft_solver::StepResult::Static(r)) = result.as_ref() else { panic!("a static result") };
    let mut r = r.clone();
    for (label, v) in r.nodes.iter().zip(&mut r.displacement) {
        *v = u(s.model.node(*label).unwrap().xyz);
    }
    StepResult::Implicit(fieldcraft_solver::StepResult::Static(r))
}

fn gauge_of(s: &Session, name: &str) -> (StrainGauge, Placed) {
    let g = s.model.strain_gauge(name).unwrap().clone();
    let at = place(s, &g).unwrap();
    (g, at)
}

/// F/(E A) along the bar, −ν F/(E A) across it, their mean at 45°, on every solid element, coarse and
/// fine, wherever the grid lies on the mesh.
#[test]
fn a_pulled_bar_reads_its_strain_along_across_and_between() {
    for (kind, divisions) in [("hex8", [7, 3, 2]), ("hex20", [3, 1, 1]), ("hex20", [16, 5, 2]), ("tet4", [6, 3, 2]), ("tet10", [4, 2, 1])] {
        let mut s = pulled(kind, divisions);
        for (name, direction) in [("Along", json!([1, 0, 0])), ("Across", json!([0, 5, 0])), ("Between", json!([1, 1, 0]))] {
            glue(&mut s, json!({"name": name, "surface": "z1", "at": [41.3, 9.1, 10], "direction": direction, "length": 6, "width": 3}));
        }
        let r = readings(&mut s);
        for (row, want) in r.iter().zip([-1.5e-4, 5e-4, 1.75e-4]) {
            let e = row["strain"].as_f64().unwrap_or_else(|| panic!("{kind}: {row}"));
            assert!((e - want).abs() < 1e-9 * 5e-4 + 1e-13, "{kind} {divisions:?} {}: {e} vs {want}", row["gauge"]);
            assert!((row["microstrain"].as_f64().unwrap() - 1e6 * e).abs() < 1e-9);
        }
    }
}

/// A rosette turned by 30° from the bar's axis finds the principal strains and, 30° back, their
/// direction, whatever the angles of its grids; two grids do not.
#[test]
fn a_rosette_finds_the_principal_strains_for_any_rotation() {
    let mut s = pulled("hex20", [5, 2, 1]);
    for turn in [0.0f64, 30.0, -75.0, 90.0] {
        let d = [turn.to_radians().cos(), turn.to_radians().sin(), 0.0];
        for (name, angles) in [("Rect", json!([0, 45, 90])), ("Delta", json!([0, 60, 120])), ("Four", json!([-20, 10, 55, 100]))] {
            glue(&mut s, json!({"name": name, "surface": "z1", "at": [50, 10, 10], "direction": d, "length": 4, "width": 2, "rosette": angles}));
        }
        for row in readings(&mut s) {
            let p = &row["principal"];
            assert!((p["max"].as_f64().unwrap() - 5e-4).abs() < 1e-12 && (p["min"].as_f64().unwrap() + 1.5e-4).abs() < 1e-12, "{row}");
            // The axis of the bar, seen from the gauge; an axis is the same half a turn on.
            let off = (p["angle"].as_f64().unwrap() + turn).rem_euclid(180.0);
            assert!(off.min(180.0 - off) < 1e-6, "{turn}°: {row}");
        }
        for name in ["Rect", "Delta", "Four"] {
            s.execute("model.strain_gauge.delete", &json!({"name": name})).unwrap();
        }
    }
    glue(&mut s, json!({"name": "Tee", "surface": "z1", "at": [50, 10, 10], "direction": [1, 0, 0], "length": 4, "width": 2, "rosette": [0, 90]}));
    glue(
        &mut s,
        json!({"name": "Same", "surface": "z1", "at": [50, 10, 10], "direction": [1, 0, 0], "length": 4, "width": 2, "rosette": [0, 180, 90]}),
    );
    for row in readings(&mut s) {
        assert!(row["principal"].is_null() && row["grids"].as_array().is_some_and(|g| g.len() >= 2), "{row}");
    }
}

/// On a strain that is not linear a gauge reads the mean over its grid: for u = c x³ from 40 to 60 mm
/// that is c (60³ − 40³)/20 = 7600 c, where the centre has 3 c 50² = 7500 c. Across the width, u = c x y²
/// over 6 to 14 mm gives the mean of y², 105.33, not 10² = 100.
#[test]
fn a_gauge_reads_the_mean_over_its_grid() {
    let mut s = pulled("hex20", [20, 5, 1]);
    glue(&mut s, json!({"name": "G", "surface": "z1", "at": [50, 10, 10], "direction": [1, 0, 0], "length": 20, "width": 8}));
    let (g, at) = gauge_of(&s, "G");
    // In metres: c = 1 per mm² is 1e6 per m².
    let cubic = displaced(&s, |x| [1e6 * x[0].powi(3) * 1e-9, 0.0, 0.0]);
    let e = read(&s, &cubic, &g, &at, Pick::default()).unwrap().strains[0];
    assert!((e / 7600e-9 - 1.0).abs() < 1e-9, "{e}");
    let across = displaced(&s, |x| [1e6 * x[0] * x[1] * x[1] * 1e-9, 0.0, 0.0]);
    let e = read(&s, &across, &g, &at, Pick::default()).unwrap().strains[0];
    let want = (14f64.powi(3) - 6f64.powi(3)) / (3.0 * 8.0) * 1e-9;
    assert!((e / want - 1.0).abs() < 1e-9, "{e} vs {want}");
}

/// A cantilever 100 × 10 × 10 mm with 100 N across its end: ε = P (L − x) (h/2) / (E I) on its top.
#[test]
fn a_bent_beam_reads_the_beam_formula() {
    let mut s = block("hex20", [100.0, 10.0, 10.0], [20, 2, 2]);
    s.run_script(&json!([
        {"command": "model.boundary_condition.create", "params": {"name": "Root", "type": "fixed", "target": {"set": "x0"}}},
        {"command": "model.load.create", "params": {"name": "Push", "type": "force", "target": {"set": "x1"}, "vector": [0, 0, -100]}},
        {"command": "model.step.create", "params": {"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": ["Root"], "loads": ["Push"]}},
        {"command": "solve.static", "params": {"step": "Load"}},
    ]))
    .unwrap();
    for (name, set, z) in [("Top", "z1", 10), ("Under", "z0", 0)] {
        glue(&mut s, json!({"name": name, "surface": set, "at": [50, 5, z], "direction": [1, 0, 0], "length": 5, "width": 3}));
    }
    let want = 100.0 * 50.0 * 5.0 / (YOUNG * 10f64.powi(4) / 12.0);
    let r = readings(&mut s);
    for (row, sign) in r.iter().zip([1.0, -1.0]) {
        let e = row["strain"].as_f64().unwrap();
        assert!((e - sign * want).abs() < 5e-3 * want, "{e} vs {want}: {row}");
    }
}

/// A hoop gauge on the outside of a tube under inner pressure, its direction given in the tube's
/// cylindrical axes: ε_θ = u_r(b)/b = 2 (1 − ν²) p a² / (E (b² − a²)) in plane strain, at any
/// angle, on a grid long enough to bend with the surface.
#[test]
fn a_hoop_gauge_bends_with_the_tube() {
    let mut s = crate::results::axes::tests::tube([4, 6]);
    s.execute("model.set.create", &json!({"name": "outside", "geometry": [{"body": "Tube", "face": "out"}]})).unwrap();
    for (name, degrees, length) in [("Short", 45.0f64, 3.0), ("Long", 37.0, 30.0)] {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let r = glue(
            &mut s,
            json!({"name": name, "surface": "outside", "at": [40.0 * cos, 40.0 * sin, 5], "direction": [0, 1, 0], "axes": "Bore", "length": length, "width": 4}),
        );
        assert!(r["warnings"].is_null() && r["placed"]["distance"].as_f64().unwrap() < 0.01, "{r}");
    }
    let want = 2.0 * (1.0 - 0.09) * 10.0 * 400.0 / (210_000.0 * 1200.0);
    for row in readings(&mut s) {
        let e = row["strain"].as_f64().unwrap_or_else(|| panic!("{row}"));
        assert!((e / want - 1.0).abs() < 2e-3, "{e} vs {want}: {row}");
    }
}

/// In a step with large deformation, turning the part by 30° reads nothing and stretching it by a
/// tenth reads a tenth; the same turn in a linear step is what linear theory makes of it.
#[test]
fn turning_reads_no_strain_when_deformation_is_large() {
    let mut s = pulled("hex8", [10, 2, 1]);
    glue(&mut s, json!({"name": "G", "surface": "z1", "at": [50, 10, 10], "direction": [1, 1, 0], "length": 8, "width": 4}));
    let (g, at) = gauge_of(&s, "G");
    let (sin, cos) = 30f64.to_radians().sin_cos();
    let turned = |k: f64| {
        move |x: [f64; 3]| {
            let y = x.map(|c| k * c);
            [cos * y[0] - sin * y[1] - x[0], sin * y[0] + cos * y[1] - x[1], y[2] - x[2]]
        }
    };
    let e = read(&s, &displaced(&s, turned(1.0)), &g, &at, Pick::default()).unwrap().strains[0];
    assert!((e - (cos - 1.0)).abs() < 1e-12, "linear: {e}");
    let (turn, stretch) = (displaced(&s, turned(1.0)), displaced(&s, turned(1.1)));
    s.execute("model.step.edit", &json!({"name": "Load", "procedure": {"type": "nonlinear_static"}})).unwrap();
    assert!(read(&s, &turn, &g, &at, Pick::default()).unwrap().strains[0].abs() < 1e-12);
    assert!((read(&s, &stretch, &g, &at, Pick::default()).unwrap().strains[0] - 0.1).abs() < 1e-12);
}

/// Where a gauge cannot sit it reads nothing and says why; the others still read.
#[test]
fn a_gauge_that_does_not_sit_on_its_surface_is_refused_by_name() {
    let mut s = pulled("hex8", [10, 4, 2]);
    let g = |name: &str, at: [f64; 3], direction: [f64; 3], length: f64| json!({"name": name, "surface": "z1", "at": at, "direction": direction, "length": length, "width": 2});
    for (p, says) in [
        (g("Beside", [120.0, 10.0, 10.0], [1.0, 0.0, 0.0], 5.0), "beside the surface"),
        (g("Far", [50.0, 10.0, 14.0], [1.0, 0.0, 0.0], 5.0), "farther than half its length"),
        (g("Edge", [99.0, 10.0, 10.0], [1.0, 0.0, 0.0], 5.0), "hangs over the edge"),
        (g("Normal", [50.0, 10.0, 10.0], [0.0, 0.0, 1.0], 5.0), "along the surface's normal"),
    ] {
        let name = p["name"].as_str().unwrap().to_string();
        glue(&mut s, p);
        let row = readings(&mut s).into_iter().find(|r| r["gauge"] == name.as_str()).unwrap();
        assert!(row["strain"].is_null() && row["reason"].as_str().is_some_and(|r| r.contains(says)), "{row}");
    }
    glue(&mut s, g("Good", [50.0, 10.0, 11.0], [1.0, 0.0, 0.3], 5.0));
    let row = readings(&mut s).into_iter().find(|r| r["gauge"] == "Good").unwrap();
    assert!((row["strain"].as_f64().unwrap() - 5e-4).abs() < 1e-12 && row["direction"] == json!([1.0, 0.0, 0.0]), "{row}");
    assert!((row["distance"].as_f64().unwrap() - 1.0).abs() < 1e-9, "{row}");
}

/// The same gauge on another mesh of the part reads there; a stale result is refused.
#[test]
fn a_gauge_follows_the_mesh_and_refuses_a_stale_result() {
    let p = json!({"name": "G", "surface": "z1", "at": [33.3, 7.7, 10], "direction": [1, 0, 0], "length": 7, "width": 3});
    let mut a = pulled("hex8", [9, 4, 2]);
    glue(&mut a, p);
    let mut b = pulled("tet10", [5, 2, 1]);
    b.model.add_strain_gauge("G", a.model.strain_gauge("G").unwrap().clone()).unwrap();
    // Gluing a gauge after the solve keeps the result.
    let (x, y) = (readings(&mut a)[0]["strain"].as_f64().unwrap(), readings(&mut b)[0]["strain"].as_f64().unwrap());
    assert!((x - 5e-4).abs() < 1e-12 && (y - 5e-4).abs() < 1e-12, "{x} {y}");
    // What the edit form shows gives the gauge back.
    let g = StrainGauge { rosette: [0.0, 45.0, 90.0, -120.0].map(f64::to_radians).to_vec(), ..a.model.strain_gauge("G").unwrap().clone() };
    a.model.replace_strain_gauge("G", g.clone()).unwrap();
    let p = crate::cmd::strain_gauge_edit_params("G", &g);
    assert_eq!(p["rosette"][1], 45.0);
    let shown = crate::units::shown_params("model.strain_gauge.edit", &p, a.units()).unwrap();
    assert_eq!((&shown["length"], &shown["rosette"][3]), (&json!(7.0), &json!(-120.0)));
    a.execute("model.strain_gauge.edit", &shown).unwrap();
    assert_eq!(a.model.strain_gauge("G"), Some(&g));
    a.execute("model.load.edit", &json!({"name": "Pull", "type": "pressure", "set": "x1", "magnitude": -50})).unwrap();
    assert!(a.execute("results.gauges", &json!({})).unwrap_err().to_string().contains("stale"));
}

#[test]
fn hostile_params_never_panic() {
    let mut s = pulled("hex8", [4, 2, 1]);
    let good = json!({"name": "G", "surface": "z1", "at": [50, 10, 10], "direction": [1, 0, 0], "length": 5, "width": 2});
    for (key, bad) in [
        ("name", json!("1G")),
        ("surface", json!("nope")),
        ("at", json!([1, 2])),
        ("at", json!([1e300, 0, 0])),
        ("direction", json!([0, 0, 0])),
        ("axes", json!("nope")),
        ("length", json!(0)),
        ("length", json!(-1)),
        ("width", json!("1 MPa")),
        ("rosette", json!([0, 1, 2, 3, 4, 5, 6])),
        ("rosette", json!(["a"])),
        ("rosette", json!([1e9])),
    ] {
        let mut p = good.clone();
        p[key] = bad;
        assert!(s.execute("model.strain_gauge.create", &p).is_err(), "{p}");
    }
    assert!(s.model.strain_gauges().is_empty());
    glue(&mut s, good.clone());
    // Larger than the part, and tiny.
    for (name, size) in [("Huge", 1e6), ("Tiny", 1e-9)] {
        let mut p = good.clone();
        (p["name"], p["length"], p["width"]) = (json!(name), json!(size), json!(size));
        glue(&mut s, p);
    }
    let r = readings(&mut s);
    assert!(r.iter().find(|r| r["gauge"] == "Huge").unwrap()["strain"].is_null(), "{r:?}");
    assert!(s.execute("results.gauges", &json!({"names": ["nope"]})).is_err());
    assert!(s.execute("results.gauges", &json!({"step": "nope"})).is_err());
    // A set without faces.
    s.execute("model.set.create", &json!({"name": "points", "nodes": [1, 2]})).unwrap();
    s.execute(
        "model.strain_gauge.edit",
        &json!({"name": "G", "surface": "points", "at": [0, 0, 0], "direction": [1, 0, 0], "length": 5, "width": 2}),
    )
    .unwrap();
    assert!(readings(&mut s).iter().find(|r| r["gauge"] == "G").unwrap()["reason"].as_str().unwrap().contains("no element faces"));
}
