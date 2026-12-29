//! Report-ready result pictures (fork-only prototype): a bracket solved and captured as the
//! window shows it, as the clean capture shows it, and as a report view, to `FC_UX_DIR`.

use serde_json::{Value, json};

use crate::ModelApp;
use crate::capture::CaptureSize;
use fieldcraft_engine::Session;

fn run(app: &mut ModelApp, id: &str, p: Value) {
    if let Err(e) = app.run(id, p.clone()) {
        eprintln!("RUN {id} {p} FAILED: {e}");
    }
}

/// Faces of body `Bracket` on the plane `x[axis] = at`.
fn faces_on(app: &ModelApp, axis: usize, at: f64) -> Vec<Value> {
    let b = app.session.design.as_ref().unwrap().body("Bracket").unwrap();
    b.faces()
        .iter()
        .zip(b.face_surfaces().unwrap())
        .filter_map(|(f, s)| match s {
            Some(fieldcraft_geometry::FaceSurface::Plane { normal, point }) if normal[axis].abs() > 1.0 - 1e-9 && (point[axis] - at).abs() < 1e-6 => {
                Some(json!({"body": "Bracket", "face": f.name}))
            }
            _ => None,
        })
        .collect()
}

/// The bracket of the walkthroughs, solved in tet10 with a pull on its free flange.
pub(crate) fn solved_bracket(dir: &str) -> ModelApp {
    let design = format!("{dir}/bracket.solidcraft");
    let script = json!({"commands": [
        {"command": "sketch.create", "params": {"plane": "XY", "name": "Profile"}},
        {"command": "sketch.line", "params": {"points": [[0, 0], [60, 0], [60, 8], [8, 8], [8, 50], [0, 50]], "closed": true}},
        {"command": "sketch.finish", "params": {}},
        {"command": "solid.extrude", "params": {"distance": 40, "body_name": "Bracket"}},
        {"command": "solid.fillet", "params": {"edges": [[8, 8, 20]], "radius": 4}},
        {"command": "solid.hole", "params": {"position": [40, 8, 20], "diameter": 8}},
        {"command": "solid.hole", "params": {"position": [8, 32, 20], "diameter": 8}}
    ]});
    std::fs::write(&design, fieldcraft_geometry::script_design(&script.to_string()).unwrap()).unwrap();
    let mut app = ModelApp::new(Session::default());
    run(&mut app, "geometry.open", json!({"path": design}));
    run(&mut app, "model.material.create", json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}, "density": 7.85e-9}));
    run(&mut app, "model.set.create", json!({"name": "all", "geometry": [{"body": "Bracket"}]}));
    run(&mut app, "model.section.create", json!({"name": "Solid", "set": "all", "material": "Steel", "kind": {"type": "solid"}}));
    let (fixed, loaded) = (faces_on(&app, 1, 50.0), faces_on(&app, 0, 60.0));
    run(&mut app, "model.set.create", json!({"name": "fixed", "geometry": fixed}));
    run(&mut app, "model.set.create", json!({"name": "loaded", "geometry": loaded}));
    run(&mut app, "model.boundary_condition.create", json!({"name": "Fix", "type": "fixed", "target": {"set": "fixed"}}));
    run(&mut app, "model.load.create", json!({"name": "Pull", "type": "force", "target": {"set": "loaded"}, "vector": [0, -2000, 0]}));
    run(&mut app, "mesh.tet.generate", json!({"size": 2.5, "order": "quadratic"}));
    run(&mut app, "model.step.create", json!({"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": ["Fix"], "loads": ["Pull"]}));
    run(&mut app, "solve.static", json!({}));
    run(&mut app, "results.contour", json!({"step": "Load", "field": "von_mises"}));
    run(&mut app, "results.deformed", json!({"step": "Load", "show": true, "scale": "auto"}));
    app
}

fn save(image: Result<egui::ColorImage, String>, path: &str) {
    eprintln!("{}", crate::control::save_screenshot(&image.unwrap(), Some(path)));
}

#[test]
#[ignore = "fork-only prototype pictures"]
fn report_pictures() {
    let Ok(dir) = std::env::var("FC_UX_DIR") else { return };
    let mut app = solved_bracket(&dir);
    let size = CaptureSize { width: 1500.0, height: 940.0, scale: 1.0 };
    let r = crate::control::capture_to(&mut app, size, Some(&format!("{dir}/r1-window.png")));
    eprintln!("{r}");
    save(app.capture_clean(CaptureSize { width: 1200.0, height: 800.0, scale: 2.0 }), &format!("{dir}/r2-clean.png"));
    // The report view: light theme, the part's faces without element edges, the sequential map,
    // the Max/Min pins and a title line.
    app.appearance.theme = "light".into();
    app.report_view = true;
    let style = app.ui.style;
    app.ui.style = fieldcraft_engine::view::Style::Shaded;
    crate::theme::REPORT_MAP.store(true, std::sync::atomic::Ordering::Relaxed);
    app.revision += 1;
    save(app.capture_clean(CaptureSize { width: 1200.0, height: 800.0, scale: 2.0 }), &format!("{dir}/r3-report.png"));
    app.ui.style = style;
    app.revision += 1;
    save(app.capture_clean(CaptureSize { width: 1200.0, height: 800.0, scale: 2.0 }), &format!("{dir}/r4-report-edges.png"));
    crate::theme::REPORT_MAP.store(false, std::sync::atomic::Ordering::Relaxed);
}
