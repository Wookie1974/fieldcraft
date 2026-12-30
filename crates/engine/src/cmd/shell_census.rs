//! Shell census (fork only, round 34): thin-walled parts made in SolidCraft, taken through
//! STEP, then Midsurface, Surface Mesh (quad4) and one shell section per thickness; per part
//! where the route stops and what it reports. `FC_SHELL` = a part name, or empty for all.

use serde_json::{Value, json};

use crate::Session;

fn bx(corner: [f64; 3], size: [f64; 3], body: Option<&str>, op: &str) -> Value {
    let mut p = json!({"corner": corner, "length": size[0], "width": size[1], "height": size[2]});
    match body {
        Some(b) => p["body_name"] = json!(b),
        None => {
            p["operation"] = json!(op);
            p["targets"] = json!(["Part"]);
        }
    }
    json!({"command": "solid.box", "params": p})
}

fn cyl(base: [f64; 3], r: f64, h: f64, axis: &str, body: Option<&str>, op: &str) -> Value {
    let mut p = json!({"base": base, "radius": r, "height": h, "axis": axis});
    match body {
        Some(b) => p["body_name"] = json!(b),
        None => {
            p["operation"] = json!(op);
            p["targets"] = json!(["Part"]);
        }
    }
    json!({"command": "solid.cylinder", "params": p})
}

fn profile(plane: &str, points: &[[f64; 2]], depth: f64) -> Vec<Value> {
    vec![
        json!({"command": "sketch.create", "params": {"plane": plane, "name": "Profile"}}),
        json!({"command": "sketch.line", "params": {"points": points, "closed": true}}),
        json!({"command": "sketch.finish", "params": {}}),
        json!({"command": "solid.extrude", "params": {"distance": depth, "body_name": "Part"}}),
    ]
}

/// The parts: (name, what it is, script, element size).
pub(super) fn parts() -> Vec<(&'static str, &'static str, Vec<Value>, f64)> {
    let mut out = Vec::new();
    // 1 Sheet-metal angle, 2 mm, bent with inner radius 2.
    let mut v = profile("XY", &[[0.0, 0.0], [60.0, 0.0], [60.0, 2.0], [2.0, 2.0], [2.0, 40.0], [0.0, 40.0]], 40.0);
    v.push(json!({"command": "solid.fillet", "params": {"edges": [[2, 2, 20]], "radius": 2}}));
    v.push(json!({"command": "solid.fillet", "params": {"edges": [[0, 0, 20]], "radius": 4}}));
    out.push(("angle-bent", "sheet-metal angle with a bend", v.clone(), 4.0));
    // 2 The same with two holes.
    let mut w = v;
    w.push(cyl([40.0, -1.0, 20.0], 4.0, 5.0, "Y", None, "cut"));
    w.push(cyl([-1.0, 25.0, 20.0], 4.0, 5.0, "X", None, "cut"));
    out.push(("angle-bent-holes", "bent angle with a hole in each leg", w, 3.0));
    // 3 Channel, 3 mm, sharp corners.
    out.push((
        "channel",
        "channel",
        profile("XY", &[[0.0, 0.0], [80.0, 0.0], [80.0, 40.0], [77.0, 40.0], [77.0, 3.0], [3.0, 3.0], [3.0, 40.0], [0.0, 40.0]], 200.0),
        6.0,
    ));
    // 4 Box section 60 x 40, 3 mm.
    out.push((
        "box-section",
        "rectangular tube",
        vec![bx([0.0, 0.0, 0.0], [60.0, 40.0, 200.0], Some("Part"), ""), bx([3.0, 3.0, -1.0], [54.0, 34.0, 202.0], None, "cut")],
        6.0,
    ));
    // 5 Hat section, 2 mm.
    out.push((
        "hat",
        "hat section",
        profile(
            "XY",
            &[
                [0.0, 0.0],
                [22.0, 0.0],
                [22.0, 28.0],
                [48.0, 28.0],
                [48.0, 0.0],
                [70.0, 0.0],
                [70.0, 2.0],
                [50.0, 2.0],
                [50.0, 30.0],
                [20.0, 30.0],
                [20.0, 2.0],
                [0.0, 2.0],
            ],
            150.0,
        ),
        4.0,
    ));
    // 6 Z section, 3 mm.
    out.push((
        "z-section",
        "Z section",
        profile("XY", &[[0.0, 0.0], [30.0, 0.0], [30.0, 57.0], [60.0, 57.0], [60.0, 60.0], [27.0, 60.0], [27.0, 3.0], [0.0, 3.0]], 200.0),
        6.0,
    ));
    // 7 Ribbed panel: plate 4, three ribs 3 x 30.
    let mut v = vec![bx([0.0, 0.0, 0.0], [200.0, 150.0, 4.0], Some("Part"), "")];
    for y in [35.0, 73.5, 112.0] {
        v.push(bx([0.0, y, 4.0], [200.0, 3.0, 30.0], None, "join"));
    }
    out.push(("ribbed-panel", "plate with three ribs", v, 6.0));
    // 8 Stiffened plate: plate 5, two T stiffeners (web 4 x 40, flange 40 x 4).
    let mut v = vec![bx([0.0, 0.0, 0.0], [300.0, 200.0, 5.0], Some("Part"), "")];
    for y in [60.0, 140.0] {
        v.push(bx([0.0, y - 2.0, 5.0], [300.0, 4.0, 40.0], None, "join"));
        v.push(bx([0.0, y - 20.0, 45.0], [300.0, 40.0, 4.0], None, "join"));
    }
    out.push(("stiffened-plate", "plate with two T stiffeners", v, 8.0));
    // 9 Tank with a nozzle: shell R 100, 4 mm, flat ends 4 mm, nozzle R 20, 3 mm.
    out.push((
        "tank-nozzle",
        "tank with flat ends and a nozzle",
        vec![
            cyl([0.0, 0.0, 0.0], 100.0, 300.0, "X", Some("Part"), ""),
            cyl([150.0, 0.0, 0.0], 20.0, 150.0, "Z", None, "join"),
            cyl([4.0, 0.0, 0.0], 96.0, 292.0, "X", None, "cut"),
            cyl([150.0, 0.0, 50.0], 17.0, 101.0, "Z", None, "cut"),
        ],
        10.0,
    ));
    // 10 Stepped plate, 4 and 6 mm.
    out.push((
        "stepped-plate",
        "plate of two thicknesses",
        vec![bx([0.0, 0.0, 0.0], [200.0, 100.0, 4.0], Some("Part"), ""), bx([100.0, 0.0, 4.0], [100.0, 100.0, 2.0], None, "join")],
        6.0,
    ));
    // 11 Perforated plate, 3 mm, six holes.
    let mut v = vec![bx([0.0, 0.0, 0.0], [200.0, 100.0, 3.0], Some("Part"), "")];
    for (x, y) in [(40.0, 30.0), (100.0, 30.0), (160.0, 30.0), (40.0, 70.0), (100.0, 70.0), (160.0, 70.0)] {
        v.push(cyl([x, y, -1.0], 6.0, 5.0, "Z", None, "cut"));
    }
    out.push(("perforated-plate", "plate with six holes", v, 4.0));
    // 12 Tapered plate, 3 to 5 mm.
    out.push(("tapered-plate", "plate tapering from 3 to 5 mm", profile("XZ", &[[0.0, 0.0], [200.0, 0.0], [200.0, 5.0], [0.0, 3.0]], 100.0), 6.0));
    // 13 Round tube R 30, 3 mm.
    out.push((
        "pipe",
        "round tube",
        vec![cyl([0.0, 0.0, 0.0], 30.0, 200.0, "Z", Some("Part"), ""), cyl([0.0, 0.0, -1.0], 27.0, 202.0, "Z", None, "cut")],
        6.0,
    ));
    // 14 Open box (housing), 3 mm.
    out.push((
        "open-box",
        "open box",
        vec![bx([0.0, 0.0, 0.0], [120.0, 80.0, 60.0], Some("Part"), ""), bx([3.0, 3.0, 3.0], [114.0, 74.0, 60.0], None, "cut")],
        6.0,
    ));
    out
}

/// A session with the part opened from STEP.
pub(super) fn open_part(name: &str) -> Option<(crate::tests::TempDir, Session, f64)> {
    let (_, _, script, size) = parts().into_iter().find(|p| p.0 == name)?;
    let built = std::panic::catch_unwind(|| super::datum::tests::scripted(Value::Array(script)));
    let Ok((_d, mut native)) = built else { return None };
    let dir = crate::tests::TempDir::new();
    let path = dir.path().join("part.step");
    native.execute("geometry.export.step", &json!({"path": path.to_str().unwrap_or_default()})).ok()?;
    let mut s = Session::default();
    s.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).ok()?;
    s.execute("geometry.open", &json!({"path": path.to_str().unwrap_or_default()})).ok()?;
    Some((dir, s, size))
}

/// Midsurface, quad shells and sections: (the session, per stage what it said or where it
/// stopped).
pub(super) fn shell_route(s: &mut Session, size: f64) -> Value {
    let body = s.design.as_ref().and_then(|d| d.bodies.first()).map(|b| b.name.clone()).unwrap_or_default();
    let mut out = json!({});
    let mid = match s.execute("geometry.midsurface", &json!({"name": "Mid", "body": body})) {
        Err(e) => {
            out["stopped"] = json!(format!("midsurface: {e}"));
            return out;
        }
        Ok(m) => m,
    };
    out["sheets"] = json!(mid["sheets"].as_array().map(Vec::len));
    out["thicknesses"] = json!(mid["thicknesses"].as_array().into_iter().flatten().map(|t| t["thickness"].clone()).collect::<Vec<_>>());
    out["uncovered"] = json!(
        mid["uncovered"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|u| format!("{} ({})", u["face"].as_str().unwrap_or(""), u["reason"].as_str().unwrap_or("")))
            .collect::<Vec<_>>()
    );
    out["mid_warnings"] = mid["warnings"].clone();
    out["area"] = mid["area"].clone();
    let surface = mid["body"].as_str().unwrap_or_default().to_string();
    match s.execute("mesh.shell", &json!({"size": size, "kind": "quad4", "body": surface})) {
        Err(e) => {
            out["stopped"] = json!(format!("mesh.shell: {e}"));
            return out;
        }
        Ok(m) => {
            out["elements"] = m["elements"].clone();
            out["quads"] = m["quads"].clone();
            out["triangles"] = m["triangles"].clone();
            out["free_curves"] = m["free_curves"].clone();
            out["shell_warnings"] = m["warnings"].clone();
            out["junction_edges"] = m["junction_edges"].clone();
        }
    }
    // One section per thickness, as Midsurface lists them.
    let _ = s.execute("model.material.create", &json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}}));
    for (i, t) in mid["thicknesses"].as_array().into_iter().flatten().enumerate() {
        let set = format!("t{i}");
        if let Err(e) = s.execute("model.set.create", &json!({"name": set, "geometry": t["geometry"]})) {
            out["stopped"] = json!(format!("thickness set {i}: {e}"));
            return out;
        }
        if let Err(e) = s.execute(
            "model.section.create",
            &json!({"name": format!("s{i}"), "set": set, "material": "Steel", "kind": {"type": "shell", "thickness": t["thickness"]}}),
        ) {
            out["stopped"] = json!(format!("section {i}: {e}"));
            return out;
        }
    }
    // Pieces of the mesh connected through shared nodes.
    let mut parent: std::collections::BTreeMap<u32, u32> = s.model.nodes().keys().map(|&l| (l, l)).collect();
    fn find(p: &mut std::collections::BTreeMap<u32, u32>, x: u32) -> u32 {
        let mut r = x;
        while let Some(&q) = p.get(&r) {
            if q == r {
                break;
            }
            r = q;
        }
        p.insert(x, r);
        r
    }
    for e in s.model.elements().values() {
        let Some(&first) = e.nodes.first() else { continue };
        for &n in &e.nodes {
            let (a, b) = (find(&mut parent, first), find(&mut parent, n));
            if a != b {
                parent.insert(a, b);
            }
        }
    }
    let used: std::collections::BTreeSet<u32> = s.model.elements().values().flat_map(|e| e.nodes.iter().copied()).collect();
    let roots: std::collections::BTreeSet<u32> = used.iter().map(|&n| find(&mut parent, n)).collect();
    out["pieces"] = json!(roots.len());
    let mut covered = std::collections::BTreeSet::new();
    for sec in s.model.sections().values() {
        if let Ok(r) = s.model.resolve_set(&sec.set) {
            covered.extend(r.elements.iter().copied());
        }
    }
    out["elements_without_section"] = json!(s.model.elements().keys().filter(|l| !covered.contains(l)).count());
    if let Ok(c) = s.execute("model.check", &json!({})) {
        out["check"] = json!(
            c["diagnostics"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|d| d["message"].as_str().unwrap_or("").chars().take(200).collect::<String>())
                .collect::<Vec<_>>()
        );
    }
    out
}

#[test]
#[ignore = "fork-only shell census"]
fn shell_census() {
    let only = std::env::var("FC_SHELL").unwrap_or_default();
    for (name, kind, _, _) in parts() {
        if !only.is_empty() && only != name {
            continue;
        }
        let Some((_d, mut s, size)) = open_part(name) else {
            println!("SHELL {}", json!({"part": name, "error": "could not build or open"}));
            continue;
        };
        let t = std::time::Instant::now();
        let mut r = shell_route(&mut s, size);
        r["part"] = json!(name);
        r["kind"] = json!(kind);
        r["seconds"] = json!((t.elapsed().as_secs_f64() * 10.0).round() / 10.0);
        println!("SHELL {r}");
    }
}

#[test]
#[ignore = "fork-only shell census"]
fn shell_probe() {
    let name = std::env::var("FC_SHELL").unwrap_or_default();
    let Some((_d, mut s, _)) = open_part(&name) else { return };
    let bodies: Vec<(String, f64)> = s.design.as_ref().map(|d| d.bodies.iter().map(|b| (b.name.clone(), b.measure().map(|m| m.volume).unwrap_or(f64::NAN))).collect()).unwrap_or_default();
    println!("PROBE bodies {bodies:?}");
    let body = bodies.first().map(|b| b.0.clone()).unwrap_or_default();
    let p = s.execute("geometry.midsurface.propose", &json!({"body": body})).unwrap();
    println!("PROBE propose {}", p.to_string().chars().take(3000).collect::<String>());
}

fn si(mm: f64) -> f64 {
    crate::units::geometry().to_si(fieldcraft_model::units::Quantity::Length, mm).unwrap_or(f64::NAN)
}

/// Model nodes (labels) where `f` holds on their coordinates in mm.
fn nodes_where(s: &Session, f: &dyn Fn([f64; 3]) -> bool) -> Vec<u32> {
    let k = si(1.0);
    s.model.nodes().iter().filter(|(_, n)| f(n.xyz.map(|c| c / k))).map(|(l, _)| *l).collect()
}

fn exec(s: &mut Session, c: Value) -> Value {
    s.execute(c[0].as_str().unwrap_or_default(), &c[1]).unwrap_or_else(|e| panic!("{c}: {e}"))
}

/// Fixed where `fix` holds, `force` (N, total) shared over the nodes where `load` holds, a
/// static step solved; material steel; sections already given (shells) or a solid section.
fn cantilever(s: &mut Session, solid: bool, fix: &dyn Fn([f64; 3]) -> bool, load: &dyn Fn([f64; 3]) -> bool, force: [f64; 3]) {
    let (a, b) = (nodes_where(s, fix), nodes_where(s, load));
    if solid {
        let all: Vec<Value> = s.design.as_ref().map(|d| d.bodies.iter().map(|b| json!({"body": b.name})).collect()).unwrap_or_default();
        exec(s, json!(["model.material.create", {"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}}]));
        exec(s, json!(["model.set.create", {"name": "all", "geometry": all}]));
        exec(s, json!(["model.section.create", {"name": "solid", "set": "all", "material": "Steel", "kind": {"type": "solid"}}]));
    }
    exec(s, json!(["model.set.create", {"name": "fix", "nodes": a}]));
    exec(s, json!(["model.set.create", {"name": "load", "nodes": b}]));
    exec(s, json!(["model.boundary_condition.create", {"name": "Fix", "type": "fixed", "target": {"set": "fix"}}]));
    exec(s, json!(["model.load.create", {"name": "F", "type": "force", "target": {"set": "load"}, "vector": force}]));
    exec(s, json!(["model.step.create", {"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": ["Fix"], "loads": ["F"]}]));
    exec(s, json!(["solve.static", {}]));
}

/// The mean displacement component `k` (mm) of the nodes where `f` holds.
fn mean_u(s: &mut Session, f: &dyn Fn([f64; 3]) -> bool, k: usize) -> f64 {
    let n = nodes_where(s, f);
    let r = exec(s, json!(["solve.probe", {"step": "Load", "nodes": n}]));
    let v: Vec<f64> = r["nodes"].as_array().into_iter().flatten().filter_map(|x| x["displacement"][k].as_f64()).collect();
    v.iter().sum::<f64>() / v.len().max(1) as f64
}

/// A shell element's bottom and top stress component `k` near `at` (mm).
fn shell_faces(s: &mut Session, at: [f64; 3], k: usize) -> (f64, f64, String) {
    let r = exec(s, json!(["solve.probe", {"step": "Load", "at": [at]}]));
    let node = r["nodes"][0]["node"].as_u64().unwrap_or(0) as u32;
    let e = s.model.elements().iter().find(|(_, e)| e.nodes.contains(&node)).map(|(l, _)| *l).unwrap_or(0);
    let p = exec(s, json!(["solve.probe", {"step": "Load", "nodes": [node], "elements": [e]}]));
    let el = p["elements"][0].clone();
    let get = |w: &str| el[w]["stress"][k].as_f64().or_else(|| el[w][k].as_f64()).unwrap_or(f64::NAN);
    (get("bottom"), get("top"), el.to_string().chars().take(400).collect())
}

/// The census parts that reach a shell mesh, against hand values and the same part in solid
/// hex20 (develop's Partitioned Mesh): deflection and stress on both faces.
#[test]
#[ignore = "fork-only shell census"]
fn shell_checks() {
    let only = std::env::var("FC_SHELL").unwrap_or_default();
    let want = |n: &str| only.is_empty() || only == n;
    let e = 210000.0;
    if want("channel") {
        // Cantilever along z (fixed at 0), 1 kN down (-y) at 200: section about x, ȳ from y = 0.
        let (aw, af) = (80.0 * 3.0, 3.0 * 37.0);
        let area = aw + 2.0 * af;
        let yb = (aw * 1.5 + 2.0 * af * 21.5) / area;
        let i = 80.0 * 27.0 / 12.0 + aw * (1.5 - yb) * (1.5 - yb) + 2.0 * (3.0 * 37.0_f64.powi(3) / 12.0 + af * (21.5 - yb) * (21.5 - yb));
        let (f, l): (f64, f64) = (1000.0, 200.0);
        let tip = f * l.powi(3) / (3.0 * e * i);
        let m = f * (l - 100.0);
        println!("CHECK channel: I {i:.0} mm4, ȳ {yb:.2}; hand tip {tip:.4} mm, σzz at z 100: y 40 {:.2}, y 3 {:.2}, y 0 {:.2} MPa", m * (40.0 - yb) / i, m * (3.0 - yb) / i, m * (0.0 - yb) / i);
        for solid in [false, true] {
            let Some((_d, mut s, size)) = open_part("channel") else { continue };
            if solid {
                exec(&mut s, json!(["mesh.cells", {"default": "auto", "size": size, "order": 2}]));
            } else {
                shell_route(&mut s, size);
            }
            cantilever(&mut s, solid, &|p| p[2].abs() < 1e-6, &|p| (p[2] - l).abs() < 1e-6, [0.0, -f, 0.0]);
            let u = mean_u(&mut s, &|p| (p[2] - l).abs() < 1e-6, 1);
            // Away from the loaded end: the flange tips at z = 150 (hand F x² (3L − x) / 6EI).
            let u150 = mean_u(&mut s, &|p| (p[2] - 150.0).abs() < 0.5 && p[1] > 39.0, 1);
            println!("  {}: uy at z 150, flange tips {u150:.4} mm (hand {:.4})", if solid { "solid" } else { "shell" }, f * 150.0_f64.powi(2) * (3.0 * l - 150.0) / (6.0 * e * i));
            if solid {
                let sz = |s: &mut Session, y: f64| exec(s, json!(["results.path", {"step": "Load", "field": "stress_zz", "points": [[40.0, y, 100.0], [40.0, y, 100.0001]], "samples": 2}]))["values"][0].as_f64().unwrap_or(f64::NAN);
                let (y0, y3) = (sz(&mut s, 0.0001), sz(&mut s, 2.9999));
                let ft = exec(&mut s, json!(["results.path", {"step": "Load", "field": "stress_zz", "points": [[1.5, 39.9999, 100.0], [1.5, 39.9999, 100.0001]], "samples": 2}]))["values"][0].as_f64().unwrap_or(f64::NAN);
                println!("  solid hex20: tip {u:.4} mm; σzz web y 0 {y0:.2}, y 3 {y3:.2}; flange tip {ft:.2}");
            } else {
                let (b, t, raw) = shell_faces(&mut s, [40.0, 1.5, 100.0], 2);
                let (fb, ft, _) = shell_faces(&mut s, [1.5, 40.0, 100.0], 2);
                println!("  shell quad4: tip {u:.4} mm; σzz web bottom {b:.2}, top {t:.2}; flange tip {fb:.2}/{ft:.2} | {raw}");
            }
        }
    }
    if want("stepped-plate") {
        let (f, i1, i2) = (100.0, 100.0 * 64.0 / 12.0, 100.0 * 216.0 / 12.0);
        let tip = f / e * ((200.0_f64.powi(3) - 100.0_f64.powi(3)) / 3.0 / i1 + 100.0_f64.powi(3) / 3.0 / i2);
        println!("CHECK stepped-plate: hand tip {tip:.4} mm, σxx at x 50 ±{:.2}, at x 150 ±{:.2}", f * 150.0 * 2.0 / i1, f * 50.0 * 3.0 / i2);
        for solid in [false, true] {
            let Some((_d, mut s, size)) = open_part("stepped-plate") else { continue };
            if solid {
                exec(&mut s, json!(["mesh.cells", {"default": "auto", "size": size, "order": 2}]));
            } else {
                let r = shell_route(&mut s, size);
                println!("  shell route: {}", r["shell_warnings"]);
            }
            let ok = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| cantilever(&mut s, solid, &|p| p[0].abs() < 1e-6, &|p| (p[0] - 200.0).abs() < 1e-6, [0.0, 0.0, -f])));
            if ok.is_err() {
                println!("  {}: does not solve (pieces not connected)", if solid { "solid" } else { "shell" });
                continue;
            }
            let u = mean_u(&mut s, &|p| (p[0] - 200.0).abs() < 1e-6, 2);
            if solid {
                println!("  solid hex20: tip {u:.4} mm");
            } else {
                let (b1, t1, _) = shell_faces(&mut s, [50.0, 50.0, 2.0], 0);
                let (b2, t2, _) = shell_faces(&mut s, [150.0, 50.0, 3.0], 0);
                println!("  shell quad4: tip {u:.4} mm; σxx x 50 bottom/top {b1:.2}/{t1:.2}; x 150 {b2:.2}/{t2:.2}");
            }
        }
    }
    if want("stiffened-plate") {
        let Some((_d, mut s, _)) = open_part("stiffened-plate") else { return };
        let body = s.design.as_ref().and_then(|d| d.bodies.first()).map(|b| b.name.clone()).unwrap_or_default();
        let r = exec(&mut s, json!(["geometry.midsurface", {"name": "Mid", "body": body}]));
        println!("CHECK stiffened-plate default: area {} warnings {}", r["area"], r["warnings"]);
        let Some((_d, mut s, _)) = open_part("stiffened-plate") else { return };
        let r = s.execute("geometry.midsurface", &json!({"name": "Mid", "body": body, "max_thickness": 5.5}));
        match r {
            Ok(r) => println!("  max 5.5: area {} (expected about 109,500) sheets {} thicknesses {} uncovered {} warnings {}", r["area"], r["sheets"].as_array().map(Vec::len).unwrap_or(0), json!(r["thicknesses"].as_array().into_iter().flatten().map(|t| t["thickness"].clone()).collect::<Vec<_>>()), r["uncovered"], r["warnings"]),
            Err(e) => println!("  max 5.5: {e}"),
        }
    }
}
