//! Ease-of-use walkthrough of the shell job (fork only, round 35): a ribbed panel from STEP to a
//! result picture as a new user would do it, a capture of the window after each step to
//! `FC_UX_DIR`.

use serde_json::{Value, json};

use crate::ModelApp;
use crate::capture::CaptureSize;
use fieldcraft_engine::Session;

fn shot(app: &mut ModelApp, dir: &str, name: &str) {
    let size = CaptureSize { width: 1500.0, height: 940.0, scale: 1.0 };
    let path = format!("{dir}/{name}.png");
    let r = crate::control::capture_to(app, size, Some(&path));
    let status = app.status.as_ref().map(|s| format!("{} (error {}, warning {})", s.text, s.error, s.warning)).unwrap_or_default();
    eprintln!("SHOT {name}: {r} | status: {status}");
}

fn step(dir: &str, name: &str, commands: Value) -> String {
    let design = format!("{dir}/{name}.solidcraft");
    std::fs::write(&design, fieldcraft_geometry::script_design(&json!({"commands": commands}).to_string()).unwrap()).unwrap();
    let mut s = Session::default();
    s.execute("geometry.open", &json!({"path": design})).unwrap();
    let path = format!("{dir}/{name}.step");
    s.execute("geometry.export.step", &json!({"path": path})).unwrap();
    path
}

fn run(app: &mut ModelApp, what: &str, id: &str, p: Value) -> Result<Value, String> {
    let t = std::time::Instant::now();
    let r = app.run(id, p.clone());
    let secs = t.elapsed().as_secs_f64();
    match &r {
        Ok(v) => eprintln!("RUN {what} ({secs:.1} s): {id} ok {}", v.to_string().chars().take(700).collect::<String>()),
        Err(e) => eprintln!("RUN {what} ({secs:.1} s): {id} {p} FAILED: {e}"),
    }
    r
}

/// Click the Stages dock's Next, as a new user does.
fn stage(app: &mut ModelApp) {
    let next = app.setup_stages().iter().find(|s| s.status == fieldcraft_engine::progress::Status::Next).map(|s| (s.label, s.command));
    eprintln!("STAGE next {next:?}");
    if let Some((_, command)) = next {
        let _ = app.start(command);
    }
}

#[test]
#[ignore = "fork-only walkthrough"]
fn shell_walkthrough() {
    let Ok(dir) = std::env::var("FC_UX_DIR") else { return };
    let mut script =
        vec![json!({"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 200, "width": 150, "height": 4, "body_name": "Panel"}})];
    for y in [35.0, 73.5, 112.0] {
        script.push(json!({"command": "solid.box", "params": {"corner": [0.0, y, 4.0], "length": 200, "width": 3, "height": 30, "operation": "join", "targets": ["Panel"]}}));
    }
    let path = step(&dir, "panel", Value::Array(script));
    let mut app = ModelApp::new(Session::default());
    let _ = run(&mut app, "units", "model.units", json!({"system": "mm-t-s-N-MPa"}));
    let _ = run(&mut app, "import", "geometry.open", json!({"path": path}));
    shot(&mut app, &dir, "01-imported");
    // The Activity card's next step, as a new user clicks it (Midsurface, when it says why).
    let follow = app.feed.newest().next().map(|e| (e.line.clone(), e.follow));
    eprintln!("FOLLOW after open: {follow:?}");
    if let Some((_, crate::study::Follow::Tool(tool))) = follow {
        let _ = app.start(tool);
    } else {
        app.open_form("geometry.midsurface", json!({}));
    }
    shot(&mut app, &dir, "02-midsurface-form");
    app.close_dialog();
    let mid = run(&mut app, "midsurface", "geometry.midsurface", json!({"name": "Mid", "body": "Panel"})).unwrap_or_default();
    shot(&mut app, &dir, "03-midsurface");
    stage(&mut app);
    shot(&mut app, &dir, "04-shell-form");
    app.close_dialog();
    let _ = run(&mut app, "shell mesh", "mesh.shell", json!({"size": 6, "kind": "quad4", "body": "Panel/Mid"}));
    shot(&mut app, &dir, "05-shell-mesh");
    let _ = run(
        &mut app,
        "material",
        "model.material.create",
        json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}, "density": 7.85e-9}),
    );
    stage(&mut app);
    shot(&mut app, &dir, "06-section-form");
    app.close_dialog();
    let _ = run(&mut app, "sections", "model.section.midsurface", json!({}));
    shot(&mut app, &dir, "07-sections");
    // Supports along the plate's two short edges, the load as pressure on the plate.
    let plate: Vec<Value> = mid["sheets"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter(|s| s["thickness"].as_f64().is_some_and(|t| (t - 4.0).abs() < 1e-6))
        .flat_map(|s| s["faces"].as_array().cloned().unwrap_or_default())
        .map(|f| json!({"body": "Panel/Mid", "face": f}))
        .collect();
    let _ = run(&mut app, "plate set", "model.set.create", json!({"name": "plate", "geometry": plate}));
    let k = fieldcraft_engine::units::geometry().to_si(fieldcraft_model::units::Quantity::Length, 1.0).unwrap_or(f64::NAN);
    let ends: Vec<u32> =
        app.session.model.nodes().iter().filter(|(_, n)| n.xyz[0].abs() < 1e-9 || (n.xyz[0] - 200.0 * k).abs() < 1e-9).map(|(l, _)| *l).collect();
    let _ = run(&mut app, "ends set", "model.set.create", json!({"name": "ends", "nodes": ends}));
    app.open_form("model.boundary_condition.create", json!({}));
    shot(&mut app, &dir, "08-bc-form");
    app.close_dialog();
    let _ = run(&mut app, "bc", "model.boundary_condition.create", json!({"name": "Held", "type": "fixed", "target": {"set": "ends"}}));
    app.open_form("model.load.create", json!({}));
    shot(&mut app, &dir, "09-load-form");
    app.close_dialog();
    let tried = run(
        &mut app,
        "pressure on the plate's faces",
        "model.load.create",
        json!({"name": "P0", "type": "pressure", "set": "plate", "magnitude": 0.05}),
    );
    if tried.is_ok() {
        let _ = run(&mut app, "check", "model.check", json!({}));
        let _ = run(&mut app, "drop it", "model.load.delete", json!({"name": "P0"}));
    }
    // The workaround: the plate's shell elements' top faces as element faces.
    let elements: Vec<u32> = app.session.model.resolve_set("plate").map(|r| r.elements.into_iter().collect()).unwrap_or_default();
    let faces: Vec<Value> = elements.iter().map(|e| json!({"element": e, "face": 1})).collect();
    let _ = run(&mut app, "plate faces set", "model.set.create", json!({"name": "plate_faces", "faces": faces}));
    let _ = run(&mut app, "pressure", "model.load.create", json!({"name": "P", "type": "pressure", "set": "plate_faces", "magnitude": 0.05}));
    shot(&mut app, &dir, "10-loads-shown");
    // Round 37: colour by section, and a section forgotten.
    if run(&mut app, "colour by section", "view.color", json!({"by": "section"})).is_ok() {
        shot(&mut app, &dir, "10b-by-section");
        let _ = run(&mut app, "forget the ribs", "model.section.delete", json!({"name": "Mid_t3mm"}));
        shot(&mut app, &dir, "10c-forgotten-section");
        let _ = run(&mut app, "undo", "edit.undo", json!({}));
        let _ = run(&mut app, "colour by type", "view.color", json!({"by": "type"}));
    }
    let _ = run(
        &mut app,
        "step",
        "model.step.create",
        json!({"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": ["Held"], "loads": ["P"]}),
    );
    let _ = run(&mut app, "check", "model.check", json!({}));
    let _ = run(&mut app, "solve", "solve.static", json!({}));
    shot(&mut app, &dir, "11-solved");
    let _ = run(&mut app, "von mises", "results.contour", json!({"step": "Load", "field": "von_mises"}));
    shot(&mut app, &dir, "12-von-mises");
    let _ = run(&mut app, "displacement", "results.contour", json!({"step": "Load", "field": "displacement"}));
    shot(&mut app, &dir, "13-displacement");
    let _ = run(&mut app, "image", "view.image.save", json!({"path": format!("{dir}/14-saved-image.png"), "size": [1600, 1000]}));
    // Round 43: the client picture, von Mises on the deformed shape, symbols hidden.
    let _ = run(&mut app, "von mises", "results.contour", json!({"step": "Load", "field": "von_mises"}));
    let _ = run(&mut app, "deformed", "results.deformed", json!({"step": "Load", "show": true}));
    let _ =
        run(&mut app, "hide symbols", "view.hide", json!({"items": [{"kind": "load", "name": "P"}, {"kind": "boundary_condition", "name": "Held"}]}));
    shot(&mut app, &dir, "15-client-view");
    let _ = run(&mut app, "image", "view.image.save", json!({"path": format!("{dir}/16-client-picture.png"), "size": [1600, 1000]}));
}

/// Round 37: a two-body assembly (a base plate and a post, tet10, steel and aluminium) clamped
/// under the base with a push on the post's top: its symbols, and its colours by section.
#[test]
#[ignore = "fork-only walkthrough"]
fn assembly_looks() {
    let Ok(dir) = std::env::var("FC_UX_DIR") else { return };
    let script = json!([
        {"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 120, "width": 80, "height": 10, "body_name": "Base"}},
        {"command": "solid.box", "params": {"corner": [50, 30, 10], "length": 20, "width": 20, "height": 60, "body_name": "Post"}},
    ]);
    let path = step(&dir, "assembly", script);
    let mut app = ModelApp::new(Session::default());
    let _ = run(&mut app, "units", "model.units", json!({"system": "mm-t-s-N-MPa"}));
    let _ = run(&mut app, "import", "geometry.open", json!({"path": path}));
    let _ = run(&mut app, "mesh", "mesh.tet.generate", json!({"size": 6, "order": "quadratic"}));
    for (name, e) in [("Steel", 210000), ("Alu", 70000)] {
        let _ =
            run(&mut app, "material", "model.material.create", json!({"name": name, "elastic": {"type": "isotropic", "young": e, "poisson": 0.3}}));
    }
    for (body, mat) in [("Base", "Steel"), ("Post", "Alu")] {
        let _ = run(&mut app, "set", "model.set.create", json!({"name": body.to_lowercase(), "geometry": [{"body": body}]}));
        let _ = run(
            &mut app,
            "section",
            "model.section.create",
            json!({"name": format!("{body}_{mat}"), "set": body.to_lowercase(), "material": mat, "kind": {"type": "solid"}}),
        );
    }
    let k = fieldcraft_engine::units::geometry().to_si(fieldcraft_model::units::Quantity::Length, 1.0).unwrap_or(f64::NAN);
    let at = |app: &ModelApp, z: f64| -> Vec<u32> {
        app.session.model.nodes().iter().filter(|(_, n)| (n.xyz[2] - z * k).abs() < 1e-9).map(|(l, _)| *l).collect()
    };
    let (bottom, top) = (at(&app, 0.0), at(&app, 70.0));
    let _ = run(&mut app, "bottom", "model.set.create", json!({"name": "bottom", "nodes": bottom}));
    let _ = run(&mut app, "top", "model.set.create", json!({"name": "top", "nodes": top}));
    let _ = run(&mut app, "clamp", "model.boundary_condition.create", json!({"name": "Clamp", "type": "fixed", "target": {"set": "bottom"}}));
    let _ = run(&mut app, "push", "model.load.create", json!({"name": "Push", "type": "force", "target": {"set": "top"}, "vector": [1000, 0, 0]}));
    shot(&mut app, &dir, "a1-assembly");
    if run(&mut app, "colour by section", "view.color", json!({"by": "section"})).is_ok() {
        shot(&mut app, &dir, "a2-assembly-by-section");
        let _ = run(&mut app, "image", "view.image.save", json!({"path": format!("{dir}/a3-assembly-saved.png"), "size": [1600, 1000]}));
    }
}

/// Round 41: the messy bracket (`FC_STEP`) before and after Fit Bodies and Remove Body, in the
/// window with Check Geometry's findings.
#[test]
#[ignore = "fork-only walkthrough"]
fn cleanup_looks() {
    let (Ok(dir), Ok(path)) = (std::env::var("FC_UX_DIR"), std::env::var("FC_STEP")) else { return };
    let mut app = ModelApp::new(Session::default());
    let _ = run(&mut app, "units", "model.units", json!({"system": "mm-t-s-N-MPa"}));
    let _ = run(&mut app, "import", "geometry.open", json!({"path": path}));
    let _ = run(&mut app, "check", "geometry.check", json!({}));
    shot(&mut app, &dir, "c1-messy-checked");
    let _ = run(&mut app, "fit bracket", "geometry.bodies.fit", json!({"body": "Bracket", "to": "Base"}));
    let _ = run(&mut app, "fit rib", "geometry.bodies.fit", json!({"body": "Rib", "to": "Bracket"}));
    let _ = run(&mut app, "remove", "geometry.body.remove", json!({"bodies": ["Bracket copy", "Bolt", "Speck"]}));
    let _ = run(&mut app, "check", "geometry.check", json!({}));
    shot(&mut app, &dir, "c2-fitted-checked");
}

/// Round 43: from solved to a picture for a client, on the rack (`FC_STEP`, the 87-body rack the
/// engine's `job_rack` writes) as a user does it in the window: each step a capture, its clicks
/// counted in the log (`CLICKS`).
#[test]
#[ignore = "fork-only walkthrough"]
fn results_looks() {
    let (Ok(dir), Ok(path)) = (std::env::var("FC_UX_DIR"), std::env::var("FC_STEP")) else { return };
    let mut app = ModelApp::new(Session::default());
    let _ = run(&mut app, "units", "model.units", json!({"system": "mm-t-s-N-MPa"}));
    let _ = run(&mut app, "import", "geometry.open", json!({"path": path}));
    let _ = run(&mut app, "check", "geometry.check", json!({}));
    let _ = run(&mut app, "remove", "geometry.body.remove", json!({"bodies": ["Washer1 copy", "Speck"]}));
    let _ = run(&mut app, "fit all", "geometry.bodies.fit", json!({"all": true}));
    let _ = run(&mut app, "auto hex", "mesh.hex.auto", json!({"size": 8, "order": 2}));
    let _ = run(
        &mut app,
        "material",
        "model.material.create",
        json!({"name": "S355", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}, "density": 7.85e-9}),
    );
    let bodies: Vec<Value> = app.session.design.as_ref().map(|d| d.bodies.iter().map(|b| json!({"body": b.name})).collect()).unwrap_or_default();
    let _ = run(&mut app, "parts", "model.set.create", json!({"name": "parts", "geometry": bodies}));
    let _ = run(&mut app, "section", "model.section.create", json!({"name": "Solid", "set": "parts", "material": "S355", "kind": {"type": "solid"}}));
    let face = |app: &ModelApp, body: &str, down: bool| -> String {
        let Some(b) = app.session.design.as_ref().and_then(|d| d.body(body)) else { return String::new() };
        let Ok(surfaces) = b.face_surfaces() else { return String::new() };
        b.faces()
            .iter()
            .zip(surfaces)
            .find(|(_, x)| matches!(x, Some(fieldcraft_geometry::FaceSurface::Plane { normal, .. }) if if down { normal[2] < -0.9 } else { normal[2] > 0.9 }))
            .map(|(f, _)| f.name.clone())
            .unwrap_or_default()
    };
    let (under, top) = (face(&app, "Base", true), face(&app, "Beam0", false));
    let _ = run(&mut app, "underside", "geometry.faces.similar", json!({"body": "Base", "face": under, "set": "under"}));
    let _ = run(&mut app, "beam tops", "geometry.faces.similar", json!({"body": "Beam0", "face": top, "set": "top", "like": "near"}));
    let _ = run(&mut app, "support", "model.boundary_condition.create", json!({"name": "Held", "type": "fixed", "target": {"set": "under"}}));
    let _ = run(&mut app, "load", "model.load.create", json!({"name": "Load", "type": "force", "target": {"set": "top"}, "vector": [0, 0, -20000]}));
    let _ = run(
        &mut app,
        "step",
        "model.step.create",
        json!({"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": ["Held"], "loads": ["Load"]}),
    );
    let _ = run(&mut app, "solve", "solve.static", json!({}));
    eprintln!("CLICKS solve: 1 (Solve)");
    shot(&mut app, &dir, "r1-solved");
    let r = run(&mut app, "von mises", "results.contour", json!({"step": "Load", "field": "von_mises"})).unwrap_or_default();
    eprintln!("CLICKS contour: 2 (Results › Contours, then Von Mises)");
    shot(&mut app, &dir, "r2-von-mises");
    // Round 43: the reply says when a few nodes set the legend; follow it.
    if r.get("most").is_some() {
        let _ = run(&mut app, "spread the colours", "results.contour", json!({"step": "Load", "field": "von_mises", "range": "most"}));
        eprintln!("CLICKS spread: 1 (Legend max: most)");
        shot(&mut app, &dir, "r2b-spread");
    }
    let _ = run(&mut app, "deformed", "results.deformed", json!({"step": "Load", "show": true}));
    eprintln!("CLICKS deformed: 1");
    shot(&mut app, &dir, "r3-deformed");
    let _ = run(
        &mut app,
        "hide loads",
        "view.hide",
        json!({"items": [{"kind": "load", "name": "Load"}, {"kind": "boundary_condition", "name": "Held"}]}),
    );
    eprintln!("CLICKS hide symbols: 2");
    shot(&mut app, &dir, "r4-clean");
    let _ = run(&mut app, "image", "view.image.save", json!({"path": format!("{dir}/r5-saved-image.png"), "size": [1600, 1000]}));
    eprintln!("CLICKS save image: 3 (Save Image, a name, Save)");
}

/// Round 46: the four contour colour schemes on one bracket, for Mickey to compare: a saved
/// picture each (with its key), and the window in each.
#[test]
#[ignore = "fork-only walkthrough"]
fn colour_schemes() {
    let Ok(dir) = std::env::var("FC_UX_DIR") else { return };
    let path = step(
        &dir,
        "scheme-bracket",
        json!([
            {"command": "sketch.create", "params": {"plane": "XZ", "name": "Profile"}},
            {"command": "sketch.line", "params": {"points": [[0, 0], [80, 0], [80, 10], [10, 10], [10, 90], [0, 90]], "closed": true}},
            {"command": "sketch.finish", "params": {}},
            {"command": "solid.extrude", "params": {"distance": 50, "body_name": "Bracket"}},
        ]),
    );
    let mut app = ModelApp::new(Session::default());
    let _ = run(&mut app, "units", "model.units", json!({"system": "mm-t-s-N-MPa"}));
    let _ = run(&mut app, "import", "geometry.open", json!({"path": path}));
    let faces = |app: &ModelApp, want: &dyn Fn([f64; 3], [f64; 3]) -> bool| -> Vec<Value> {
        let b = &app.session.design.as_ref().unwrap().bodies[0];
        b.faces()
            .iter()
            .zip(b.face_surfaces().unwrap())
            .filter(|(_, x)| matches!(x, Some(fieldcraft_geometry::FaceSurface::Plane { normal, point }) if want(*normal, *point)))
            .map(|(f, _)| json!({"body": b.name, "face": f.name}))
            .collect()
    };
    let back = faces(&app, &|n, p| n[0] < -0.9 && p[0].abs() < 1e-6);
    let tip = faces(&app, &|n, p| n[0] > 0.9 && (p[0] - 80.0).abs() < 1e-6);
    let _ = run(&mut app, "mesh", "mesh.tet.generate", json!({"size": 4, "order": "quadratic"}));
    let _ = run(
        &mut app,
        "material",
        "model.material.create",
        json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}}),
    );
    let _ = run(&mut app, "all", "model.set.create", json!({"name": "all", "geometry": [{"body": "Bracket"}]}));
    let _ = run(&mut app, "section", "model.section.create", json!({"name": "S", "set": "all", "material": "Steel", "kind": {"type": "solid"}}));
    let _ = run(&mut app, "back", "model.set.create", json!({"name": "back", "geometry": back}));
    let _ = run(&mut app, "tip", "model.set.create", json!({"name": "tip", "geometry": tip}));
    let _ = run(&mut app, "held", "model.boundary_condition.create", json!({"name": "Held", "type": "fixed", "target": {"set": "back"}}));
    let _ = run(&mut app, "load", "model.load.create", json!({"name": "Load", "type": "force", "target": {"set": "tip"}, "vector": [0, 0, -2000]}));
    let _ = run(
        &mut app,
        "step",
        "model.step.create",
        json!({"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": ["Held"], "loads": ["Load"]}),
    );
    let _ = run(&mut app, "solve", "solve.static", json!({}));
    let _ = run(&mut app, "von mises", "results.contour", json!({"step": "Load", "field": "von_mises"}));
    let _ = run(&mut app, "deformed", "results.deformed", json!({"step": "Load", "show": true}));
    let _ = run(&mut app, "hide", "view.hide", json!({"items": [{"kind": "load", "name": "Load"}, {"kind": "boundary_condition", "name": "Held"}]}));
    for (k, scheme) in ["rainbow", "grey", "heat", "cool_warm"].iter().enumerate() {
        let _ = run(&mut app, "scheme", "results.colors", json!({"scheme": scheme}));
        shot(&mut app, &dir, &format!("s{}-{scheme}-window", k + 1));
        let _ = run(&mut app, "image", "view.image.save", json!({"path": format!("{dir}/s{}-{scheme}-picture.png", k + 1), "size": [1200, 800]}));
    }
}

fn cyl(base: [f64; 3], r: f64, h: f64, axis: &str, op: &str, name: Option<&str>) -> Value {
    let mut p = json!({"base": base, "radius": r, "height": h, "axis": axis});
    match name {
        Some(n) => p["body_name"] = json!(n),
        None => {
            p["operation"] = json!(op);
            p["targets"] = json!(["Part"]);
        }
    }
    json!({"command": "solid.cylinder", "params": p})
}

fn bx(corner: [f64; 3], size: [f64; 3], name: &str, op: Option<&str>) -> Value {
    let mut p = json!({"corner": corner, "length": size[0], "width": size[1], "height": size[2]});
    match op {
        Some(op) => {
            p["operation"] = json!(op);
            p["targets"] = json!([name]);
        }
        None => p["body_name"] = json!(name),
    }
    json!({"command": "solid.box", "params": p})
}

/// The faces of body `body` whose surface `want` picks.
fn faces_where(app: &ModelApp, body: &str, want: &dyn Fn(&fieldcraft_geometry::FaceSurface) -> bool) -> Vec<Value> {
    let Some(b) = app.session.design.as_ref().and_then(|d| d.body(body)) else { return Vec::new() };
    let Ok(surfaces) = b.face_surfaces() else { return Vec::new() };
    b.faces().iter().zip(surfaces).filter(|(_, x)| x.as_ref().is_some_and(want)).map(|(f, _)| json!({"body": body, "face": f.name})).collect()
}

fn plane(want: impl Fn([f64; 3], [f64; 3]) -> bool) -> impl Fn(&fieldcraft_geometry::FaceSurface) -> bool {
    move |x| matches!(x, fieldcraft_geometry::FaceSurface::Plane { normal, point } if want(*normal, *point))
}

fn opened(dir: &str, name: &str, script: Value) -> ModelApp {
    let path = step(dir, name, script);
    let mut app = ModelApp::new(Session::default());
    let _ = run(&mut app, "units", "model.units", json!({"system": "mm-t-s-N-MPa"}));
    let _ = run(&mut app, "import", "geometry.open", json!({"path": path}));
    app
}

fn steel(app: &mut ModelApp, bodies: &[&str]) {
    let _ =
        run(app, "material", "model.material.create", json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}}));
    let all: Vec<Value> = bodies.iter().map(|b| json!({"body": b})).collect();
    let _ = run(app, "all", "model.set.create", json!({"name": "all", "geometry": all}));
    let _ = run(app, "section", "model.section.create", json!({"name": "Steel_solid", "set": "all", "material": "Steel", "kind": {"type": "solid"}}));
}

/// Round 47: a before and an after picture of each later tool, on parts an engineer knows.
#[test]
#[ignore = "fork-only walkthrough"]
fn later_tools() {
    let Ok(dir) = std::env::var("FC_UX_DIR") else { return };
    let only = std::env::var("FC_TOOL").unwrap_or_default();
    let want = |t: &str| only.is_empty() || only == t;
    // Auto Hex, wall sweep: a pipe tee. Before, tetrahedra; after, bricks through the wall.
    if want("tee") {
        let tee = json!([
            cyl([-60.0, 0.0, 0.0], 20.0, 120.0, "X", "", Some("Part")),
            cyl([0.0, 0.0, 0.0], 20.0, 60.0, "Z", "join", None),
            cyl([-61.0, 0.0, 0.0], 16.0, 122.0, "X", "cut", None),
            cyl([0.0, 0.0, 0.0], 16.0, 61.0, "Z", "cut", None),
        ]);
        let mut app = opened(&dir, "tee", tee.clone());
        let _ = run(&mut app, "tet", "mesh.tet.generate", json!({"size": 4, "order": "quadratic"}));
        shot(&mut app, &dir, "t1-tee-before-tet");
        let mut app = opened(&dir, "tee2", tee);
        let _ = run(&mut app, "auto", "mesh.hex.auto", json!({"size": 4, "order": 2}));
        shot(&mut app, &dir, "t2-tee-after-auto-hex");
    }
    // Auto Hex, revolved with wedge15 on the axis: a stepped shaft with shoulder fillets.
    if want("shaft") {
        let shaft = json!([
            cyl([0.0, 0.0, 0.0], 10.0, 40.0, "Z", "", Some("Part")),
            cyl([0.0, 0.0, 40.0], 15.0, 40.0, "Z", "join", None),
            cyl([0.0, 0.0, 80.0], 10.0, 30.0, "Z", "join", None),
            {"command": "solid.fillet", "params": {"edges": [[10, 0, 40], [10, 0, 80]], "radius": 2}},
        ]);
        for (name, mesher, params) in [
            ("h1-shaft-before-tet", "mesh.tet.generate", json!({"size": 3, "order": "quadratic"})),
            ("h2-shaft-after-auto-hex", "mesh.hex.auto", json!({"size": 3, "order": 2})),
        ] {
            let mut app = opened(&dir, name, shaft.clone());
            let _ = run(&mut app, "mesh", mesher, params);
            shot(&mut app, &dir, name);
        }
    }
    // Join Bodies: a welded bracket of three plates.
    if want("join") {
        let script = json!([
            bx([0.0, 0.0, 0.0], [120.0, 80.0, 12.0], "Base", None),
            bx([55.0, 0.0, 12.0], [10.0, 80.0, 100.0], "Upright", None),
            bx([65.0, 35.0, 12.0], [40.0, 10.0, 40.0], "Rib", None),
        ]);
        let mut app = opened(&dir, "welded", script);
        steel(&mut app, &["Base", "Upright", "Rib"]);
        let under = faces_where(&app, "Base", &plane(|n, p| n[2] < -0.9 && p[2].abs() < 1e-6));
        let top = faces_where(&app, "Upright", &plane(|n, p| n[2] > 0.9 && (p[2] - 112.0).abs() < 1e-6));
        let _ = run(&mut app, "under", "model.set.create", json!({"name": "under", "geometry": under}));
        let _ = run(&mut app, "top", "model.set.create", json!({"name": "top", "geometry": top}));
        let _ = run(&mut app, "held", "model.boundary_condition.create", json!({"name": "Held", "type": "fixed", "target": {"set": "under"}}));
        let _ =
            run(&mut app, "push", "model.load.create", json!({"name": "Push", "type": "force", "target": {"set": "top"}, "vector": [2000, 0, 0]}));
        let _ = run(&mut app, "check", "geometry.check", json!({}));
        shot(&mut app, &dir, "j1-welded-before-three-parts");
        let _ = run(&mut app, "join", "geometry.bodies.join", json!({"bodies": ["Base", "Upright", "Rib"], "into": "Base", "name": "Bracket"}));
        let _ = run(&mut app, "mesh", "mesh.tet.generate", json!({"size": 5, "order": "quadratic"}));
        shot(&mut app, &dir, "j2-welded-after-one-body-meshed");
    }
    // Refine Here: an L bracket solved at the default size, then refined at its peak.
    if want("refine") {
        let script = json!([
            {"command": "sketch.create", "params": {"plane": "XY", "name": "Profile"}},
            {"command": "sketch.line", "params": {"points": [[0, 0], [60, 0], [60, 8], [8, 8], [8, 50], [0, 50]], "closed": true}},
            {"command": "sketch.finish", "params": {}},
            {"command": "solid.extrude", "params": {"distance": 40, "body_name": "Part"}},
            {"command": "solid.fillet", "params": {"edges": [[8, 8, 20]], "radius": 4}},
        ]);
        let mut app = opened(&dir, "lbracket", script);
        steel(&mut app, &["Part"]);
        let back = faces_where(&app, "Part", &plane(|n, p| n[0] < -0.9 && p[0].abs() < 1e-6));
        let tip = faces_where(&app, "Part", &plane(|n, p| n[0] > 0.9 && (p[0] - 60.0).abs() < 1e-6));
        let _ = run(&mut app, "back", "model.set.create", json!({"name": "back", "geometry": back}));
        let _ = run(&mut app, "tip", "model.set.create", json!({"name": "tip", "geometry": tip}));
        let _ = run(&mut app, "held", "model.boundary_condition.create", json!({"name": "Held", "type": "fixed", "target": {"set": "back"}}));
        let _ =
            run(&mut app, "push", "model.load.create", json!({"name": "Push", "type": "force", "target": {"set": "tip"}, "vector": [0, -1000, 0]}));
        let _ = run(&mut app, "mesh", "mesh.tet.generate", json!({"order": "quadratic"}));
        let _ = run(
            &mut app,
            "step",
            "model.step.create",
            json!({"name": "Load", "procedure": {"type": "static"}, "loads": ["Push"], "boundary_conditions": ["Held"]}),
        );
        let _ = run(&mut app, "solve", "solve.static", json!({}));
        let _ = run(&mut app, "contour", "results.contour", json!({"step": "Load", "field": "von_mises"}));
        let _ = run(&mut app, "no symbols", "results.deformed", json!({"show": false}));
        shot(&mut app, &dir, "r1-bracket-before-default-mesh");
        let _ = run(&mut app, "refine", "mesh.refine.here", json!({"step": "Load"}));
        let _ = run(&mut app, "contour", "results.contour", json!({"step": "Load", "field": "von_mises"}));
        let _ = run(&mut app, "no symbols", "results.deformed", json!({"show": false}));
        shot(&mut app, &dir, "r2-bracket-after-refine-here");
    }
    // Select Similar Faces: a flange; one bolt hole picked, then all six.
    if want("similar") {
        let mut script = vec![
            cyl([0.0, 0.0, 0.0], 50.0, 12.0, "Z", "", Some("Part")),
            cyl([0.0, 0.0, 12.0], 25.0, 25.0, "Z", "join", None),
            cyl([0.0, 0.0, -1.0], 15.0, 40.0, "Z", "cut", None),
        ];
        for k in 0..6 {
            let a = std::f64::consts::PI / 3.0 * f64::from(k);
            script.push(cyl([38.0 * a.cos(), 38.0 * a.sin(), -1.0], 5.0, 14.0, "Z", "cut", None));
        }
        let mut app = opened(&dir, "flange", Value::Array(script));
        let hole = faces_where(
            &app,
            "Part",
            &|x| matches!(x, fieldcraft_geometry::FaceSurface::Cylinder { origin, radius, .. } if (*radius - 5.0).abs() < 1e-6 && (origin[0] - 38.0).abs() < 1e-3 && origin[1].abs() < 1e-3),
        );
        let first = hole.first().cloned().unwrap_or_default();
        let _ = run(&mut app, "one", "model.set.create", json!({"name": "picked", "geometry": hole}));
        app.selected = Some((crate::browser::Def::Set, "picked".into()));
        shot(&mut app, &dir, "s1-flange-before-one-hole");
        let mut p = first.clone();
        p["set"] = json!("holes");
        let _ = run(&mut app, "similar", "geometry.faces.similar", p);
        app.selected = Some((crate::browser::Def::Set, "holes".into()));
        shot(&mut app, &dir, "s2-flange-after-similar-faces");
    }
}

/// A few frames of the window as it runs (its logic too, which keeps the session's camera the
/// viewport's), at the size the captures use.
fn live_frames(app: &mut ModelApp) {
    let ctx = egui::Context::default();
    for _ in 0..8 {
        let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1500.0, 940.0))), ..Default::default() };
        let mut out = ctx.run_ui(raw, |ui| {
            app.logic(ui.ctx());
            app.ui(ui);
        });
        out.textures_delta.clear();
    }
}

/// Round 51: saved report pictures of three shapes (a long thin bar, a flat plate, a compact
/// block), solved, in each colour scheme, framed as the viewport's free part (after) and by the
/// viewport's camera alone (before).
#[test]
#[ignore = "fork-only walkthrough"]
fn report_framing() {
    let Ok(dir) = std::env::var("FC_UX_DIR") else { return };
    let shapes = [("bar", [400.0, 20.0, 20.0]), ("plate", [200.0, 150.0, 5.0]), ("block", [60.0, 50.0, 40.0])];
    for (name, [l, w, h]) in shapes {
        let script = json!([bx([0.0, 0.0, 0.0], [l, w, h], "Part", None)]);
        let mut app = opened(&dir, &format!("frame-{name}"), script);
        steel(&mut app, &["Part"]);
        let back = faces_where(&app, "Part", &plane(|n, p| n[0] < -0.9 && p[0].abs() < 1e-6));
        let tip = faces_where(&app, "Part", &plane(move |n, p| n[0] > 0.9 && (p[0] - l).abs() < 1e-6));
        let _ = run(&mut app, "back", "model.set.create", json!({"name": "back", "geometry": back}));
        let _ = run(&mut app, "tip", "model.set.create", json!({"name": "tip", "geometry": tip}));
        let _ = run(&mut app, "held", "model.boundary_condition.create", json!({"name": "Held", "type": "fixed", "target": {"set": "back"}}));
        let _ =
            run(&mut app, "push", "model.load.create", json!({"name": "Push", "type": "force", "target": {"set": "tip"}, "vector": [0, 0, -200]}));
        let _ = run(&mut app, "mesh", "mesh.tet.generate", json!({"order": "quadratic"}));
        let _ = run(
            &mut app,
            "step",
            "model.step.create",
            json!({"name": "Load", "procedure": {"type": "static"}, "loads": ["Push"], "boundary_conditions": ["Held"]}),
        );
        let _ = run(&mut app, "solve", "solve.static", json!({}));
        let _ = run(&mut app, "contour", "results.contour", json!({"step": "Load", "field": "von_mises"}));
        // One frame of the window, so the viewport has its size and panels.
        shot(&mut app, &dir, &format!("frame-{name}-window"));
        live_frames(&mut app);
        eprintln!("VIEWPART {:?} CAMERA {:?}", app.session.view_part, app.session.camera.as_ref().map(|c| (c.at.distance, c.target.clone())));
        for scheme in fieldcraft_render::contour::Scheme::ALL {
            let _ = run(&mut app, "scheme", "results.colors", json!({"scheme": scheme.id()}));
            let after = format!("{dir}/frame-{name}-{}-after.png", scheme.id());
            let _ = run(&mut app, "image", "view.image.save", json!({"path": after, "size": [1600, 1000]}));
            if scheme == fieldcraft_render::contour::Scheme::Rainbow {
                let part = app.session.view_part.take();
                let before = format!("{dir}/frame-{name}-before.png");
                let _ = run(&mut app, "image", "view.image.save", json!({"path": before, "size": [1600, 1000]}));
                app.session.view_part = part;
            }
        }
    }
}

/// Round 52: where the Activity card lands under a long result panel, in live frames, at a
/// desktop and a laptop size.
#[test]
#[ignore = "fork-only probe"]
fn activity_card_place() {
    let (Ok(dir), Ok(path)) = (std::env::var("FC_UX_DIR"), std::env::var("FC_STEP")) else { return };
    for (w, h) in [(1500.0, 940.0), (1366.0, 768.0)] {
        let mut app = ModelApp::new(Session::default());
        let _ = run(&mut app, "import", "geometry.open", json!({"path": path}));
        let _ = run(&mut app, "check", "geometry.check", json!({"size": 8}));
        let ctx = egui::Context::default();
        for _ in 0..8 {
            let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, h))), ..Default::default() };
            let mut out = ctx.run_ui(raw, |ui| {
                app.logic(ui.ctx());
                app.ui(ui);
            });
            out.textures_delta.clear();
        }
        let mut keys: Vec<_> = app
            .layout
            .iter()
            .filter(|(k, _)| k.contains("study") || k.contains("context") || k.contains("panel"))
            .map(|(k, r)| format!("{k}={:.0},{:.0}..{:.0},{:.0}", r.min.x, r.min.y, r.max.x, r.max.y))
            .collect();
        keys.sort();
        eprintln!("SIZE {w}x{h}: {}", keys.join(" | "));
        let size = crate::capture::CaptureSize { width: w, height: h, scale: 1.0 };
        let _ = crate::control::capture_to(&mut app, size, Some(&format!("{dir}/activity-{w}x{h}.png")));
    }
}

/// Round 66: how the main window looks on four jobs (a bracket, a ribbed shell panel, a portal
/// frame of beams, the 85-body rack from `FC_RACK` if given) at a laptop and a large size, at
/// each stage: opened, meshed, solved with contours, with element edges over the contours, and
/// deformed. Pictures `looks-<job>-<stage>-<size>.png` in `FC_UX_DIR`.
#[test]
#[ignore = "fork-only walkthrough"]
fn looks_walk() {
    let Ok(dir) = std::env::var("FC_UX_DIR") else { return };
    let only = std::env::var("FC_LOOKS").ok();
    let sizes = [("laptop", 1500.0, 940.0), ("large", 2560.0, 1440.0)];
    let shots = |app: &mut ModelApp, job: &str, stage: &str| {
        for (name, w, h) in sizes {
            // A few live frames at this size first, so panels and the camera settle as they do.
            let ctx = egui::Context::default();
            for _ in 0..6 {
                let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, h))), ..Default::default() };
                let mut out = ctx.run_ui(raw, |ui| {
                    app.logic(ui.ctx());
                    app.ui(ui);
                });
                out.textures_delta.clear();
            }
            let path = format!("{dir}/looks-{job}-{stage}-{name}.png");
            let r = crate::control::capture_to(app, CaptureSize { width: w, height: h, scale: 1.0 }, Some(&path));
            eprintln!("SHOT {job} {stage} {name}: {}", r.to_string().chars().take(160).collect::<String>());
        }
    };
    let results = |app: &mut ModelApp, job: &str, step: &str| {
        shots(app, job, "3-solved");
        let _ = run(app, "contour", "results.contour", json!({"step": step, "field": "von_mises"}));
        shots(app, job, "4-von-mises");
        let _ = run(app, "no edges", "view.style", json!({"style": "shaded"}));
        shots(app, job, "5-without-edges");
        let _ = run(app, "edges", "view.style", json!({"style": "shaded_edges"}));
        let _ = run(app, "deformed", "results.deformed", json!({"step": step, "show": true}));
        shots(app, job, "6-deformed");
    };
    let wants = |job: &str| only.as_deref().is_none_or(|o| o.split(',').any(|x| x == job));

    if wants("bracket") {
        // An L bracket with a hole in each leg, held at the upright's back, pushed down at the foot's end.
        let path = step(
            &dir,
            "looks-bracket",
            json!([
                bx([0.0, 0.0, 0.0], [120.0, 60.0, 10.0], "Bracket", None),
                bx([0.0, 0.0, 10.0], [10.0, 60.0, 80.0], "Bracket", Some("join")),
                json!({"command": "solid.cylinder", "params": {"base": [70, 30, -1], "radius": 8, "height": 12, "axis": "Z", "operation": "cut", "targets": ["Bracket"]}}),
                json!({"command": "solid.cylinder", "params": {"base": [-1, 30, 55], "radius": 8, "height": 12, "axis": "X", "operation": "cut", "targets": ["Bracket"]}}),
            ]),
        );
        let mut app = ModelApp::new(Session::default());
        let _ = run(&mut app, "units", "model.units", json!({"system": "mm-t-s-N-MPa"}));
        let _ = run(&mut app, "import", "geometry.open", json!({"path": path}));
        shots(&mut app, "bracket", "1-opened");
        steel(&mut app, &["Bracket"]);
        let back = faces_where(&app, "Bracket", &plane(|n, p| n[0] < -0.9 && p[0].abs() < 1e-6));
        let tip = faces_where(&app, "Bracket", &plane(|n, p| n[0] > 0.9 && (p[0] - 120.0).abs() < 1e-6));
        let _ = run(&mut app, "back", "model.set.create", json!({"name": "back", "geometry": back}));
        let _ = run(&mut app, "tip", "model.set.create", json!({"name": "tip", "geometry": tip}));
        let _ = run(&mut app, "held", "model.boundary_condition.create", json!({"name": "Held", "type": "fixed", "target": {"set": "back"}}));
        let _ =
            run(&mut app, "push", "model.load.create", json!({"name": "Push", "type": "force", "target": {"set": "tip"}, "vector": [0, 0, -2000]}));
        let _ = run(&mut app, "mesh", "mesh.tet.generate", json!({"order": "quadratic"}));
        shots(&mut app, "bracket", "2-meshed");
        let _ = run(
            &mut app,
            "step",
            "model.step.create",
            json!({"name": "Load", "procedure": {"type": "static"}, "loads": ["Push"], "boundary_conditions": ["Held"]}),
        );
        let _ = run(&mut app, "solve", "solve.static", json!({}));
        results(&mut app, "bracket", "Load");
    }

    if wants("shell") {
        let mut script = vec![bx([0.0, 0.0, 0.0], [200.0, 150.0, 4.0], "Panel", None)];
        for y in [35.0, 73.5, 112.0] {
            script.push(bx([0.0, y, 4.0], [200.0, 3.0, 30.0], "Panel", Some("join")));
        }
        let path = step(&dir, "looks-panel", Value::Array(script));
        let mut app = ModelApp::new(Session::default());
        let _ = run(&mut app, "units", "model.units", json!({"system": "mm-t-s-N-MPa"}));
        let _ = run(&mut app, "import", "geometry.open", json!({"path": path}));
        shots(&mut app, "shell", "1-opened");
        let _ = run(&mut app, "midsurface", "geometry.midsurface", json!({"name": "Mid", "body": "Panel"}));
        let _ = run(&mut app, "shell mesh", "mesh.shell", json!({"size": 6, "kind": "quad4", "body": "Panel/Mid"}));
        shots(&mut app, "shell", "2-meshed");
        let _ = run(
            &mut app,
            "material",
            "model.material.create",
            json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}, "density": 7.85e-9}),
        );
        let _ = run(&mut app, "sections", "model.section.midsurface", json!({}));
        let k = fieldcraft_engine::units::geometry().to_si(fieldcraft_model::units::Quantity::Length, 1.0).unwrap_or(f64::NAN);
        let ends: Vec<u32> = app.session.model.nodes().iter().filter(|(_, n)| n.xyz[0].abs() < 1e-9).map(|(l, _)| *l).collect();
        let far: Vec<u32> = app.session.model.nodes().iter().filter(|(_, n)| (n.xyz[0] - 200.0 * k).abs() < 1e-9).map(|(l, _)| *l).collect();
        let _ = run(&mut app, "ends", "model.set.create", json!({"name": "ends", "nodes": ends}));
        let _ = run(&mut app, "far", "model.set.create", json!({"name": "far", "nodes": far}));
        let _ = run(&mut app, "held", "model.boundary_condition.create", json!({"name": "Held", "type": "fixed", "target": {"set": "ends"}}));
        let _ =
            run(&mut app, "push", "model.load.create", json!({"name": "Push", "type": "force", "target": {"set": "far"}, "vector": [0, 0, -500]}));
        let _ = run(
            &mut app,
            "step",
            "model.step.create",
            json!({"name": "Load", "procedure": {"type": "static"}, "loads": ["Push"], "boundary_conditions": ["Held"]}),
        );
        let _ = run(&mut app, "solve", "solve.static", json!({}));
        results(&mut app, "shell", "Load");
    }

    if wants("frame") {
        let mut app = ModelApp::new(Session::default());
        let _ = run(&mut app, "units", "model.units", json!({"system": "m-kg-s-N-Pa"}));
        let _ = run(
            &mut app,
            "beam line",
            "mesh.member.line",
            json!({"points": [[0, 0, 0], [0, 0, 4], [6, 0, 4], [6, 0, 0]], "divisions": 8, "kind": "beam2", "height": "in_plane", "name": "Frame"}),
        );
        shots(&mut app, "frame", "2-meshed");
        let _ = run(
            &mut app,
            "material",
            "model.material.create",
            json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 2.1e11, "poisson": 0.3}, "density": 7850}),
        );
        let _ = run(
            &mut app,
            "section",
            "model.section.create",
            json!({"name": "IPE", "set": "Frame", "material": "Steel", "kind": {"type": "beam", "profile": {"type": "i", "height": 0.3, "width": 0.15, "web": 0.0071, "flange": 0.0107}, "orientation": [0, 0, 1]}}),
        );
        let _ = run(
            &mut app,
            "pin A",
            "model.boundary_condition.create",
            json!({"name": "A", "type": "pinned", "target": {"set": "Frame-p1"}, "twist": "x"}),
        );
        let _ = run(&mut app, "pin B", "model.boundary_condition.create", json!({"name": "B", "type": "pinned", "target": {"set": "Frame-p4"}}));
        let _ = run(
            &mut app,
            "wind",
            "model.load.create",
            json!({"name": "Wind", "type": "force", "target": {"set": "Frame-p2"}, "vector": [10000, 0, 0]}),
        );
        let _ = run(
            &mut app,
            "roof",
            "model.load.create",
            json!({"name": "Roof", "type": "force", "target": {"set": "Frame"}, "vector": [0, 0, -40000]}),
        );
        let _ = run(
            &mut app,
            "step",
            "model.step.create",
            json!({"name": "Load", "procedure": {"type": "static"}, "loads": ["Wind", "Roof"], "boundary_conditions": ["A", "B"]}),
        );
        let _ = run(&mut app, "solve", "solve.static", json!({}));
        results(&mut app, "frame", "Load");
    }

    if wants("rack")
        && let Ok(path) = std::env::var("FC_RACK")
    {
        let mut app = ModelApp::new(Session::default());
        let _ = run(&mut app, "units", "model.units", json!({"system": "mm-t-s-N-MPa"}));
        let _ = run(&mut app, "import", "geometry.open", json!({"path": path}));
        shots(&mut app, "rack", "1-opened");
        let _ = run(&mut app, "remove", "geometry.body.remove", json!({"bodies": ["Washer1 copy", "Speck"]}));
        let _ = run(&mut app, "fit all", "geometry.bodies.fit", json!({"all": true}));
        let _ = run(&mut app, "auto hex", "mesh.hex.auto", json!({"size": 8, "order": 1}));
        shots(&mut app, "rack", "2-meshed");
        let bodies: Vec<String> = app.session.design.as_ref().map(|d| d.bodies.iter().map(|b| b.name.clone()).collect()).unwrap_or_default();
        steel(&mut app, &bodies.iter().map(String::as_str).collect::<Vec<_>>());
        let under = faces_where(&app, "Base", &plane(|n, _| n[2] < -0.9));
        let _ = run(&mut app, "under", "model.set.create", json!({"name": "under", "geometry": under}));
        let mut tops = Vec::new();
        for b in bodies.iter().filter(|b| b.starts_with("Beam")) {
            tops.extend(faces_where(&app, b, &plane(|n, _| n[2] > 0.9)));
        }
        let _ = run(&mut app, "tops", "model.set.create", json!({"name": "tops", "geometry": tops}));
        let _ = run(&mut app, "held", "model.boundary_condition.create", json!({"name": "Held", "type": "fixed", "target": {"set": "under"}}));
        let _ =
            run(&mut app, "load", "model.load.create", json!({"name": "Load", "type": "force", "target": {"set": "tops"}, "vector": [0, 0, -20000]}));
        let _ = run(
            &mut app,
            "step",
            "model.step.create",
            json!({"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": ["Held"], "loads": ["Load"]}),
        );
        let _ = run(&mut app, "solve", "solve.static", json!({}));
        results(&mut app, "rack", "Load");
    }
}

/// Round 67 (fork prototype): shells drawn as thick as their sections, off and on, on a flat
/// plate, a tube, a plate in two thicknesses and a vessel with a reinforcing pad on the outside
/// (right) and on the inside (wrong); with contours, a section cut and a saved picture on the
/// vessel. Pictures `thick-<job>-<stage>.png` in `FC_UX_DIR`.
#[test]
#[ignore = "fork-only walkthrough"]
fn thick_shells() {
    let Ok(dir) = std::env::var("FC_UX_DIR") else { return };
    let only = std::env::var("FC_LOOKS").ok();
    let wants = |job: &str| only.as_deref().is_none_or(|o| o.split(',').any(|x| x == job));
    let pair = |app: &mut ModelApp, job: &str| {
        let _ = run(app, "thin", "view.shells", json!({"thickness": false}));
        shot(app, &dir, &format!("thick-{job}-off"));
        let _ = run(app, "thick", "view.shells", json!({"thickness": true}));
        shot(app, &dir, &format!("thick-{job}-on"));
    };
    // A solid turned into shells: midsurface, quad shells, a section per wall thickness.
    let shells = |app: &mut ModelApp, body: &str, size: f64| {
        let _ = run(app, "midsurface", "geometry.midsurface", json!({"name": "Mid", "body": body}));
        let _ = run(app, "shell mesh", "mesh.shell", json!({"size": size, "kind": "quad4"}));
        let _ = run(
            app,
            "material",
            "model.material.create",
            json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}, "density": 7.85e-9}),
        );
        let _ = run(app, "sections", "model.section.midsurface", json!({}));
    };
    if wants("plate") {
        let mut app = opened(&dir, "thick-plate", json!([bx([0.0, 0.0, 0.0], [200.0, 120.0, 8.0], "Plate", None)]));
        shells(&mut app, "Plate", 10.0);
        pair(&mut app, "plate");
    }
    if wants("tube") {
        let mut app = opened(
            &dir,
            "thick-tube",
            json!([
                json!({"command": "solid.cylinder", "params": {"base": [0, 0, 0], "axis": "X", "radius": 60, "height": 300, "body_name": "Tube", "operation": "new"}}),
                json!({"command": "solid.cylinder", "params": {"base": [-1, 0, 0], "axis": "X", "radius": 52, "height": 302, "operation": "cut", "targets": ["Tube"]}}),
            ]),
        );
        shells(&mut app, "Tube", 12.0);
        pair(&mut app, "tube");
    }
    if wants("stepped") {
        let mut app = opened(
            &dir,
            "thick-stepped",
            json!([bx([0.0, 0.0, 0.0], [100.0, 120.0, 6.0], "Plate", None), bx([100.0, 0.0, 0.0], [100.0, 120.0, 16.0], "Plate", Some("join"))]),
        );
        shells(&mut app, "Plate", 10.0);
        pair(&mut app, "stepped");
    }
    if wants("vessel") {
        // A vessel shell, 6 thick; a patch over its crown (a reinforcing pad welded on) 26 thick in
        // all, its extra 20 outside (right) or inside (wrong) by the patch's offset.
        for (job, pad_offset) in [("vessel-pad-outside", 1.0), ("vessel-pad-inside", -1.0)] {
            let mut app = opened(
                &dir,
                job,
                json!([
                    json!({"command": "solid.cylinder", "params": {"base": [0, 0, 0], "axis": "X", "radius": 153, "height": 600, "body_name": "Vessel", "operation": "new"}}),
                    json!({"command": "solid.cylinder", "params": {"base": [-1, 0, 0], "axis": "X", "radius": 147, "height": 602, "operation": "cut", "targets": ["Vessel"]}}),
                ]),
            );
            let _ = run(&mut app, "midsurface", "geometry.midsurface", json!({"name": "Mid", "body": "Vessel"}));
            let _ = run(&mut app, "shell mesh", "mesh.shell", json!({"size": 12, "kind": "quad4"}));
            let _ = run(
                &mut app,
                "material",
                "model.material.create",
                json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}, "density": 7.85e-9}),
            );
            // The pad: elements whose centre lies over the crown (z > 0.8 r) and in the middle third.
            let k = fieldcraft_engine::units::geometry().to_si(fieldcraft_model::units::Quantity::Length, 1.0).unwrap_or(f64::NAN);
            let model = &app.session.model;
            let centre = |e: &fieldcraft_model::Element| -> [f64; 3] {
                let n = e.nodes.len().max(1) as f64;
                let sum = e.nodes.iter().filter_map(|l| model.node(*l)).fold([0.0; 3], |s, p| [s[0] + p.xyz[0], s[1] + p.xyz[1], s[2] + p.xyz[2]]);
                sum.map(|v| v / n / k)
            };
            let (mut pad, mut rest) = (Vec::new(), Vec::new());
            for (l, e) in model.elements() {
                let c = centre(e);
                if c[2] > 0.8 * 150.0 && (200.0..400.0).contains(&c[0]) { pad.push(*l) } else { rest.push(*l) }
            }
            // The nodes lie on the vessel's mid-surface; the shell's normal may point in or out.
            let normal_out = {
                let d = fieldcraft_render::DisplayMesh::from_model(&app.session.model);
                d.tris.iter().find(|t| pad.contains(&t.element)).is_some_and(|t| t.normal.z > 0.0)
            };
            // Pad 26 thick, its bottom on the vessel's inner face (3 below the nodes) and its top
            // 23 above: (0.5 + offset) 26 = 3 gives offset 3/26 - 0.5 with the normal out. Inside
            // is the mirror image.
            let side = if normal_out { 1.0 } else { -1.0 };
            let offset = (3.0 / 26.0 - 0.5) * pad_offset * side;
            let _ = run(&mut app, "pad set", "model.set.create", json!({"name": "pad", "elements": pad}));
            let _ = run(&mut app, "vessel set", "model.set.create", json!({"name": "shell", "elements": rest}));
            let _ = run(
                &mut app,
                "vessel section",
                "model.section.create",
                json!({"name": "Shell_6", "set": "shell", "material": "Steel", "kind": {"type": "shell", "thickness": 6}}),
            );
            let _ = run(
                &mut app,
                "pad section",
                "model.section.create",
                json!({"name": "Pad_26", "set": "pad", "material": "Steel", "kind": {"type": "shell", "thickness": 26, "offset": offset}}),
            );
            eprintln!("VESSEL {job}: normal out {normal_out}, pad offset {offset}, pad elements {}", pad.len());
            pair(&mut app, job);
            // Close up on the pad's edge at the crown, then on a cut across the vessel through the
            // pad: the wall's section shows which side the pad stands on.
            // The views: over the pad's near edge at the crown, and square onto the cut (looking
            // along +X at the plane x = 300, the part beyond it kept), close on the crown.
            let close = |app: &mut ModelApp, view: &str| {
                if view == "cut" {
                    for v in [fieldcraft_render::StandardView::Left, fieldcraft_render::StandardView::Right] {
                        app.set_view(v);
                        let at = fieldcraft_render::Vec3::new(0.3 * k * 1000.0, 0.0, 0.15 * k * 1000.0);
                        // The side the camera looks from: the one where x < 300 is cut away.
                        if app.cam.eye().x < at.x {
                            break;
                        }
                    }
                    app.cam.target = fieldcraft_render::Vec3::new(0.3 * k * 1000.0, 0.0, 0.15 * k * 1000.0);
                    app.cam.distance = 0.12 * k * 1000.0;
                } else {
                    app.set_view(fieldcraft_render::StandardView::Iso);
                    app.cam.target = fieldcraft_render::Vec3::new(0.2 * k * 1000.0, 0.0, 0.15 * k * 1000.0);
                    app.cam.distance = 0.25 * k * 1000.0;
                }
                app.reframe = None;
            };
            for (view, cut) in [("close", false), ("cut", true)] {
                if cut {
                    let _ = run(&mut app, "cut", "view.section", json!({"plane": "x", "at": 300}));
                }
                for (state, on) in [("thin", false), ("thick", true)] {
                    let _ = run(&mut app, state, "view.shells", json!({"thickness": on}));
                    close(&mut app, view);
                    shot(&mut app, &dir, &format!("thick-{job}-{view}-{state}"));
                }
                if cut {
                    let _ = run(&mut app, "cut off", "view.section", json!({"off": true}));
                }
            }
            app.set_view(fieldcraft_render::StandardView::Iso);
            if job == "vessel-pad-outside" {
                // Held at both ends, its own weight: contours, a section cut and a saved picture with it on.
                let ends: Vec<u32> = app
                    .session
                    .model
                    .nodes()
                    .iter()
                    .filter(|(_, n)| n.xyz[0].abs() < 1e-9 || (n.xyz[0] - 600.0 * k).abs() < 1e-9)
                    .map(|(l, _)| *l)
                    .collect();
                let _ = run(&mut app, "ends", "model.set.create", json!({"name": "ends", "nodes": ends}));
                let _ = run(&mut app, "held", "model.boundary_condition.create", json!({"name": "Held", "type": "fixed", "target": {"set": "ends"}}));
                let _ = run(&mut app, "weight", "model.load.create", json!({"name": "Weight", "type": "gravity", "acceleration": [0, 0, -9810]}));
                let _ = run(
                    &mut app,
                    "step",
                    "model.step.create",
                    json!({"name": "Load", "procedure": {"type": "static"}, "loads": ["Weight"], "boundary_conditions": ["Held"]}),
                );
                let _ = run(&mut app, "solve", "solve.static", json!({}));
                let _ = run(&mut app, "contour", "results.contour", json!({"step": "Load", "field": "von_mises"}));
                shot(&mut app, &dir, &format!("thick-{job}-results"));
                let _ = run(&mut app, "cut", "view.section", json!({"plane": "x", "at": 300}));
                shot(&mut app, &dir, &format!("thick-{job}-section"));
                let _ = run(&mut app, "cut off", "view.section", json!({"off": true}));
                let _ = run(&mut app, "image", "view.image.save", json!({"path": format!("{dir}/thick-{job}-saved.png"), "size": [1600, 1000]}));
            }
        }
    }
}
