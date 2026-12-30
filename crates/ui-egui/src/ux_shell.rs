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
    app.open_form("geometry.midsurface", json!({}));
    shot(&mut app, &dir, "02-midsurface-form");
    app.close_dialog();
    let mid = run(&mut app, "midsurface", "geometry.midsurface", json!({"name": "Mid", "body": "Panel"})).unwrap_or_default();
    shot(&mut app, &dir, "03-midsurface");
    app.open_form("mesh.shell", json!({}));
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
    for (i, t) in mid["thicknesses"].as_array().cloned().unwrap_or_default().iter().enumerate() {
        let _ = run(&mut app, "thickness set", "model.set.create", json!({"name": format!("t{i}"), "geometry": t["geometry"]}));
        if i == 0 {
            app.open_form("model.section.create", json!({"set": format!("t{i}"), "material": "Steel"}));
            shot(&mut app, &dir, "06-section-form");
            app.close_dialog();
        }
        let _ = run(
            &mut app,
            "section",
            "model.section.create",
            json!({"name": format!("shell{i}"), "set": format!("t{i}"), "material": "Steel", "kind": {"type": "shell", "thickness": t["thickness"]}}),
        );
    }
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
    eprintln!("CAM app {:?}", serde_json::to_string(&app.cam).unwrap_or_default());
    {
        use fieldcraft_engine::view::{Aim, Palette, frame_at};
        let aim = Aim::new(fieldcraft_render::Orientation::of(fieldcraft_render::StandardView::Iso)).targeted();
        let f = frame_at(&app.session, &aim, 1600, 1000, &Palette::LIGHT, None).unwrap();
        eprintln!("CAM framed {:?} radius {}", serde_json::to_string(&f.cam).unwrap_or_default(), f.scene.radius);
    }
    eprintln!("CAM session {:?}", app.session.camera.as_ref().map(|a| a.json()));
    let _ = run(&mut app, "image", "view.image.save", json!({"path": format!("{dir}/14-saved-image.png"), "size": [1600, 1000]}));
}
