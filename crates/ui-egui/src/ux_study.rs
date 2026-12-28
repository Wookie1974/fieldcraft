//! Ease-of-use walkthrough (fork only): an imported part and a small assembly taken through the
//! whole job in the app, a capture of the window after each step to `FC_UX_DIR`.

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

/// A STEP file of `commands` (a SolidCraft script) in `dir`.
fn step(dir: &str, name: &str, commands: Value) -> String {
    let design = format!("{dir}/{name}.solidcraft");
    std::fs::write(&design, fieldcraft_geometry::script_design(&json!({"commands": commands}).to_string()).unwrap()).unwrap();
    let mut s = Session::default();
    s.execute("geometry.open", &json!({"path": design})).unwrap();
    let path = format!("{dir}/{name}.step");
    s.execute("geometry.export.step", &json!({"path": path})).unwrap();
    path
}

/// Faces of every body on the plane `x[axis] = at`.
fn faces_on(app: &ModelApp, axis: usize, at: f64) -> Vec<Value> {
    let mut out = Vec::new();
    for b in &app.session.design.as_ref().unwrap().bodies {
        for (f, surface) in b.faces().iter().zip(b.face_surfaces().unwrap()) {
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

fn step_run(app: &mut ModelApp, what: &str, id: &str, p: Value) -> Result<Value, String> {
    let r = app.run(id, p.clone());
    match &r {
        Ok(v) => eprintln!("RUN {what}: {id} ok {}", v.to_string().chars().take(300).collect::<String>()),
        Err(e) => eprintln!("RUN {what}: {id} {p} FAILED: {e}"),
    }
    r
}

#[test]
#[ignore = "fork-only walkthrough"]
fn walkthrough() {
    let Ok(dir) = std::env::var("FC_UX_DIR") else { return };
    let bracket = step(
        &dir,
        "bracket",
        json!([
            {"command": "sketch.create", "params": {"plane": "XY", "name": "Profile"}},
            {"command": "sketch.line", "params": {"points": [[0, 0], [60, 0], [60, 8], [8, 8], [8, 50], [0, 50]], "closed": true}},
            {"command": "sketch.finish", "params": {}},
            {"command": "solid.extrude", "params": {"distance": 40, "body_name": "Bracket"}},
            {"command": "solid.fillet", "params": {"edges": [[8, 8, 20]], "radius": 4}},
            {"command": "solid.chamfer", "params": {"edges": [[30, 0, 40]], "distance": 0.5}},
            {"command": "solid.hole", "params": {"position": [40, 8, 20], "diameter": 8}},
            {"command": "solid.hole", "params": {"position": [8, 32, 20], "diameter": 8}}
        ]),
    );
    let mut app = ModelApp::new(Session::default());
    shot(&mut app, &dir, "00-start");
    let _ = step_run(&mut app, "import", "geometry.open", json!({"path": bracket}));
    shot(&mut app, &dir, "01-imported");
    let _ = step_run(&mut app, "check", "geometry.check", json!({}));
    shot(&mut app, &dir, "02-check");
    app.open_form("geometry.defeature.propose", json!({}));
    shot(&mut app, &dir, "03-defeature-form");
    app.close_dialog();
    app.open_form("model.material.create", json!({}));
    shot(&mut app, &dir, "04-material-form");
    app.close_dialog();
    let _ = step_run(&mut app, "material", "model.material.create", json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}, "density": 7.85e-9}));
    let _ = step_run(&mut app, "set all", "model.set.create", json!({"name": "all", "geometry": [{"body": "Bracket"}]}));
    let _ = step_run(&mut app, "section", "model.section.create", json!({"name": "Solid", "set": "all", "material": "Steel", "kind": {"type": "solid"}}));
    let fixed = faces_on(&app, 1, 50.0);
    let loaded = faces_on(&app, 0, 60.0);
    let _ = step_run(&mut app, "set fixed", "model.set.create", json!({"name": "fixed", "geometry": fixed}));
    let _ = step_run(&mut app, "set loaded", "model.set.create", json!({"name": "loaded", "geometry": loaded}));
    app.open_form("model.boundary_condition.create", json!({}));
    shot(&mut app, &dir, "05-bc-form");
    app.close_dialog();
    let _ = step_run(&mut app, "bc", "model.boundary_condition.create", json!({"name": "Fix", "type": "fixed", "target": {"set": "fixed"}}));
    app.open_form("model.load.create", json!({}));
    shot(&mut app, &dir, "06-load-form");
    app.close_dialog();
    let _ = step_run(&mut app, "load", "model.load.create", json!({"name": "Pull", "type": "force", "target": {"set": "loaded"}, "vector": [0, -1000, 0]}));
    shot(&mut app, &dir, "07-loads-shown");
    app.open_form("mesh.tet.generate", json!({}));
    shot(&mut app, &dir, "08-mesh-form");
    app.close_dialog();
    let _ = step_run(&mut app, "bad size", "mesh.tet.generate", json!({"size": -1}));
    shot(&mut app, &dir, "09-bad-size");
    let _ = step_run(&mut app, "mesh", "mesh.tet.generate", json!({"order": "quadratic"}));
    shot(&mut app, &dir, "10-meshed");
    let before = app.session.model.elements().len();
    let _ = step_run(&mut app, "undo mesh", "edit.undo", json!({}));
    eprintln!("UNDO elements {before} -> {}", app.session.model.elements().len());
    shot(&mut app, &dir, "11-undone");
    let _ = step_run(&mut app, "redo mesh", "edit.redo", json!({}));
    eprintln!("REDO elements -> {}", app.session.model.elements().len());
    let _ = step_run(&mut app, "step", "model.step.create", json!({"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": ["Fix"], "loads": ["Pull"]}));
    let _ = step_run(&mut app, "solve", "solve.static", json!({}));
    shot(&mut app, &dir, "12-solved");
    let _ = step_run(&mut app, "contour", "results.contour", json!({"step": "Load", "field": "von_mises"}));
    shot(&mut app, &dir, "13-von-mises");
    let _ = step_run(&mut app, "displacement", "results.contour", json!({"step": "Load", "field": "displacement"}));
    shot(&mut app, &dir, "14-displacement");
    let _ = app.probe_node(1);
    shot(&mut app, &dir, "15-probe");

    // A small assembly: a base plate and a web standing on it, two bodies.
    let tee = step(
        &dir,
        "tee",
        json!([
            {"command": "solid.box", "params": {"body_name": "Base", "corner": [0, 0, 0], "length": 100, "width": 60, "height": 8}},
            {"command": "solid.box", "params": {"body_name": "Web", "corner": [46, 0, 8], "length": 8, "width": 60, "height": 50}}
        ]),
    );
    let mut app = ModelApp::new(Session::default());
    let _ = step_run(&mut app, "import tee", "geometry.open", json!({"path": tee}));
    shot(&mut app, &dir, "20-tee-imported");
    let _ = step_run(&mut app, "tee mesh", "mesh.tet.generate", json!({}));
    shot(&mut app, &dir, "21-tee-meshed");
    let _ = step_run(&mut app, "tee cells", "mesh.cells", json!({}));
    shot(&mut app, &dir, "22-tee-cells");
}
