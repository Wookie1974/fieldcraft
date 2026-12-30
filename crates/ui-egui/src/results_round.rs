//! Results round (fork only, 30 Dec): a hex shaft, a shell bracket and a bolted-down bracket
//! assembly from solve to the picture and numbers of a client report, a capture of the window after
//! each step to `FC_UX_DIR`.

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


fn steel(app: &mut ModelApp) {
    let _ = step_run(app, "material", "model.material.create", json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}, "density": 7.85e-9}));
}


/// Node labels where `pick` holds for the node's position in mm.
fn nodes_where(app: &ModelApp, pick: impl Fn([f64; 3]) -> bool) -> Vec<u32> {
    app.session.model.nodes().iter().filter(|(_, n)| pick(n.xyz.map(fieldcraft_model::units::to_geometry_length))).map(|(l, _)| *l).collect()
}

/// The report tour on the solved step: contour, deformed, peak, range, section, hiding, image.
fn report_tour(app: &mut ModelApp, dir: &str, tag: &str, step: &str, hide: Option<&str>, section: &str) {
    let _ = step_run(app, "contour", "results.contour", json!({"step": step, "field": "von_mises"}));
    shot(app, dir, &format!("{tag}-1-contour"));
    let _ = step_run(app, "deformed", "results.deformed", json!({"step": step, "show": true, "scale": "auto"}));
    shot(app, dir, &format!("{tag}-2-deformed"));
    let _ = step_run(app, "displacement", "results.contour", json!({"step": step, "field": "displacement"}));
    shot(app, dir, &format!("{tag}-3-displacement"));
    let _ = step_run(app, "range", "results.contour", json!({"step": step, "field": "von_mises", "bands": 10, "range": {"min": 0}}));
    let _ = step_run(app, "true scale", "results.deformed", json!({"step": step, "show": true, "scale": 1}));
    shot(app, dir, &format!("{tag}-4-range-true-scale"));
    let _ = step_run(app, "section", "view.section", json!({"plane": section}));
    shot(app, dir, &format!("{tag}-5-section"));
    let _ = step_run(app, "section off", "view.section", json!({"off": true}));
    if let Some(body) = hide {
        let _ = step_run(app, "hide", "view.hide", json!({"items": [{"kind": "body", "name": body}]}));
        shot(app, dir, &format!("{tag}-6-hidden"));
        let _ = step_run(app, "show all", "view.show_all", json!({}));
    }
    let _ = step_run(app, "probe max", "solve.probe", json!({"step": step, "nodes": nodes_where(app, |_| true).into_iter().take(1).collect::<Vec<_>>()}));
    let _ = step_run(app, "image", "view.image.save", json!({"path": format!("{dir}/{tag}-7-image.png"), "size": [1600, 1000]}));
    let _ = step_run(app, "csv", "results.export.csv", json!({"step": step, "path": format!("{dir}/{tag}-8.csv")}));
}

#[test]
#[ignore = "fork-only results round"]
fn results_round() {
    let Ok(dir) = std::env::var("FC_UX_DIR") else { return };
    let only = std::env::var("FC_UX_ONLY").unwrap_or_default();
    // A. A stepped shaft with a fillet, hex20, bent by a force on its free end.
    if only.is_empty() || only.contains('a') {
        let shaft = step(
            &dir,
            "shaft",
            json!([
                {"command": "solid.cylinder", "params": {"base": [0, 0, 0], "radius": 15, "height": 60, "body_name": "Shaft"}},
                {"command": "solid.cylinder", "params": {"base": [0, 0, 60], "radius": 8, "height": 60, "operation": "join", "targets": ["Shaft"]}},
                {"command": "solid.fillet", "params": {"edges": [[8, 0, 60]], "radius": 2}}
            ]),
        );
        let mut app = ModelApp::new(Session::default());
        let _ = step_run(&mut app, "import", "geometry.open", json!({"path": shaft}));
        steel(&mut app);
        let _ = step_run(&mut app, "set all", "model.set.create", json!({"name": "all", "geometry": [{"body": "Shaft"}]}));
        let _ = step_run(&mut app, "section", "model.section.create", json!({"name": "Solid", "set": "all", "material": "Steel", "kind": {"type": "solid"}}));
        let _ = step_run(&mut app, "mesh", "mesh.hex.generate", json!({"body": "Shaft", "size": 3, "order": 2}));
        let fixed = nodes_where(&app, |p| p[2].abs() < 1e-6);
        let end = nodes_where(&app, |p| (p[2] - 120.0).abs() < 1e-6);
        let _ = step_run(&mut app, "set fixed", "model.set.create", json!({"name": "fixed", "nodes": fixed}));
        let _ = step_run(&mut app, "set end", "model.set.create", json!({"name": "end", "nodes": end}));
        let _ = step_run(&mut app, "clamp", "model.boundary_condition.create", json!({"name": "Clamp", "type": "fixed", "target": {"set": "fixed"}}));
        let _ = step_run(&mut app, "force", "model.load.create", json!({"name": "Side", "type": "force", "target": {"set": "end"}, "vector": [2000, 0, 0]}));
        let _ = step_run(&mut app, "step", "model.step.create", json!({"name": "Bend", "procedure": {"type": "static"}, "boundary_conditions": ["Clamp"], "loads": ["Side"]}));
        let _ = step_run(&mut app, "solve", "solve.static", json!({}));
        shot(&mut app, &dir, "a-0-solved");
        report_tour(&mut app, &dir, "a", "Bend", None, "y");
    }
    // B. A bent sheet bracket as shells, its upright clamped, a force on its foot's edge.
    if only.is_empty() || only.contains('b') {
        let bracket = step(
            &dir,
            "bracket",
            json!([
                {"command": "sketch.create", "params": {"plane": "XY", "name": "Profile"}},
                {"command": "sketch.line", "params": {"points": [[0, 0], [60, 0], [60, 2], [2, 2], [2, 50], [0, 50]], "closed": true}},
                {"command": "sketch.finish", "params": {}},
                {"command": "solid.extrude", "params": {"distance": 30, "body_name": "Bracket"}},
                {"command": "solid.fillet", "params": {"edges": [[2, 2, 15]], "radius": 2}},
                {"command": "solid.fillet", "params": {"edges": [[0, 0, 15]], "radius": 4}},
                {"command": "solid.cylinder", "params": {"base": [40, -1, 15], "radius": 4, "height": 4, "axis": "Y", "operation": "cut", "targets": ["Bracket"]}}
            ]),
        );
        let mut app = ModelApp::new(Session::default());
        let _ = step_run(&mut app, "import", "geometry.open", json!({"path": bracket}));
        let mid = step_run(&mut app, "midsurface", "geometry.midsurface", json!({"name": "Mid", "body": "Bracket"})).unwrap_or_default();
        let _ = step_run(&mut app, "shell mesh", "mesh.shell", json!({"size": 2, "kind": "quad4"}));
        steel(&mut app);
        for (k, t) in mid["thicknesses"].as_array().cloned().unwrap_or_default().iter().enumerate() {
            let _ = step_run(&mut app, "set t", "model.set.create", json!({"name": format!("t{k}"), "geometry": t["geometry"]}));
            let _ = step_run(&mut app, "shell section", "model.section.create", json!({"name": format!("S{k}"), "set": format!("t{k}"), "material": "Steel", "kind": {"type": "shell", "thickness": t["thickness"]}}));
        }
        let top = nodes_where(&app, |p| (p[1] - 50.0).abs() < 1e-6);
        let tip = nodes_where(&app, |p| (p[0] - 60.0).abs() < 1e-6);
        let _ = step_run(&mut app, "set top", "model.set.create", json!({"name": "top", "nodes": top}));
        let _ = step_run(&mut app, "set tip", "model.set.create", json!({"name": "tip", "nodes": tip}));
        let _ = step_run(&mut app, "clamp", "model.boundary_condition.create", json!({"name": "Clamp", "type": "fixed", "target": {"set": "top"}}));
        let _ = step_run(&mut app, "force", "model.load.create", json!({"name": "Down", "type": "force", "target": {"set": "tip"}, "vector": [0, -100, 0]}));
        let _ = step_run(&mut app, "step", "model.step.create", json!({"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": ["Clamp"], "loads": ["Down"]}));
        let _ = step_run(&mut app, "solve", "solve.static", json!({}));
        shot(&mut app, &dir, "b-0-solved");
        report_tour(&mut app, &dir, "b", "Load", None, "z");
    }
    // C. A bracket on a plate, three bodies meshed together, the plate clamped underneath.
    if only.is_empty() || only.contains('c') {
        let asm = step(
            &dir,
            "assembly",
            json!([
                {"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 120, "width": 80, "height": 8, "body_name": "Plate", "operation": "new_body"}},
                {"command": "solid.box", "params": {"corner": [30, 20, 8], "length": 60, "width": 40, "height": 6, "body_name": "Foot", "operation": "new_body"}},
                {"command": "solid.box", "params": {"corner": [30, 20, 14], "length": 6, "width": 40, "height": 50, "body_name": "Upright", "operation": "new_body"}}
            ]),
        );
        let mut app = ModelApp::new(Session::default());
        let _ = step_run(&mut app, "import", "geometry.open", json!({"path": asm}));
        steel(&mut app);
        let _ = step_run(&mut app, "set all", "model.set.create", json!({"name": "all", "geometry": [{"body": "Plate"}, {"body": "Foot"}, {"body": "Upright"}]}));
        let _ = step_run(&mut app, "section", "model.section.create", json!({"name": "Solid", "set": "all", "material": "Steel", "kind": {"type": "solid"}}));
        let _ = step_run(&mut app, "mesh", "mesh.cells", json!({"default": "auto", "size": 3, "order": 2}));
        let under = nodes_where(&app, |p| p[2].abs() < 1e-6);
        let top = nodes_where(&app, |p| (p[2] - 64.0).abs() < 1e-6);
        let _ = step_run(&mut app, "set under", "model.set.create", json!({"name": "under", "nodes": under}));
        let _ = step_run(&mut app, "set top", "model.set.create", json!({"name": "top", "nodes": top}));
        let _ = step_run(&mut app, "clamp", "model.boundary_condition.create", json!({"name": "Clamp", "type": "fixed", "target": {"set": "under"}}));
        let _ = step_run(&mut app, "force", "model.load.create", json!({"name": "Push", "type": "force", "target": {"set": "top"}, "vector": [3000, 0, 0]}));
        let _ = step_run(&mut app, "step", "model.step.create", json!({"name": "Push", "procedure": {"type": "static"}, "boundary_conditions": ["Clamp"], "loads": ["Push"]}));
        let _ = step_run(&mut app, "solve", "solve.static", json!({}));
        shot(&mut app, &dir, "c-0-solved");
        report_tour(&mut app, &dir, "c", "Push", Some("Plate"), "y");
    }
}
