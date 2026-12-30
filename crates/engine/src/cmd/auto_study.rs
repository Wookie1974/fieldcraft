//! Auto Hex on assemblies (fork-only study, round 33): the job-post assembly (a post on a base
//! plate, from STEP), the welded lifting bracket rebuilt in SolidCraft, and the L bracket's
//! tied pieces against a fine tetrahedral mesh.

use serde_json::{Value, json};

use crate::Session;

/// A session with the census part `name` opened from STEP, and its element size.
fn open_part(name: &str) -> Option<(crate::tests::TempDir, Session, f64)> {
    let (_, _, script, size) = super::hex_census::parts().into_iter().find(|p| p.0 == name)?;
    let (_d, mut native) = super::datum::tests::scripted(Value::Array(script));
    let dir = crate::tests::TempDir::new();
    let path = dir.path().join("part.step");
    native.execute("geometry.export.step", &json!({"path": path.to_str().unwrap_or_default()})).ok()?;
    let mut s = Session::default();
    s.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).ok()?;
    s.execute("geometry.open", &json!({"path": path.to_str().unwrap_or_default()})).ok()?;
    Some((dir, s, size))
}

fn run(s: &mut Session, cmds: &[Value]) -> Vec<Value> {
    cmds.iter().map(|c| s.execute(c[0].as_str().unwrap_or_default(), &c[1]).unwrap_or_else(|e| panic!("{c}: {e}"))).collect()
}

/// The planar faces of every body on `x[axis] = at`, as set members (all bodies, or `only`).
fn plane_faces(s: &Session, axis: usize, at: f64, only: Option<&str>) -> Vec<Value> {
    let mut out = Vec::new();
    for b in s.design.as_ref().map(|d| d.bodies.as_slice()).unwrap_or(&[]) {
        if only.is_some_and(|o| b.name != o && !b.name.starts_with(&format!("{o}/"))) {
            continue;
        }
        for (f, surface) in b.faces().iter().zip(b.face_surfaces().unwrap_or_default()) {
            if let Some(fieldcraft_geometry::FaceSurface::Plane { normal, point }) = surface
                && normal[axis].abs() > 1.0 - 1e-9
                && (point[axis] - at).abs() < 1e-6
            {
                out.push(json!({"body": b.name, "face": f.name}));
            }
        }
    }
    out
}

fn path(s: &mut Session, step: &str, field: &str, a: [f64; 3], b: [f64; 3], n: usize) -> Vec<f64> {
    let r =
        s.execute("results.path", &json!({"step": step, "field": field, "points": [a, b], "samples": n + 1})).unwrap_or_else(|e| panic!("path: {e}"));
    r["values"].as_array().cloned().unwrap_or_default().iter().map(|v| v.as_f64().unwrap_or(f64::NAN)).collect()
}

/// The job-post assembly (FC_POST = its STEP): Auto Hex, joined, against the job's own numbers
/// (develop, Partitioned Mesh: outer-face σzz at z = 50, 100, 150, 200 of 41.25, 33.17, 25.04,
/// 16.91 MPa at 5 mm; top of the tube 0.3153 mm).
#[test]
#[ignore = "fork-only auto hex study"]
fn auto_hex_post() {
    let Ok(step) = std::env::var("FC_POST") else { return };
    let (e, f, zmod) = (210000.0, 2000.0, 12300.0);
    for size in [5.0] {
        let mut s = Session::default();
        run(
            &mut s,
            &[
                json!(["model.units", {"system": "mm-t-s-N-MPa"}]),
                json!(["geometry.open", {"path": step}]),
                json!(["geometry.check", {"size": 5}]),
                json!(["geometry.face.absorb", {"from_check": true}]),
            ],
        );
        let m = s.execute("mesh.hex.auto", &json!({"size": size, "order": 2})).unwrap();
        let floor = plane_faces(&s, 2, -15.0, Some("Plate"));
        run(
            &mut s,
            &[
                json!(["model.material.create", {"name": "S355", "elastic": {"type": "isotropic", "young": e, "poisson": 0.3}, "density": 7.85e-9}]),
                json!(["model.set.create", {"name": "all", "geometry": [{"body": "Plate"}, {"body": "Post"}, {"body": "Cap"}]}]),
                json!(["model.section.create", {"name": "steel", "set": "all", "material": "S355", "kind": {"type": "solid"}}]),
                json!(["model.set.create", {"name": "floor", "geometry": floor}]),
                json!(["model.set.create", {"name": "push", "geometry": [{"body": "Cap", "face": "F1:face:5"}]}]),
                json!(["model.boundary_condition.create", {"name": "Fix", "type": "fixed", "target": {"set": "floor"}}]),
                json!(["model.load.create", {"name": "F", "type": "force", "target": {"set": "push"}, "vector": [f, 0.0, 0.0]}]),
                json!(["model.step.create", {"name": "Push", "procedure": {"type": "static"}, "boundary_conditions": ["Fix"], "loads": ["F"]}]),
            ],
        );
        let check = s.execute("model.check", &json!({})).unwrap();
        s.execute("solve.static", &json!({"step": "Push", "max_factor_entries": 1200000000u64})).unwrap();
        let sz = path(&mut s, "Push", "stress_zz", [25.0, 0.0, 50.0], [25.0, 0.0, 200.0], 150);
        let ux = path(&mut s, "Push", "displacement_x", [-24.0, 24.9, 299.9], [24.0, 24.9, 299.9], 48);
        let ux: Vec<f64> = vec![ux.iter().sum::<f64>() / ux.len().max(1) as f64];
        let bodies: Vec<String> = m["bodies"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|b| format!("{}: {}", b["body"].as_str().unwrap_or(""), b["said"].as_str().unwrap_or("")))
            .collect();
        println!(
            "POST size {size}: {}\n  joins {}\n  warnings {}\n  check {}",
            bodies.join(" | "),
            m["joins"],
            m["warnings"],
            check.to_string().chars().take(400).collect::<String>()
        );
        for (i, z) in [50.0, 100.0, 150.0, 200.0].iter().enumerate() {
            let v = sz.get(i * 50).copied().unwrap_or(f64::NAN);
            let hand = f * (304.0 - z) / zmod;
            println!("  σzz at z {z}: {v:.2} MPa (job 41.25/33.17/25.04/16.91 order; hand {hand:.2})");
        }
        println!("  top moves {:.4} mm (job 0.3153)", ux.first().copied().unwrap_or(f64::NAN));
    }
}

/// The welded lifting bracket (job-bracket), rebuilt in SolidCraft as two bodies: the column
/// plate and the I-beam arm with its end stiffener, touching at x = 0. Service load 60 kN down
/// at the arm's end with the arm's weight: tip deflection against the job's hex20 blocks (1.174 at
/// 25 mm, 1.177 at 12.5 mm) and σxx on the top flange against M/W.
#[test]
#[ignore = "fork-only auto hex study"]
fn auto_hex_bracket() {
    let bx = |body: Option<&str>, c: [f64; 3], s: [f64; 3]| {
        let mut p = json!({"corner": c, "length": s[0], "width": s[1], "height": s[2]});
        match body {
            Some(b) => p["body_name"] = json!(b),
            None => {
                p["operation"] = json!("join");
                p["targets"] = json!(["Arm"]);
            }
        }
        json!({"command": "solid.box", "params": p})
    };
    let script = json!([
        bx(Some("Plate"), [-20.0, -100.0, -50.0], [20.0, 200.0, 400.0]),
        bx(Some("Arm"), [0.0, -75.0, 0.0], [1000.0, 150.0, 15.0]),
        bx(None, [0.0, -75.0, 285.0], [1000.0, 150.0, 15.0]),
        bx(None, [0.0, -5.0, 15.0], [1000.0, 10.0, 270.0]),
        bx(None, [990.0, -75.0, 15.0], [10.0, 150.0, 270.0]),
    ]);
    let (e, fv, l, h, b, tf, tw): (f64, f64, f64, f64, f64, f64, f64) = (210000.0, 60e3, 1000.0, 300.0, 150.0, 15.0, 10.0);
    let hw = h - 2.0 * tf;
    let iy = tw * hw.powi(3) / 12.0 + 2.0 * (b * tf.powi(3) / 12.0 + b * tf * ((h - tf) / 2.0).powi(2));
    let area = 2.0 * b * tf + hw * tw;
    let q = 7.85e-9 * area * 9810.0;
    for size in [25.0, 12.5] {
        let (_d, mut s) = super::datum::tests::scripted(script.clone());
        s.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).unwrap();
        let m = s.execute("mesh.hex.auto", &json!({"size": size, "order": 2})).unwrap();
        let (back, end) = (plane_faces(&s, 0, -20.0, Some("Plate")), plane_faces(&s, 0, 1000.0, Some("Arm")));
        run(
            &mut s,
            &[
                json!(["model.material.create", {"name": "S355", "elastic": {"type": "isotropic", "young": e, "poisson": 0.3}, "density": 7.85e-9}]),
                json!(["model.set.create", {"name": "steel", "geometry": [{"body": "Plate"}, {"body": "Arm"}]}]),
                json!(["model.set.create", {"name": "arm", "geometry": [{"body": "Arm"}]}]),
                json!(["model.section.create", {"name": "steel", "set": "steel", "material": "S355", "kind": {"type": "solid"}}]),
                json!(["model.set.create", {"name": "back", "geometry": back}]),
                json!(["model.set.create", {"name": "hoist", "geometry": end}]),
                json!(["model.boundary_condition.create", {"name": "column", "type": "fixed", "target": {"set": "back"}}]),
                json!(["model.load.create", {"name": "V", "type": "force", "target": {"set": "hoist"}, "vector": [0.0, 0.0, -fv]}]),
                json!(["model.load.create", {"name": "G", "type": "gravity", "acceleration": [0.0, 0.0, -9810.0], "set": "arm"}]),
                json!(["model.step.create", {"name": "Service", "procedure": {"type": "static"}, "boundary_conditions": ["column"], "loads": ["V", "G"]}]),
            ],
        );
        let check = s.execute("model.check", &json!({})).unwrap();
        s.execute("solve.static", &json!({"step": "Service", "max_factor_entries": 1200000000u64})).unwrap();
        let tip = s.execute("solve.probe", &json!({"step": "Service", "set": "hoist"})).unwrap();
        let uz = tip["nodes"].as_array().into_iter().flatten().filter_map(|n| n["displacement"][2].as_f64()).fold(0.0_f64, |a, v| a.max(v.abs()));
        let sx = path(&mut s, "Service", "stress_xx", [100.0, 0.0, 300.0], [500.0, 0.0, 300.0], 4);
        let line: Vec<String> = sx
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let x = 100.0 + 100.0 * i as f64;
                let hand = (fv * (l - x) + q * (l - x).powi(2) / 2.0) / (iy / (h / 2.0));
                format!("x {x}: {v:.2} (hand {hand:.2}, {:+.2} %)", 100.0 * (v / hand - 1.0))
            })
            .collect();
        let bodies: Vec<String> = m["bodies"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|b| format!("{}: {}", b["body"].as_str().unwrap_or(""), b["said"].as_str().unwrap_or("")))
            .collect();
        println!(
            "BRACKET size {size}: {}\n  joins {}\n  warnings {}\n  check {}\n  tip deflection {uz:.4} mm (job hex20 blocks 1.174 at 25, 1.177 at 12.5; hand 1.161)\n  top flange σxx: {}",
            bodies.join(" | "),
            m["joins"],
            m["warnings"],
            check.to_string().chars().take(300).collect::<String>(),
            line.join("; ")
        );
    }
}

/// The L bracket meshed by Auto Hex (4 suggested cuts, pieces tied) against tet10 at 1.5 mm:
/// held at the top of the upright (y = 50), pulled down 500 N at the end of the foot (x = 60);
/// σxx along the foot's top face (y = 8, z = 10) across the cut at x = 32 and the cut at x = 48.
#[test]
#[ignore = "fork-only auto hex study"]
fn auto_hex_tied_cuts() {
    let mut out: Vec<(String, Vec<f64>)> = Vec::new();
    for route in ["auto", "tet"] {
        let Some((_d, mut s, size)) = open_part("l-bracket") else { return };
        let label = if route == "auto" {
            let m = s.execute("mesh.hex.auto", &json!({"size": size, "order": 2})).unwrap();
            format!("Auto Hex ({})", m["bodies"][0]["said"].as_str().unwrap_or(""))
        } else {
            let body = s.design.as_ref().and_then(|d| d.bodies.first()).map(|b| b.name.clone()).unwrap_or_default();
            s.execute("mesh.tet.generate", &json!({"body": body, "size": 1.5, "order": "quadratic"})).unwrap();
            "tet10 at 1.5 mm".to_string()
        };
        let (top, end) = (plane_faces(&s, 1, 50.0, None), plane_faces(&s, 0, 60.0, None));
        let all: Vec<Value> = s.design.as_ref().map(|d| d.bodies.iter().map(|b| json!({"body": b.name})).collect()).unwrap_or_default();
        run(
            &mut s,
            &[
                json!(["model.material.create", {"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}}]),
                json!(["model.set.create", {"name": "all", "geometry": all}]),
                json!(["model.section.create", {"name": "s", "set": "all", "material": "Steel", "kind": {"type": "solid"}}]),
                json!(["model.set.create", {"name": "top", "geometry": top}]),
                json!(["model.set.create", {"name": "end", "geometry": end}]),
                json!(["model.boundary_condition.create", {"name": "Fix", "type": "fixed", "target": {"set": "top"}}]),
                json!(["model.load.create", {"name": "P", "type": "force", "target": {"set": "end"}, "vector": [0.0, -500.0, 0.0]}]),
                json!(["model.step.create", {"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": ["Fix"], "loads": ["P"]}]),
                json!(["solve.static", {}]),
            ],
        );
        let v = path(&mut s, "Load", "stress_xx", [20.0, 7.999, 10.0], [56.0, 7.999, 10.0], 36);
        out.push((label, v));
    }
    let (a, b) = (&out[0].1, &out[1].1);
    println!("TIED {}\n  vs {}", out[0].0, out[1].0);
    for (i, (x, y)) in a.iter().zip(b).enumerate() {
        println!("  x {}: auto {x:.2}  tet {y:.2}  ({:+.2} MPa)", 20 + i, x - y);
    }
}
