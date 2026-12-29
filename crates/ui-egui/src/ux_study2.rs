//! Second ease-of-use walkthrough (fork only): an assembly with contact, a shell model, a beam
//! frame and the results tools, a capture of the window after each step to `FC_UX_DIR`.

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

/// The results tools on whatever was solved last: contour and legend, deformed shape, animation,
/// a section cut and the exported pictures.
fn results_tour(app: &mut ModelApp, dir: &str, tag: &str, step: &str) {
    let _ = step_run(app, "contour", "results.contour", json!({"step": step, "field": "von_mises"}));
    shot(app, dir, &format!("{tag}-r1-contour"));
    let _ = step_run(app, "deformed", "results.deformed", json!({"step": step, "show": true, "scale": "auto"}));
    shot(app, dir, &format!("{tag}-r2-deformed"));
    let _ = step_run(app, "range", "results.contour", json!({"step": step, "field": "von_mises", "bands": 8, "range": {"max": 50}}));
    shot(app, dir, &format!("{tag}-r3-range"));
    let _ = step_run(app, "section", "view.section", json!({"plane": "y"}));
    shot(app, dir, &format!("{tag}-r4-section"));
    let _ = step_run(app, "section off", "view.section", json!({"off": true}));
    let _ = step_run(app, "animate", "results.animate", json!({"on": true}));
    shot(app, dir, &format!("{tag}-r5-animate"));
    let _ = step_run(app, "animate off", "results.animate", json!({"on": false}));
    let _ = step_run(app, "image", "view.image.save", json!({"path": format!("{dir}/{tag}-r6-image.png"), "size": [1200, 800]}));
    let _ = step_run(app, "save view", "view.save", json!({"name": format!("{tag}-view")}));
    let _ = step_run(app, "save render", "results.render.save", json!({"name": format!("{tag}-render"), "view": format!("{tag}-view"), "step": step, "size": [800, 500]}));
    let _ = step_run(app, "export animation", "results.export.animation", json!({"render": format!("{tag}-render"), "path": format!("{dir}/{tag}-anim.mp4")}));
}

#[test]
#[ignore = "fork-only walkthrough"]
fn walkthrough2() {
    let Ok(dir) = std::env::var("FC_UX_DIR") else { return };
    let only = std::env::var("FC_UX_ONLY").unwrap_or_default();
    // A. A block pressed onto a plate: two parts touching, contact found on the mesh.
    if only.is_empty() || only.contains('a') {
        let assembly = step(
            &dir,
            "assembly",
            json!([
                {"command": "solid.box", "params": {"length": 80, "width": 40, "height": 8, "body_name": "Plate"}},
                {"command": "solid.box", "params": {"length": 20, "width": 20, "height": 20, "corner": [30, 10, 8], "body_name": "Block"}}
            ]),
        );
        let mut app = ModelApp::new(Session::default());
        let _ = step_run(&mut app, "import", "geometry.open", json!({"path": assembly}));
        shot(&mut app, &dir, "a01-imported");
        steel(&mut app);
        let _ = step_run(&mut app, "set all", "model.set.create", json!({"name": "all", "geometry": [{"body": "Plate"}, {"body": "Block"}]}));
        let _ = step_run(&mut app, "section", "model.section.create", json!({"name": "Solid", "set": "all", "material": "Steel", "kind": {"type": "solid"}}));
        let bottom = faces_on(&app, 2, 0.0);
        let top = faces_on(&app, 2, 28.0);
        let _ = step_run(&mut app, "set bottom", "model.set.create", json!({"name": "bottom", "geometry": bottom}));
        let _ = step_run(&mut app, "set top", "model.set.create", json!({"name": "top", "geometry": top}));
        let _ = step_run(&mut app, "mesh", "mesh.tet.generate", json!({"size": 4}));
        shot(&mut app, &dir, "a02-meshed");
        // Meshed together the two parts share their nodes where they touch (bonded): mesh them
        // one by one to put contact between them.
        let _ = step_run(&mut app, "mesh plate", "mesh.tet.generate", json!({"body": "Plate", "size": 4}));
        let _ = step_run(&mut app, "mesh block", "mesh.tet.generate", json!({"body": "Block", "size": 4}));
        app.open_form("interaction.contact.find", json!({}));
        shot(&mut app, &dir, "a03-find-form");
        app.close_dialog();
        let _ = step_run(&mut app, "find contacts", "interaction.contact.find", if std::env::var("FC_FRICTION").is_ok() { json!({"create": true, "friction": {"static": 0.3, "kinetic": 0.3}}) } else { json!({"create": true}) });
        shot(&mut app, &dir, "a04-contacts");
        let _ = step_run(&mut app, "fix", "model.boundary_condition.create", json!({"name": "Fix", "type": "fixed", "target": {"set": "bottom"}}));
        // The block rests on the plate by contact alone: hold its top sideways.
        let _ = step_run(&mut app, "guide", "model.boundary_condition.create", json!({"name": "Guide", "type": "displacement", "target": {"set": "top"}, "values": [0, 0, null, null, null, null]}));
        let _ = step_run(&mut app, "press", "model.load.create", json!({"name": "Press", "type": "pressure", "set": "top", "magnitude": 5}));
        app.open_form("model.step.create", json!({}));
        shot(&mut app, &dir, "a05-step-form");
        app.close_dialog();
        let _ = step_run(&mut app, "step", "model.step.create", json!({"name": "Load", "procedure": {"type": "nonlinear_static"}, "boundary_conditions": ["Fix", "Guide"], "loads": ["Press"]}));
        shot(&mut app, &dir, "a06-setup");
        let _ = step_run(&mut app, "solve", "solve.nonlinear", json!({}));
        shot(&mut app, &dir, "a07-solved");
        results_tour(&mut app, &dir, "a", "Load");
        let _ = step_run(&mut app, "contact pressure", "results.contour", json!({"step": "Load", "field": "contact_pressure"}));
        shot(&mut app, &dir, "a08-contact-pressure");
    }
    // B. A thin plate as shells: midsurface, quad shell mesh, a clamped edge and a pressure.
    if only.is_empty() || only.contains('b') {
        let plate = step(&dir, "plate", json!([{"command": "solid.box", "params": {"length": 100, "width": 50, "height": 2, "body_name": "Plate"}}]));
        let mut app = ModelApp::new(Session::default());
        let _ = step_run(&mut app, "import", "geometry.open", json!({"path": plate}));
        app.open_form("geometry.midsurface", json!({}));
        shot(&mut app, &dir, "b01-midsurface-form");
        app.close_dialog();
        let _ = step_run(&mut app, "midsurface", "geometry.midsurface", json!({"name": "Mid", "body": "Plate"}));
        shot(&mut app, &dir, "b02-midsurface");
        let _ = step_run(&mut app, "shell mesh", "mesh.shell", json!({"size": 5, "kind": "quad4"}));
        shot(&mut app, &dir, "b03-shell-mesh");
        steel(&mut app);
        let _ = step_run(&mut app, "set mid", "model.set.create", json!({"name": "mid", "geometry": [{"body": "Plate/Mid"}]}));
        app.open_form("model.section.create", json!({}));
        shot(&mut app, &dir, "b04-section-form");
        app.close_dialog();
        let _ = step_run(&mut app, "section", "model.section.create", json!({"name": "Sheet", "set": "mid", "material": "Steel", "kind": {"type": "shell", "thickness": 2}}));
        let edge = {
            let body = app.session.design.as_ref().unwrap().body("Plate/Mid").unwrap();
            let e = body.edges().unwrap().into_iter().find(|e| e.points.iter().all(|p| p[0].abs() < 1e-6)).unwrap();
            json!([{"body": "Plate/Mid", "edge": e.name}])
        };
        let _ = step_run(&mut app, "set clamp", "model.set.create", json!({"name": "clamp", "geometry": edge}));
        let _ = step_run(&mut app, "clamp", "model.boundary_condition.create", json!({"name": "Clamp", "type": "fixed", "target": {"set": "clamp"}}));
        // A pressure on the sheet's geometry finds no element faces (#1357, #1584): its
        // elements' top faces as mesh faces instead.
        let r = step_run(&mut app, "pressure on geometry", "model.load.create", json!({"name": "Wind0", "type": "pressure", "set": "mid", "magnitude": 0.01}));
        if r.is_ok() {
            let _ = step_run(&mut app, "drop", "model.load.delete", json!({"name": "Wind0"}));
        }
        let faces: Vec<Value> = app.session.model.elements().keys().map(|e| json!({"element": e, "face": 1})).collect();
        let _ = step_run(&mut app, "set top faces", "model.set.create", json!({"name": "skin", "faces": faces}));
        let _ = step_run(&mut app, "pressure", "model.load.create", json!({"name": "Wind", "type": "pressure", "set": "skin", "magnitude": 0.01}));
        shot(&mut app, &dir, "b05-setup");
        let _ = step_run(&mut app, "step", "model.step.create", json!({"name": "Bend", "procedure": {"type": "static"}, "boundary_conditions": ["Clamp"], "loads": ["Wind"]}));
        let _ = step_run(&mut app, "solve", "solve.static", json!({}));
        shot(&mut app, &dir, "b06-solved");
        results_tour(&mut app, &dir, "b", "Bend");
    }
    // C. A portal frame of beams from a sketch.
    if only.is_empty() || only.contains('c') {
        let frame = format!("{dir}/frame.solidcraft");
        std::fs::write(
            &frame,
            fieldcraft_geometry::script_design(
                &json!({"commands": [
                {"command": "sketch.create", "params": {"plane": "XZ", "name": "Frame"}},
                {"command": "sketch.line", "params": {"points": [[0, 0], [0, 1000], [2000, 1000], [2000, 0]]}},
                {"command": "sketch.finish", "params": {}}
            ]})
                .to_string(),
            )
            .unwrap(),
        )
        .unwrap();
        let mut app = ModelApp::new(Session::default());
        let _ = step_run(&mut app, "import", "geometry.open", json!({"path": frame}));
        shot(&mut app, &dir, "c01-imported");
        app.open_form("mesh.line.generate", json!({}));
        shot(&mut app, &dir, "c02-line-form");
        app.close_dialog();
        steel(&mut app);
        let _ = step_run(&mut app, "line mesh", "mesh.line.generate", json!({"sketch": "Frame"}));
        shot(&mut app, &dir, "c03-line-mesh");
        app.open_form("model.section.create", json!({}));
        shot(&mut app, &dir, "c04-section-form");
        app.close_dialog();
        let all: Vec<u32> = app.session.model.elements().keys().copied().collect();
        let _ = step_run(&mut app, "set beams", "model.set.create", json!({"name": "beams", "elements": all}));
        let _ = step_run(&mut app, "beam section", "model.section.create", json!({"name": "Tube", "set": "beams", "material": "Steel", "kind": {"type": "beam", "profile": {"type": "pipe", "radius": 40, "thickness": 4}, "orientation": [0, 1, 0]}}));
        shot(&mut app, &dir, "c05-section");
        let feet: Vec<u32> = app.session.model.nodes().iter().filter(|(_, n)| n.xyz[2].abs() < 1e-9).map(|(l, _)| *l).collect();
        let _ = step_run(&mut app, "set feet", "model.set.create", json!({"name": "feet", "nodes": feet}));
        let top: Vec<u32> = app.session.model.nodes().iter().filter(|(_, n)| (n.xyz[2] + 1.0).abs() < 1e-9 && n.xyz[0].abs() < 1e-9).map(|(l, _)| *l).collect();
        let _ = step_run(&mut app, "set corner", "model.set.create", json!({"name": "corner", "nodes": top}));
        let _ = step_run(&mut app, "fix feet", "model.boundary_condition.create", json!({"name": "Feet", "type": "fixed", "target": {"set": "feet"}}));
        let _ = step_run(&mut app, "push", "model.load.create", json!({"name": "Push", "type": "force", "target": {"set": "corner"}, "vector": [10000, 0, 0]}));
        let _ = step_run(&mut app, "step", "model.step.create", json!({"name": "Sway", "procedure": {"type": "static"}, "boundary_conditions": ["Feet"], "loads": ["Push"]}));
        shot(&mut app, &dir, "c06-setup");
        let _ = step_run(&mut app, "solve", "solve.static", json!({}));
        shot(&mut app, &dir, "c07-solved");
        results_tour(&mut app, &dir, "c", "Sway");
    }
}
