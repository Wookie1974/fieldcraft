//! Fork-only assembly round (29 Dec): imported multi-part assemblies from STEP to a solve.

use serde_json::{Value, json};

use crate::Session;

fn bx(name: &str, c: [f64; 3], l: f64, w: f64, h: f64) -> Value {
    json!({"command": "solid.box", "params": {"corner": c, "length": l, "width": w, "height": h, "body_name": name, "operation": "new_body"}})
}

fn cyl(name: &str, base: [f64; 3], r: f64, h: f64) -> Value {
    json!({"command": "solid.cylinder", "params": {"base": base, "radius": r, "height": h, "body_name": name, "operation": "new_body"}})
}

fn cut(targets: &[&str], base: [f64; 3], r: f64, h: f64) -> Value {
    json!({"command": "solid.cylinder", "params": {"base": base, "radius": r, "height": h, "operation": "cut", "targets": targets}})
}

fn join(name: &str, base: [f64; 3], r: f64, h: f64) -> Value {
    json!({"command": "solid.cylinder", "params": {"base": base, "radius": r, "height": h, "operation": "join", "targets": [name]}})
}

/// (name, script, size)
fn assemblies() -> Vec<(&'static str, Vec<Value>, f64)> {
    // Round 17: two plates bolted with washers under head and nut (clearance holes), a welded
    // frame of four bars with 0.2 mm weld gaps, a pin pressed 0.025 mm into its hole, a housing
    // with a clip floating inside and a spacer resting on its floor.
    let mut bolted = vec![bx("Lower", [0.0, 0.0, 0.0], 100.0, 60.0, 8.0), bx("Upper", [0.0, 0.0, 8.0], 100.0, 60.0, 8.0)];
    for (k, x) in [25.0, 75.0].into_iter().enumerate() {
        bolted.push(cut(&["Lower", "Upper"], [x, 30.0, -1.0], 4.5, 18.0));
        bolted.push(cyl(&format!("WasherTop{k}"), [x, 30.0, 16.0], 8.0, 1.6));
        bolted.push(cut(&[&format!("WasherTop{k}")], [x, 30.0, 15.0], 4.2, 4.0));
        bolted.push(cyl(&format!("WasherBottom{k}"), [x, 30.0, -1.6], 8.0, 1.6));
        bolted.push(cut(&[&format!("WasherBottom{k}")], [x, 30.0, -3.0], 4.2, 4.0));
        let bolt = format!("Bolt{k}");
        bolted.push(cyl(&bolt, [x, 30.0, 17.6], 6.5, 5.5));
        bolted.push(join(&bolt, [x, 30.0, -12.0], 4.0, 29.7));
        bolted.push(join(&bolt, [x, 30.0, -7.1], 6.5, 5.5));
    }
    let frame = vec![
        bx("BarA", [0.0, 0.0, 0.0], 200.0, 20.0, 20.0),
        bx("BarC", [0.0, 180.0, 0.0], 200.0, 20.0, 20.0),
        bx("BarB", [0.0, 20.2, 0.0], 20.0, 159.6, 20.0),
        bx("BarD", [180.0, 20.2, 0.0], 20.0, 159.6, 20.0),
    ];
    let press = vec![
        bx("Plate", [0.0, 0.0, 0.0], 60.0, 60.0, 10.0),
        cut(&["Plate"], [30.0, 30.0, -1.0], 5.0, 12.0),
        cyl("Pin", [30.0, 30.0, -10.0], 5.025, 30.0),
    ];
    let housing = vec![
        bx("Housing", [0.0, 0.0, 0.0], 100.0, 80.0, 50.0),
        json!({"command": "solid.shell", "params": {"faces": [[50, 40, 50]], "thickness": 4, "body": "Housing"}}),
        bx("Clip", [20.0, 20.0, 5.0], 10.0, 10.0, 6.0),
        bx("Spacer", [60.0, 30.0, 4.0], 20.0, 20.0, 10.0),
    ];
    let mut flange = vec![cyl("Lower", [0.0, 0.0, 0.0], 50.0, 10.0), cyl("Upper", [0.0, 0.0, 10.0], 50.0, 10.0)];
    for k in 0..4 {
        let a = std::f64::consts::FRAC_PI_2 * k as f64 + std::f64::consts::FRAC_PI_4;
        let (x, y) = (35.0 * a.cos(), 35.0 * a.sin());
        flange.push(cut(&["Lower", "Upper"], [x, y, -1.0], 5.0, 22.0));
        flange.push(cyl(&format!("Bolt{k}"), [x, y, -5.0], 5.0, 30.0));
    }
    let bracket = vec![
        bx("Plate", [0.0, 0.0, 0.0], 120.0, 80.0, 8.0),
        bx("Foot", [30.0, 20.0, 8.0], 60.0, 40.0, 6.0),
        bx("Upright", [30.0, 20.0, 14.0], 6.0, 40.0, 50.0),
    ];
    let shaft =
        vec![cyl("Hub", [0.0, 0.0, 0.0], 30.0, 40.0), cut(&["Hub"], [0.0, 0.0, -1.0], 10.0, 42.0), cyl("Shaft", [0.0, 0.0, -30.0], 10.0, 100.0)];
    let gap = vec![bx("Plate", [0.0, 0.0, 0.0], 100.0, 60.0, 8.0), bx("Block", [30.0, 10.0, 8.2], 40.0, 40.0, 20.0)];
    let overlap = vec![bx("Plate", [0.0, 0.0, 0.0], 100.0, 60.0, 8.0), bx("Block", [30.0, 10.0, 7.9], 40.0, 40.0, 20.0)];
    let loose = vec![
        bx("Plate", [0.0, 0.0, 0.0], 100.0, 60.0, 8.0),
        bx("Block", [10.0, 10.0, 8.0], 30.0, 40.0, 20.0),
        bx("Loose", [60.0, 10.0, 18.0], 30.0, 40.0, 10.0),
    ];
    vec![
        ("bolted-washers", bolted, 3.0),
        ("welded-frame-gaps", frame, 6.0),
        ("press-fit-pin", press, 3.0),
        ("housing-loose-parts", housing, 4.0),
        ("flange-pair", flange, 4.0),
        ("bracket-on-plate", bracket, 4.0),
        ("shaft-in-hub", shaft, 4.0),
        ("gap-0.2", gap, 4.0),
        ("overlap-0.1", overlap, 4.0),
        ("loose-part", loose, 4.0),
    ]
}

/// Node-connected pieces of the elements, ties and bonds joined as one where they hold sets
/// (counted by the solver's own refusal: we count nodes only).
fn pieces(s: &Session) -> usize {
    let mut parent: std::collections::BTreeMap<u32, u32> = std::collections::BTreeMap::new();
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
        for &n in &e.nodes {
            parent.entry(n).or_insert(n);
        }
        let a = find(&mut parent, e.nodes[0]);
        for &n in &e.nodes[1..] {
            let b = find(&mut parent, n);
            if a != b {
                parent.insert(b, a);
            }
        }
    }
    let keys: Vec<u32> = parent.keys().copied().collect();
    let roots: std::collections::BTreeSet<u32> = keys.into_iter().map(|k| find(&mut parent, k)).collect();
    roots.len()
}

fn short(v: &Value, n: usize) -> String {
    v.to_string().chars().take(n).collect()
}

#[test]
#[ignore = "fork-only assembly round"]
fn assembly_round() {
    let only = std::env::var("FC_PART").ok();
    for (name, script, size) in assemblies() {
        if only.as_deref().is_some_and(|o| o != name) {
            continue;
        }
        eprintln!("\n### {name}");
        let (_d, mut native) = super::datum::tests::scripted(Value::Array(script));
        let dir = crate::tests::TempDir::new();
        let path = dir.path().join("asm.step");
        native.execute("geometry.export.step", &json!({"path": path.to_str().unwrap()})).unwrap();
        let mut s = Session::default();
        let opened = s.execute("geometry.open", &json!({"path": path.to_str().unwrap()})).unwrap();
        let bodies: Vec<String> = s.design.as_ref().unwrap().bodies.iter().map(|b| b.name.clone()).collect();
        eprintln!("opened: {} bodies {:?}, warnings {}", bodies.len(), bodies, short(&opened["warnings"], 200));
        match s.execute("geometry.check", &json!({"size": size})) {
            Ok(c) => {
                let mut kinds: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
                for f in c["findings"].as_array().into_iter().flatten() {
                    *kinds.entry(f["kind"].as_str().unwrap_or("?").to_string()).or_default() += 1;
                }
                eprintln!("geometry.check: {kinds:?} summary {}", short(&c["summary"], 300));
                for f in c["findings"].as_array().into_iter().flatten().filter(|f| f["other_body"].is_string() || f["kind"] == "interference").take(8)
                {
                    eprintln!("  {} {} / {} value {} share {}", f["kind"], f["body"], f["other_body"], f["value"], f["share"]);
                }
                eprintln!("  unchecked {} warnings {}", short(&c["unchecked"], 200), short(&c["warnings"], 300));
            }
            Err(e) => eprintln!("geometry.check REFUSED: {e}"),
        }
        if let Ok(b) = s.execute("interaction.bond.find", &json!({})) {
            let pairs = b["pairs"].as_array().map_or(0, Vec::len);
            eprintln!("bond.find: {pairs} touching pairs, warnings {}", short(&b["warnings"], 300));
        }
        let t = std::time::Instant::now();
        let m = match s.execute("mesh.cells", &json!({"default": "auto", "size": size})) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("mesh.cells REFUSED ({:.1} s): {}", t.elapsed().as_secs_f64(), short(&json!(e.to_string()), 500));
                continue;
            }
        };
        let methods: Vec<String> = m["cells"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|c| format!("{}={}", c["body"].as_str().unwrap_or("?"), c["method"].as_str().unwrap_or("?")))
            .collect();
        let joined: Vec<String> = m["interfaces"].as_array().into_iter().flatten().map(|i| format!("{}:{}", i["cells"], i["joined"])).collect();
        eprintln!("mesh.cells: {} el ({:.1} s) methods {:?}", m["elements"], t.elapsed().as_secs_f64(), methods);
        eprintln!("  interfaces {joined:?}");
        eprintln!("  warnings {}", short(&m["warnings"], 600));
        let q = s.execute("mesh.quality", &json!({})).unwrap();
        eprintln!("  quality SJmin {} kinds {:?}", q["metrics"]["scaled_jacobian"]["min"], s.model.element_counts());
        eprintln!("pieces (node-connected): {}, ties {}", pieces(&s), s.model.ties().len());
        s.execute(
            "model.material.create",
            &json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000.0, "poisson": 0.3}, "density": 7.85e-9}),
        )
        .unwrap();
        let geometry: Vec<Value> = bodies.iter().map(|b| json!({"body": b})).collect();
        s.execute("model.set.create", &json!({"name": "all", "geometry": geometry})).unwrap();
        s.execute("model.section.create", &json!({"name": "Solid", "set": "all", "material": "Steel", "kind": {"type": "solid"}})).unwrap();
        let axis = if name.starts_with("welded") { 1 } else { 2 };
        let lo = s.model.nodes().values().map(|n| n.xyz[axis]).fold(f64::INFINITY, f64::min);
        let held: Vec<u32> = s.model.nodes().iter().filter(|(_, n)| n.xyz[axis] - lo < 1e-9).map(|(l, _)| *l).collect();
        s.execute("model.set.create", &json!({"name": "held", "nodes": held})).unwrap();
        s.execute("model.boundary_condition.create", &json!({"name": "Clamp", "type": "fixed", "target": {"set": "held"}})).unwrap();
        s.execute("model.load.create", &json!({"name": "g", "type": "gravity", "acceleration": [9810.0, 0.0, -9810.0]})).unwrap();
        s.execute("model.step.create", &json!({"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": ["Clamp"], "loads": ["g"]}))
            .unwrap();
        let check = s.execute("model.check", &json!({})).unwrap();
        let diags: Vec<String> = check["diagnostics"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|d| d["message"].as_str().or(d.as_str()).unwrap_or("").chars().take(200).collect())
            .collect();
        eprintln!("model.check: {} errors; {}", check["errors"], diags.join(" | "));
        // Leaving the loose bodies out, as the warning says.
        let loose: Vec<String> = diags.iter().filter(|d| d.contains("not connected")).filter_map(|d| d.split('`').nth(1).map(String::from)).collect();
        if !loose.is_empty() {
            let full: Vec<String> = check["diagnostics"].as_array().into_iter().flatten().filter_map(|d| d["message"].as_str().or(d.as_str()).map(String::from)).filter(|d| d.contains("not connected")).collect();
            eprintln!("  says: {}", full.join(" | ").chars().rev().take(160).collect::<String>().chars().rev().collect::<String>());
            let c = s.execute("mesh.clear", &json!({"bodies": loose})).map(|r| short(&r["replaced"], 100)).unwrap_or_else(|e| e.to_string());
            let again = s.execute("model.check", &json!({})).unwrap();
            eprintln!("  mesh.clear {loose:?}: {c}; model.check after: {}", short(&again["diagnostics"], 300));
            let kept: Vec<Value> = bodies.iter().filter(|b| !loose.contains(b)).map(|b| json!({"body": b})).collect();
            let set = s.execute("model.set.edit", &json!({"name": "all", "geometry": kept})).map(|_| "ok".to_string()).unwrap_or_else(|e| e.to_string());
            let again = s.execute("model.check", &json!({})).unwrap();
            eprintln!("  set `all` without them: {set}; model.check: {}", short(&again["diagnostics"], 300));
            match s.execute("solve.static", &json!({})) {
                Ok(r) => eprintln!("  solve without them: OK applied {}", r["applied_total"]),
                Err(e) => eprintln!("  solve without them REFUSED: {}", short(&json!(e.to_string()), 300)),
            }
        }
        match s.execute("solve.static", &json!({})) {
            Ok(r) => {
                let rx = s.execute("results.reactions", &json!({"step": "Load"})).ok();
                eprintln!(
                    "solve: OK applied {} reaction {} max |u| {}",
                    r["applied_total"],
                    rx.as_ref().map(|x| x["total"]["force"].clone()).unwrap_or_default(),
                    r["max_displacement"]["value"]
                );
            }
            Err(e) => eprintln!("solve REFUSED: {}", short(&json!(e.to_string()), 400)),
        }
    }
}
