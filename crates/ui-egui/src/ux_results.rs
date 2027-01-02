//! Results view looks and everyday tasks (fork only, round 69): the same walk on develop and on
//! the prototypes branch, a capture of the window after each step to `FC_UX_DIR`. Only commands
//! develop has, so the file runs on both.

use serde_json::{Value, json};

use crate::ModelApp;
use crate::capture::CaptureSize;
use fieldcraft_engine::Session;

fn live(app: &mut ModelApp, frames: usize) {
    let ctx = egui::Context::default();
    for _ in 0..frames {
        let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1500.0, 940.0))), ..Default::default() };
        let mut out = ctx.run_ui(raw, |ui| {
            app.logic(ui.ctx());
            app.ui(ui);
        });
        out.textures_delta.clear();
    }
}

fn shot(app: &mut ModelApp, dir: &str, name: &str) {
    live(app, 4);
    let path = format!("{dir}/{name}.png");
    let r = crate::control::capture_to(app, CaptureSize { width: 1500.0, height: 940.0, scale: 1.0 }, Some(&path));
    eprintln!("SHOT {name}: {}", r.to_string().chars().take(200).collect::<String>());
}

fn run(app: &mut ModelApp, id: &str, p: Value) -> Result<Value, String> {
    let r = app.run(id, p.clone());
    match &r {
        Ok(v) => eprintln!("RUN {id} ok {}", v.to_string().chars().take(500).collect::<String>()),
        Err(e) => eprintln!("RUN {id} {p} FAILED: {e}"),
    }
    r
}

fn step(dir: &str, name: &str, commands: Value) -> String {
    let design = format!("{dir}/{name}.solidcraft");
    let _ = std::fs::remove_file(&design);
    std::fs::write(&design, fieldcraft_geometry::script_design(&json!({"commands": commands}).to_string()).unwrap()).unwrap();
    let mut s = Session::default();
    s.execute("geometry.open", &json!({"path": design})).unwrap();
    let path = format!("{dir}/{name}.step");
    let _ = std::fs::remove_file(&path);
    s.execute("geometry.export.step", &json!({"path": path})).unwrap();
    path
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

fn cyl(base: [f64; 3], r: f64, h: f64, axis: &str, name: &str, op: Option<&str>) -> Value {
    let mut p = json!({"base": base, "radius": r, "height": h, "axis": axis});
    match op {
        Some(op) => {
            p["operation"] = json!(op);
            p["targets"] = json!([name]);
        }
        None => p["body_name"] = json!(name),
    }
    json!({"command": "solid.cylinder", "params": p})
}

fn faces_where(app: &ModelApp, body: &str, want: &dyn Fn([f64; 3], [f64; 3]) -> bool) -> Vec<Value> {
    let Some(b) = app.session.design.as_ref().and_then(|d| d.body(body)) else { return Vec::new() };
    let Ok(surfaces) = b.face_surfaces() else { return Vec::new() };
    b.faces()
        .iter()
        .zip(surfaces)
        .filter(|(_, x)| matches!(x, Some(fieldcraft_geometry::FaceSurface::Plane { normal, point }) if want(*normal, *point)))
        .map(|(f, _)| json!({"body": body, "face": f.name}))
        .collect()
}

/// A part opened, steel, held on the faces `held` picks, pushed on the faces `pushed` picks with
/// `force` (N, total), one static step "Load".
fn job(
    dir: &str,
    name: &str,
    script: Value,
    body: &str,
    held: &dyn Fn([f64; 3], [f64; 3]) -> bool,
    pushed: &dyn Fn([f64; 3], [f64; 3]) -> bool,
    force: [f64; 3],
) -> ModelApp {
    let path = step(dir, name, script);
    let mut app = ModelApp::new(Session::default());
    let _ = run(&mut app, "model.units", json!({"system": "mm-t-s-N-MPa"}));
    let _ = run(&mut app, "geometry.open", json!({"path": path}));
    let _ = run(
        &mut app,
        "model.material.create",
        json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}, "density": 7.85e-9}),
    );
    let _ = run(&mut app, "model.set.create", json!({"name": "all", "geometry": [{"body": body}]}));
    let _ = run(&mut app, "model.section.create", json!({"name": "Steel_solid", "set": "all", "material": "Steel", "kind": {"type": "solid"}}));
    let h = faces_where(&app, body, held);
    let p = faces_where(&app, body, pushed);
    let _ = run(&mut app, "model.set.create", json!({"name": "held", "geometry": h}));
    let _ = run(&mut app, "model.set.create", json!({"name": "pushed", "geometry": p}));
    let _ = run(&mut app, "model.boundary_condition.create", json!({"name": "Held", "type": "fixed", "target": {"set": "held"}}));
    let _ = run(
        &mut app,
        "model.load.create",
        json!({"name": "Push", "type": "force", "distribution": "total", "target": {"set": "pushed"}, "vector": force}),
    );
    let _ = run(
        &mut app,
        "model.step.create",
        json!({"name": "Load", "procedure": {"type": "static"}, "loads": ["Push"], "boundary_conditions": ["Held"]}),
    );
    app
}

fn bracket(dir: &str) -> ModelApp {
    job(
        dir,
        "bracket",
        json!([
            bx([0.0, 0.0, 0.0], [120.0, 60.0, 10.0], "Bracket", None),
            bx([0.0, 0.0, 10.0], [10.0, 60.0, 80.0], "Bracket", Some("join")),
            cyl([70.0, 30.0, -1.0], 8.0, 12.0, "Z", "Bracket", Some("cut")),
            cyl([-1.0, 30.0, 55.0], 8.0, 12.0, "X", "Bracket", Some("cut")),
        ]),
        "Bracket",
        &|n, p| n[0] < -0.9 && p[0].abs() < 1e-6,
        &|n, p| n[0] > 0.9 && (p[0] - 120.0).abs() < 1e-6,
        [0.0, 0.0, -2000.0],
    )
}

/// Round 69, item 2: the results view on a coarse tet4 bracket, a hex plate with a hole, a tube
/// (curved faces), the deformed shape over the undeformed, legends in two unit systems, and an
/// animation frame.
#[test]
#[ignore = "fork-only walkthrough"]
fn results_view_looks() {
    let Ok(dir) = std::env::var("FC_UX_DIR") else { return };
    // A coarse tet4 mesh: are the colours smooth, do edges read over them?
    let mut app = bracket(&dir);
    let _ = run(&mut app, "mesh.tet.generate", json!({"size": 12, "order": "linear"}));
    let _ = run(&mut app, "solve.static", json!({}));
    let _ = run(&mut app, "results.contour", json!({"step": "Load", "field": "von_mises"}));
    shot(&mut app, &dir, "rv-1-coarse-tet4-edges");
    let _ = run(&mut app, "view.style", json!({"style": "shaded"}));
    shot(&mut app, &dir, "rv-2-coarse-tet4-no-edges");
    let _ = run(&mut app, "view.style", json!({"style": "shaded_edges"}));
    let _ = run(&mut app, "results.deformed", json!({"step": "Load", "show": true}));
    shot(&mut app, &dir, "rv-3-coarse-deformed");
    let _ = run(&mut app, "results.contour", json!({"step": "Load", "field": "displacement"}));
    shot(&mut app, &dir, "rv-4-displacement-mm");
    let _ = run(&mut app, "model.units", json!({"system": "SI"}));
    shot(&mut app, &dir, "rv-5-displacement-si");
    let _ = run(&mut app, "model.units", json!({"system": "mm-t-s-N-MPa"}));
    let _ = run(&mut app, "results.contour", json!({"step": "Load", "field": "von_mises"}));
    let _ = run(&mut app, "results.animate", json!({"on": true}));
    live(&mut app, 20);
    shot(&mut app, &dir, "rv-6-animation-frame");
    let _ = run(&mut app, "results.animate", json!({"on": false}));
    // The same bracket in quadratic tets, fine: the reference look.
    let _ = run(&mut app, "mesh.tet.generate", json!({"size": 5, "order": "quadratic"}));
    let _ = run(&mut app, "solve.static", json!({}));
    let _ = run(&mut app, "results.contour", json!({"step": "Load", "field": "von_mises"}));
    shot(&mut app, &dir, "rv-7-fine-tet10");

    // A flat plate with a hole in hex8, pulled: flat lighting, bands on bricks.
    let mut app = job(
        &dir,
        "plate",
        json!([bx([0.0, 0.0, 0.0], [160.0, 60.0, 6.0], "Plate", None), cyl([80.0, 30.0, -1.0], 12.0, 8.0, "Z", "Plate", Some("cut"))]),
        "Plate",
        &|n, p| n[0] < -0.9 && p[0].abs() < 1e-6,
        &|n, p| n[0] > 0.9 && (p[0] - 160.0).abs() < 1e-6,
        [20000.0, 0.0, 0.0],
    );
    let r = run(&mut app, "mesh.hex.generate", json!({"size": 6, "order": 1}));
    if r.is_err() {
        let _ = run(&mut app, "mesh.tet.generate", json!({"size": 6, "order": "linear"}));
    }
    let _ = run(&mut app, "solve.static", json!({}));
    let _ = run(&mut app, "results.contour", json!({"step": "Load", "field": "von_mises"}));
    shot(&mut app, &dir, "rv-8-plate-hex");

    // A tube held at one end, pushed sideways at the other: light on curved faces.
    let mut app = job(
        &dir,
        "tube",
        json!([cyl([0.0, 0.0, 0.0], 30.0, 200.0, "X", "Tube", None), cyl([-1.0, 0.0, 0.0], 24.0, 202.0, "X", "Tube", Some("cut"))]),
        "Tube",
        &|n, p| n[0] < -0.9 && p[0].abs() < 1e-6,
        &|n, p| n[0] > 0.9 && (p[0] - 200.0).abs() < 1e-6,
        [0.0, 0.0, -3000.0],
    );
    let r = run(&mut app, "mesh.hex.generate", json!({"size": 6, "order": 1}));
    if r.is_err() {
        let _ = run(&mut app, "mesh.tet.generate", json!({"size": 6, "order": "quadratic"}));
    }
    let _ = run(&mut app, "solve.static", json!({}));
    let _ = run(&mut app, "results.contour", json!({"step": "Load", "field": "von_mises"}));
    shot(&mut app, &dir, "rv-9-tube");
    let _ = run(&mut app, "results.deformed", json!({"step": "Load", "show": true}));
    shot(&mut app, &dir, "rv-10-tube-deformed");
}

/// Round 69, item 3: three everyday tasks on the bracket, the window after each (the actions are
/// counted in the round's notes).
#[test]
#[ignore = "fork-only walkthrough"]
fn everyday_tasks() {
    let Ok(dir) = std::env::var("FC_UX_DIR") else { return };
    let mut app = bracket(&dir);
    let _ = run(&mut app, "mesh.tet.generate", json!({"size": 8, "order": "quadratic"}));
    let _ = run(&mut app, "solve.static", json!({}));
    let _ = run(&mut app, "results.contour", json!({"step": "Load", "field": "von_mises"}));
    shot(&mut app, &dir, "ed-0-solved");

    // 1. Change the load and solve again.
    let _ = run(
        &mut app,
        "model.load.edit",
        json!({"name": "Push", "type": "force", "distribution": "total", "target": {"set": "pushed"}, "vector": [0, 0, -3000]}),
    );
    shot(&mut app, &dir, "ed-1a-load-changed");
    let _ = run(&mut app, "solve.static", json!({}));
    shot(&mut app, &dir, "ed-1b-solved-again");

    // 2. Compare two results: a second load case, both solved, the difference.
    let _ = run(
        &mut app,
        "model.load.create",
        json!({"name": "Side", "type": "force", "distribution": "total", "target": {"set": "pushed"}, "vector": [0, 2000, 0]}),
    );
    let _ = run(
        &mut app,
        "model.step.create",
        json!({"name": "Side", "procedure": {"type": "static"}, "loads": ["Side"], "boundary_conditions": ["Held"]}),
    );
    let _ = run(&mut app, "solve.run", json!({}));
    let _ = run(&mut app, "results.contour", json!({"step": "Side", "field": "von_mises"}));
    shot(&mut app, &dir, "ed-2a-second-case");
    let d = run(&mut app, "results.difference", json!({"step": "Side", "minus": "Load", "field": "von_mises", "show": true}));
    shot(&mut app, &dir, "ed-2b-difference");
    eprintln!("DIFF {}", d.map(|v| v.to_string()).unwrap_or_default().chars().take(400).collect::<String>());

    // 3. Refine the mesh and see whether the stress settles.
    let mut peaks = Vec::new();
    for size in [8.0, 5.0, 3.5] {
        let _ = run(&mut app, "mesh.tet.generate", json!({"size": size, "order": "quadratic"}));
        let r = run(&mut app, "solve.static", json!({"step": "Load"})).unwrap_or_default();
        peaks.push((size, r["max_von_mises"]["value"].clone(), app.session.model.elements().len()));
    }
    let _ = run(&mut app, "results.contour", json!({"step": "Load", "field": "von_mises"}));
    shot(&mut app, &dir, "ed-3-refined");
    eprintln!("PEAKS {peaks:?}");
}
