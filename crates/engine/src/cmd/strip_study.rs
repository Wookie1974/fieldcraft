//! Fork-only study: the strip that joins a stepped plate's two sheets (#2282) against a fine
//! solid model of the same part. Run with `cargo test -p fieldcraft-engine --lib strip_study --
//! --ignored --nocapture`; prints one `STRIP {json}` line per case and mesh.
//!
//! A cantilever 200 × 100 mm, 4 mm thick for x < 100 and `thick` beyond, held at x = 0 and
//! pushed down by 100 N over its end at x = 200; steel. The faces are flush underneath, or the
//! thinner wall is centred on the thicker. Read: the end's mean deflection, σxx on the bottom and
//! top faces at y = 50 at distances from the step, and the first natural frequency.

use serde_json::{Value, json};

use crate::Session;

const LENGTH: f64 = 200.0;
const WIDTH: f64 = 100.0;
const THIN: f64 = 4.0;
const LOAD: f64 = 100.0;
/// Distances from the step (mm), on the thin side (negative) and the thick side.
const STATIONS: [f64; 12] = [-40.0, -20.0, -10.0, -6.0, -4.0, -2.0, 2.0, 4.0, 6.0, 10.0, 20.0, 40.0];

/// The part: thickness `thick` beyond the step, the thin wall flush underneath or centred.
fn part(thick: f64, centred: bool) -> (crate::tests::TempDir, Session) {
    let lift = if centred { 0.5 * (thick - THIN) } else { 0.0 };
    crate::cmd::datum::tests::scripted(json!([
        {"command": "solid.box", "params": {"corner": [100, 0, 0], "length": 100, "width": WIDTH, "height": thick, "body_name": "Part"}},
        {"command": "solid.box", "params": {"corner": [0, 0, lift], "length": 100, "width": WIDTH, "height": THIN, "operation": "join", "targets": ["Part"]}}
    ]))
}

/// Nodes of the model at x (mm).
fn at_x(s: &Session, x: f64) -> Vec<u32> {
    s.model.nodes().iter().filter(|(_, n)| (n.xyz[0] * 1000.0 - x).abs() < 1e-6).map(|(l, _)| *l).collect()
}

/// Support, load, static and frequency steps, solved: (mean end deflection mm, first frequency Hz).
fn solve(s: &mut Session, sections: &[Value]) -> (f64, f64) {
    let (root, tip) = (at_x(s, 0.0), at_x(s, LENGTH));
    assert!(!root.is_empty() && !tip.is_empty());
    s.execute(
        "model.material.create",
        &json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}, "density": 7.85e-9}),
    )
    .unwrap();
    for c in sections {
        s.execute(c["command"].as_str().unwrap(), &c["params"]).unwrap();
    }
    s.execute("model.set.create", &json!({"name": "root", "nodes": root})).unwrap();
    s.execute("model.set.create", &json!({"name": "tip", "nodes": tip.clone()})).unwrap();
    s.execute("model.boundary_condition.create", &json!({"name": "Fix", "type": "fixed", "target": {"set": "root"}})).unwrap();
    s.execute("model.load.create", &json!({"name": "P", "type": "force", "target": {"set": "tip"}, "vector": [0.0, 0.0, -LOAD]})).unwrap();
    s.execute("model.step.create", &json!({"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": ["Fix"], "loads": ["P"]}))
        .unwrap();
    s.execute(
        "model.step.create",
        &json!({"name": "Modes", "procedure": {"type": "frequency", "modes": 1}, "boundary_conditions": ["Fix"], "loads": []}),
    )
    .unwrap();
    s.execute("solve.static", &json!({"step": "Load", "max_factor_entries": 1_200_000_000u64})).unwrap();
    let f = s.execute("solve.frequency", &json!({"step": "Modes", "max_factor_entries": 1_200_000_000u64})).unwrap();
    let freq = f["modes"][0]["frequency"].as_f64().unwrap_or(f64::NAN);
    let (result, _) = s.latest_result("Load").unwrap();
    let crate::results::Kind::Static(r) = result.kind() else { panic!("not static") };
    let mut sum = 0.0;
    for t in &tip {
        let i = r.nodes.binary_search(t).unwrap();
        sum += r.displacement[i][2];
    }
    // Metres to mm.
    (-sum / tip.len() as f64 * 1000.0, freq)
}

/// σxx (MPa) on the solid's bottom and top faces at the stations.
fn solid_stresses(s: &mut Session, thick: f64, centred: bool) -> Vec<(f64, f64, f64)> {
    let lift = if centred { 0.5 * (thick - THIN) } else { 0.0 };
    STATIONS
        .iter()
        .map(|&d| {
            let x = 100.0 + d;
            let (lo, hi) = if d < 0.0 { (lift, lift + THIN) } else { (0.0, thick) };
            let e = 1e-6;
            let r = s
                .execute(
                    "results.path",
                    &json!({"step": "Load", "field": "stress_xx", "points": [[x, 50.0, lo + e], [x, 50.0, hi - e]], "samples": 2}),
                )
                .unwrap();
            let v = r["values"].as_array().unwrap();
            (d, v[0].as_f64().unwrap_or(f64::NAN), v[1].as_f64().unwrap_or(f64::NAN))
        })
        .collect()
}

/// σxx (MPa) on the shell's bottom and top faces at the stations: the element whose centre is
/// nearest (x, 50), its corner values averaged.
fn shell_stresses(s: &Session) -> Vec<(f64, f64, f64)> {
    let (result, _) = s.latest_result("Load").unwrap();
    let crate::results::Kind::Static(r) = result.kind() else { panic!("not static") };
    let centre = |label: u32| -> [f64; 3] {
        let e = s.model.element(label).unwrap();
        let n = e.kind.corner_count();
        let mut c = [0.0; 3];
        for v in &e.nodes[..n] {
            let p = s.model.node(*v).unwrap().xyz;
            for k in 0..3 {
                c[k] += p[k] * 1000.0 / n as f64;
            }
        }
        c
    };
    STATIONS
        .iter()
        .map(|&d| {
            let x = 100.0 + d;
            let best = r
                .shells
                .iter()
                .filter(|sh| {
                    let c = centre(sh.label);
                    // Not the strip: in-plane elements only.
                    sh.stress.axes[2][2].abs() > 0.9 && (c[0] - 100.0).signum() == d.signum()
                })
                .min_by(|a, b| {
                    let (ca, cb) = (centre(a.label), centre(b.label));
                    let da = (ca[0] - x).powi(2) + (ca[1] - 50.0).powi(2);
                    let db = (cb[0] - x).powi(2) + (cb[1] - 50.0).powi(2);
                    da.total_cmp(&db)
                })
                .unwrap();
            let mean = |v: &[[f64; 6]]| v.iter().map(|t| t[0]).sum::<f64>() / v.len() as f64;
            let (b, t) = (mean(&best.stress.bottom), mean(&best.stress.top));
            // Bottom is the −e₃ side: the low face when e₃ points up. Pa to MPa.
            let (lo, hi) = if best.stress.axes[2][2] > 0.0 { (b, t) } else { (t, b) };
            (centre(best.label)[0] - 100.0, lo / 1e6, hi / 1e6)
        })
        .collect()
}

#[test]
#[ignore = "fork-only strip study"]
fn strip_study() {
    let sizes: Vec<f64> = std::env::var("FC_SOLID_SIZES").ok().map_or(vec![2.0], |v| v.split(',').map(|x| x.parse().unwrap()).collect());
    let shell_sizes: Vec<f64> = std::env::var("FC_SHELL_SIZES").ok().map_or(vec![4.0, 2.0], |v| v.split(',').map(|x| x.parse().unwrap()).collect());
    let cases: Vec<(f64, bool)> = std::env::var("FC_CASES").ok().map_or(vec![(6.0, false), (12.0, false), (6.0, true), (12.0, true)], |v| {
        v.split(',').map(|c| (c.trim_end_matches('c').parse().unwrap(), c.ends_with('c'))).collect()
    });
    for (thick, centred) in cases {
        for &size in &sizes {
            let (_d, mut s) = part(thick, centred);
            s.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).unwrap();
            let m = s.execute("mesh.cells", &json!({"default": "auto", "size": size, "order": 2})).unwrap();
            let sections = [
                json!({"command": "model.set.create", "params": {"name": "all", "geometry": [{"body": "Part"}]}}),
                json!({"command": "model.section.create", "params": {"name": "Solid", "set": "all", "material": "Steel", "kind": {"type": "solid"}}}),
            ];
            let started = std::time::Instant::now();
            let (tip, freq) = solve(&mut s, &sections);
            let stress = solid_stresses(&mut s, thick, centred);
            println!(
                "STRIP {}",
                json!({"model": "solid", "thick": thick, "centred": centred, "size": size, "elements": m["elements"], "kinds": m["cells"].as_array().map(|c| c.iter().map(|x| x["kind"].clone()).collect::<Vec<_>>()), "tip": tip, "f1": freq, "stress": stress, "seconds": started.elapsed().as_secs_f64()})
            );
        }
        for &size in &shell_sizes {
            let (_d, mut s) = part(thick, centred);
            s.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).unwrap();
            s.execute("geometry.midsurface", &json!({"name": "Mid", "body": "Part"})).unwrap();
            let m = s.execute("mesh.shell", &json!({"kind": "quad4", "size": size, "body": "Part/Mid"})).unwrap();
            let (tip, freq) = solve(&mut s, &[json!({"command": "model.section.midsurface", "params": {}})]);
            let stress = shell_stresses(&s);
            println!(
                "STRIP {}",
                json!({"model": "shell", "thick": thick, "centred": centred, "size": size, "elements": m["elements"], "steps": m["steps"], "warnings": m["warnings"], "tip": tip, "f1": freq, "stress": stress})
            );
        }
    }
}
