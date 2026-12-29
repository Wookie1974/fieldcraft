//! Supports and loads drawn on their faces before meshing (fork-only prototype): the bracket
//! set up and captured before and after meshing to `FC_UX_DIR`.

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

/// The edge of body `Bracket` whose points all have x[a] = va and x[b] = vb.
fn edge_along(app: &ModelApp, (a, va): (usize, f64), (b, vb): (usize, f64)) -> Value {
    let body = app.session.design.as_ref().unwrap().body("Bracket").unwrap();
    let e = body.edges().unwrap().into_iter().find(|e| e.points.iter().all(|p| (p[a] - va).abs() < 1e-6 && (p[b] - vb).abs() < 1e-6)).unwrap();
    json!([{"body": "Bracket", "edge": e.name}])
}

/// The vertex of body `Bracket` at `at`.
fn vertex_at(app: &ModelApp, at: [f64; 3]) -> Value {
    let body = app.session.design.as_ref().unwrap().body("Bracket").unwrap();
    let v = body.vertices().unwrap().into_iter().find(|v| (0..3).all(|k| (v.point[k] - at[k]).abs() < 1e-6)).unwrap();
    json!([{"body": "Bracket", "vertex": v.name}])
}

#[test]
#[ignore = "fork-only prototype pictures"]
fn setup_symbols_before_meshing() {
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
            {"command": "solid.hole", "params": {"position": [40, 8, 20], "diameter": 8}},
            {"command": "solid.hole", "params": {"position": [8, 32, 20], "diameter": 8}}
        ]),
    );
    let mut app = ModelApp::new(Session::default());
    let _ = step_run(&mut app, "import", "geometry.open", json!({"path": bracket}));
    let _ = step_run(
        &mut app,
        "material",
        "model.material.create",
        json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}, "density": 7.85e-9}),
    );
    let _ = step_run(&mut app, "set all", "model.set.create", json!({"name": "all", "geometry": [{"body": "Bracket"}]}));
    let _ =
        step_run(&mut app, "section", "model.section.create", json!({"name": "Solid", "set": "all", "material": "Steel", "kind": {"type": "solid"}}));
    let fixed = faces_on(&app, 1, 50.0);
    let pulled = faces_on(&app, 0, 60.0);
    let pressed = faces_on(&app, 2, 40.0);
    let _ = step_run(&mut app, "set fixed", "model.set.create", json!({"name": "fixed", "geometry": fixed}));
    let _ = step_run(&mut app, "set pulled", "model.set.create", json!({"name": "pulled", "geometry": pulled}));
    let _ = step_run(&mut app, "set pressed", "model.set.create", json!({"name": "pressed", "geometry": pressed}));
    let _ = step_run(&mut app, "bc", "model.boundary_condition.create", json!({"name": "Fix", "type": "fixed", "target": {"set": "fixed"}}));
    shot(&mut app, &dir, "10-support-before-mesh");
    let _ = step_run(
        &mut app,
        "force",
        "model.load.create",
        json!({"name": "Pull", "type": "force", "target": {"set": "pulled"}, "vector": [0, -1000, 0]}),
    );
    let _ = step_run(&mut app, "pressure", "model.load.create", json!({"name": "Press", "type": "pressure", "set": "pressed", "magnitude": 2}));
    shot(&mut app, &dir, "11-loads-before-mesh");
    // An edge held and a point pulled, before meshing.
    let held = edge_along(&app, (1, 0.0), (2, 40.0));
    let tip = vertex_at(&app, [60.0, 8.0, 40.0]);
    let _ = step_run(&mut app, "set held edge", "model.set.create", json!({"name": "held_edge", "geometry": held}));
    let _ = step_run(&mut app, "set tip", "model.set.create", json!({"name": "tip", "geometry": tip}));
    let _ = step_run(
        &mut app,
        "pin",
        "model.boundary_condition.create",
        json!({"name": "Pin", "type": "displacement", "target": {"set": "held_edge"}, "values": [0, 0, 0, null, null, null]}),
    );
    let _ = step_run(
        &mut app,
        "tip force",
        "model.load.create",
        json!({"name": "Tip", "type": "force", "target": {"set": "tip"}, "vector": [0, 0, -500]}),
    );
    shot(&mut app, &dir, "13-edge-and-point-before-mesh");
    let _ = step_run(&mut app, "mesh", "mesh.tet.generate", json!({"size": 4}));
    shot(&mut app, &dir, "12-after-mesh");
}
