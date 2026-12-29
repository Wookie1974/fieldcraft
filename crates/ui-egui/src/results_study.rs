//! Fork-only result-pictures round (29 Dec): five thin parts from the shell round, solved as
//! midsurface shells, captured as the window shows them, as the clean capture shows them, and as
//! `view.image.save` exports them, to `FC_UX_DIR`.

use serde_json::{Value, json};

use crate::ModelApp;
use crate::capture::CaptureSize;
use fieldcraft_engine::Session;

fn run(app: &mut ModelApp, id: &str, p: Value) -> Option<Value> {
    match app.run(id, p.clone()) {
        Ok(v) => Some(v),
        Err(e) => {
            eprintln!("RUN {id} {p} FAILED: {e}");
            None
        }
    }
}

fn extrude(name: &str, profile: Value, length: f64) -> Vec<Value> {
    vec![
        json!({"command": "sketch.create", "params": {"plane": "XY", "name": "Profile"}}),
        json!({"command": "sketch.line", "params": {"points": profile, "closed": true}}),
        json!({"command": "sketch.finish", "params": {}}),
        json!({"command": "solid.extrude", "params": {"distance": length, "body_name": name}}),
    ]
}

/// (name, script, the axis whose lowest nodes are held, mesh size, allow triangles)
fn parts() -> Vec<(&'static str, Vec<Value>, usize, f64)> {
    let mut bracket = extrude("Bracket", json!([[0, 0], [60, 0], [60, 2], [2, 2], [2, 50], [0, 50]]), 40.0);
    bracket.push(json!({"command": "solid.fillet", "params": {"edges": [[2, 2, 20]], "radius": 3}}));
    bracket.push(json!({"command": "solid.fillet", "params": {"edges": [[0, 0, 20]], "radius": 5}}));
    bracket.push(json!({"command": "solid.cylinder", "params": {"base": [40, -1, 20], "radius": 4, "height": 4, "axis": "Y", "operation": "cut", "targets": ["Bracket"]}}));
    let mut channel = extrude("Channel", json!([[0, 0], [50, 0], [50, 30], [48, 30], [48, 2], [2, 2], [2, 30], [0, 30]]), 200.0);
    for z in [50, 100, 150] {
        channel.push(json!({"command": "solid.cylinder", "params": {"base": [25, -1, z], "radius": 5, "height": 4, "axis": "Y", "operation": "cut", "targets": ["Channel"]}}));
    }
    let boxed = vec![
        json!({"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 80, "width": 60, "height": 300, "body_name": "Box"}}),
        json!({"command": "solid.shell", "params": {"faces": [[40, 30, 0], [40, 30, 300]], "thickness": 3, "body": "Box"}}),
        json!({"command": "solid.box", "params": {"corner": [3, 3, 148.5], "length": 74, "width": 54, "height": 3, "body_name": "Rib"}}),
        json!({"command": "solid.combine", "params": {"target": "Box", "tools": ["Rib"], "operation": "join"}}),
    ];
    let tee = vec![
        json!({"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 200, "width": 100, "height": 8, "body_name": "Tee"}}),
        json!({"command": "solid.box", "params": {"corner": [96, 0, 8], "length": 8, "width": 100, "height": 100, "body_name": "Web"}}),
        json!({"command": "solid.combine", "params": {"target": "Tee", "tools": ["Web"], "operation": "join"}}),
    ];
    let tank = vec![
        json!({"command": "solid.cylinder", "params": {"base": [0, 0, 0], "radius": 100, "height": 300, "body_name": "Tank"}}),
        json!({"command": "solid.shell", "params": {"faces": [[0, 0, 300]], "thickness": 4, "body": "Tank"}}),
    ];
    vec![("bracket", bracket, 2, 3.0), ("channel", channel, 2, 4.0), ("box", boxed, 2, 6.0), ("tee", tee, 0, 6.0), ("tank", tank, 2, 10.0)]
}

/// The part solved as a midsurface shell model under its own weight times 1000 (so the
/// deformation shows), held where `axis` is least.
fn solved(dir: &str, name: &str, script: Vec<Value>, axis: usize, size: f64) -> Option<ModelApp> {
    let design = format!("{dir}/{name}.solidcraft");
    std::fs::write(&design, fieldcraft_geometry::script_design(&json!({"commands": script}).to_string()).ok()?).ok()?;
    let mut native = ModelApp::new(Session::default());
    run(&mut native, "geometry.open", json!({"path": design}))?;
    let step = format!("{dir}/{name}.step");
    let _ = std::fs::remove_file(&step);
    run(&mut native, "geometry.export.step", json!({"path": step}))?;
    let mut app = ModelApp::new(Session::default());
    let opened = run(&mut app, "geometry.open", json!({"path": step}))?;
    let body = opened["bodies"][0]["name"].as_str().or(opened["bodies"][0].as_str()).unwrap_or("Body1").to_string();
    let mid = run(&mut app, "geometry.midsurface", json!({"name": "Mid", "body": body}))?;
    if run(&mut app, "mesh.shell", json!({"size": size, "kind": "quad4"})).is_none() {
        run(&mut app, "mesh.shell", json!({"size": size, "kind": "quad4", "allow_triangles": true}))?;
    }
    run(&mut app, "model.material.create", json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}, "density": 7.85e-9}));
    for (k, th) in mid["thicknesses"].as_array().cloned().unwrap_or_default().iter().enumerate() {
        run(&mut app, "model.set.create", json!({"name": format!("wall{k}"), "geometry": th["geometry"]}));
        run(&mut app, "model.section.create", json!({"name": format!("Wall{k}"), "set": format!("wall{k}"), "material": "Steel", "kind": {"type": "shell", "thickness": th["thickness"]}}));
    }
    let lo = app.session.model.nodes().values().map(|n| n.xyz[axis]).fold(f64::INFINITY, f64::min);
    let held: Vec<u32> = app.session.model.nodes().iter().filter(|(_, n)| n.xyz[axis] - lo < 1e-9).map(|(l, _)| *l).collect();
    run(&mut app, "model.set.create", json!({"name": "held", "nodes": held}));
    run(&mut app, "model.boundary_condition.create", json!({"name": "Clamp", "type": "fixed", "target": {"set": "held"}}));
    let g = if axis == 1 { [0.0, 0.0, -9.81e6] } else { [0.0, -9.81e6, 0.0] };
    run(&mut app, "model.load.create", json!({"name": "Weight", "type": "gravity", "acceleration": g}));
    run(&mut app, "model.step.create", json!({"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": ["Clamp"], "loads": ["Weight"]}));
    run(&mut app, "solve.static", json!({}))?;
    run(&mut app, "results.contour", json!({"step": "Load", "field": "von_mises"}));
    run(&mut app, "results.deformed", json!({"step": "Load", "show": true, "scale": "auto"}));
    Some(app)
}

#[test]
#[ignore = "fork-only result pictures"]
fn result_pictures() {
    let Ok(dir) = std::env::var("FC_UX_DIR") else { return };
    let only = std::env::var("FC_PART").ok();
    for (name, script, axis, size) in parts() {
        if only.as_deref().is_some_and(|o| o != name) {
            continue;
        }
        eprintln!("\n### {name}");
        let Some(mut app) = solved(&dir, name, script, axis, size) else { continue };
        app.logic(&egui::Context::default());
        {
            let m = &app.session.model;
            let used: std::collections::BTreeSet<u32> = m.elements().values().flat_map(|e| e.nodes.iter().copied()).collect();
            let orphans: Vec<u32> = m.nodes().keys().filter(|n| !used.contains(n)).copied().collect();
            eprintln!("nodes {} used {} orphans {} (first {:?})", m.nodes().len(), used.len(), orphans.len(), &orphans[..orphans.len().min(8)]);
            let c = app.session.execute("results.contour", &json!({"step": "Load", "field": "von_mises"}));
            eprintln!("contour range: {}", c.map(|c| c["contour"]["range"].to_string()).unwrap_or_default());
            eprintln!("contour params: {}", fieldcraft_engine::find_command("results.contour").map(|c| c.params).unwrap_or(""));
        }
        let window = crate::control::capture_to(&mut app, CaptureSize { width: 1500.0, height: 940.0, scale: 1.0 }, Some(&format!("{dir}/{name}-1-window.png")));
        eprintln!("window: {window}");
        let clean = crate::control::capture_clean_to(&mut app, CaptureSize { width: 1200.0, height: 800.0, scale: 1.0 }, Some(&format!("{dir}/{name}-2-clean.png")));
        eprintln!("clean: {clean}");
        let exported = app.session.execute("view.image.save", &json!({"path": format!("{dir}/{name}-3-export.png"), "size": [1200, 800]}));
        eprintln!("export: {exported:?}");
        eprintln!("session camera: {:?}", app.session.camera);
        let r = app.run("view.image.save", json!({"path": format!("{dir}/{name}-4-export-app.png"), "size": [1200, 800]}));
        eprintln!("export via app: {r:?}");
        let r = app.run("view.image.save", json!({"path": format!("{dir}/{name}-5-export-fit.png"), "size": [1200, 800], "camera": {"yaw": -70, "pitch": 18, "fit": true}}));
        eprintln!("export fit: {r:?}");
    }
}
