//! Size study (fork only, 30 Dec): one part meshed at a chosen size, timed from meshing through
//! what the window builds to draw it, a section cut, a solve and switching results. One size per
//! process, so the peak memory (VmHWM) belongs to that size.
//!
//! FC_PART (bracket | block), FC_SIZE (mm), FC_ORDER (1 | 2), FC_SOLVE (0 | 1), FC_SIZE_DIR.

use std::time::Instant;

use serde_json::{Value, json};

use crate::ModelApp;
use crate::gpu::GpuScene;
use fieldcraft_engine::Session;

fn status_kb(key: &str) -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| s.lines().find(|l| l.starts_with(key)).and_then(|l| l.split_whitespace().nth(1)?.parse().ok()))
        .unwrap_or(0)
}

fn mem() -> Value {
    json!({"rss_mb": status_kb("VmRSS:") / 1024, "peak_mb": status_kb("VmHWM:") / 1024})
}

fn timed<T>(out: &mut serde_json::Map<String, Value>, what: &str, f: impl FnOnce() -> T) -> T {
    let t = Instant::now();
    let r = f();
    let s = t.elapsed().as_secs_f64();
    eprintln!("TIME {what}: {s:.3} s {}", mem());
    out.insert(what.into(), json!((s * 1000.0).round() / 1000.0));
    r
}

fn part(dir: &str, name: &str) -> String {
    let path = format!("{dir}/{name}.step");
    if std::path::Path::new(&path).exists() {
        return path;
    }
    let commands = match name {
        // An L bracket, 80 × 50 × 60 mm, 8 mm walls, a 6 mm inside fillet, two 10 mm holes.
        "bracket" => json!([
            {"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 80, "width": 50, "height": 8, "body_name": "Bracket"}},
            {"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 8, "width": 50, "height": 60, "body_name": "Wall"}},
            {"command": "solid.combine", "params": {"target": "Bracket", "tools": ["Wall"], "operation": "join"}},
            {"command": "solid.fillet", "params": {"edges": [[8, 25, 8]], "radius": 6}},
            {"command": "solid.cylinder", "params": {"center": [50, 25, -1], "radius": 5, "height": 10, "body_name": "H1", "operation": "cut"}},
            {"command": "solid.cylinder", "params": {"center": [-1, 25, 40], "axis": [1, 0, 0], "radius": 5, "height": 10, "body_name": "H2", "operation": "cut"}}
        ]),
        // A plain block, 60 × 40 × 20 mm: structured bricks.
        _ => json!([{"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 60, "width": 40, "height": 20, "body_name": "Block"}}]),
    };
    let design = format!("{dir}/{name}.solidcraft");
    std::fs::write(&design, fieldcraft_geometry::script_design(&json!({"commands": commands}).to_string()).unwrap()).unwrap();
    let mut s = Session::default();
    s.execute("geometry.open", &json!({"path": design})).unwrap();
    s.execute("geometry.export.step", &json!({"path": path})).unwrap();
    path
}

/// What the window builds before the viewport shows a change: the scene, the symbols and the
/// overlay, and their GPU buffers.
fn draw(app: &mut ModelApp) -> Value {
    let t = Instant::now();
    let (_, scene) = app.scene();
    let (tris, lines) = (scene.tris.len(), scene.lines.len());
    let scene_s = t.elapsed().as_secs_f64();
    let g = GpuScene::from_scene(&app.scene.1, 1.0);
    let gpu_s = t.elapsed().as_secs_f64() - scene_s;
    let bytes = g.tris.len() + g.lines.len() + g.fills.len() + g.top_lines.len();
    let u = Instant::now();
    let _ = app.symbols();
    let symbols_s = u.elapsed().as_secs_f64();
    let u = Instant::now();
    let _ = app.overlay();
    let overlay_s = u.elapsed().as_secs_f64();
    json!({"scene_s": scene_s, "gpu_buffers_s": gpu_s, "symbols_s": symbols_s, "overlay_s": overlay_s, "total_s": t.elapsed().as_secs_f64(), "tris": tris, "lines": lines, "gpu_mb": bytes / (1 << 20)})
}

/// Orbit `steps` times; per step what the window rebuilds (nothing, when the caches hold).
fn orbit(app: &mut ModelApp, steps: usize) -> Value {
    let mut worst: f64 = 0.0;
    let t = Instant::now();
    for _ in 0..steps {
        let s = Instant::now();
        app.cam.orbit(0.05, 0.02);
        let (key, _) = app.scene();
        if app.viewport.uploaded != Some(key) {
            let _ = GpuScene::from_scene(&app.scene.1, 1.0);
            app.viewport.uploaded = Some(key);
        }
        let _ = app.symbols();
        let _ = app.overlay();
        worst = worst.max(s.elapsed().as_secs_f64());
    }
    json!({"mean_ms": t.elapsed().as_secs_f64() * 1000.0 / steps as f64, "worst_ms": worst * 1000.0})
}

#[test]
#[ignore = "fork-only size study"]
fn size_study() {
    let Ok(dir) = std::env::var("FC_SIZE_DIR") else { return };
    let name = std::env::var("FC_PART").unwrap_or_else(|_| "bracket".into());
    let size: f64 = std::env::var("FC_SIZE").ok().and_then(|s| s.parse().ok()).unwrap_or(4.0);
    let order: u32 = std::env::var("FC_ORDER").ok().and_then(|s| s.parse().ok()).unwrap_or(2);
    let solve = std::env::var("FC_SOLVE").is_ok_and(|s| s == "1");
    let path = part(&dir, &name);
    let mut out = serde_json::Map::new();
    out.insert("part".into(), json!(name));
    out.insert("size_mm".into(), json!(size));
    out.insert("order".into(), json!(order));
    let mut app = ModelApp::new(Session::default());
    timed(&mut out, "open_s", || app.run("geometry.open", json!({"path": path})).unwrap());
    let body = app.session.design.as_ref().unwrap().bodies[0].name.clone();
    let mesh = if name == "block" {
        timed(&mut out, "mesh_s", || app.run("mesh.hex.generate", json!({"body": body, "size": size, "order": order})))
    } else {
        let o = if order == 2 { "quadratic" } else { "linear" };
        timed(&mut out, "mesh_s", || app.run("mesh.tet.generate", json!({"body": body, "size": size, "order": o})))
    };
    if let Err(e) = &mesh {
        out.insert("mesh_error".into(), json!(e.to_string()));
        println!("RESULT {}", Value::Object(out));
        return;
    }
    let nodes = app.session.model.nodes().len();
    out.insert("nodes".into(), json!(nodes));
    out.insert("elements".into(), json!(app.session.model.elements().len()));
    out.insert("unknowns".into(), json!(3 * nodes));
    out.insert("mem_after_mesh".into(), mem());
    timed(&mut out, "display_s", || {
        app.display();
    });
    out.insert("first_draw".into(), draw(&mut app));
    out.insert("orbit".into(), orbit(&mut app, 30));
    // A section through the middle, then off again.
    let _ = app.run("view.section", json!({"plane": "y"}));
    out.insert("cut_draw".into(), draw(&mut app));
    // Dragging the section plane: each position a new scene.
    let cuts: usize = std::env::var("FC_CUTS").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    if cuts > 0 {
        let t = Instant::now();
        for i in 0..cuts {
            let _ = app.run("view.section", json!({"plane": "y", "at": 10.0 + 30.0 * i as f64 / cuts as f64}));
            let _ = draw(&mut app);
        }
        out.insert("cut_move_mean_s".into(), json!(t.elapsed().as_secs_f64() / cuts as f64));
    }
    out.insert("cut_orbit".into(), orbit(&mut app, 10));
    let _ = app.run("view.section", json!({"off": true}));
    out.insert("mem_after_draw".into(), mem());
    if solve {
        let base: Vec<u32> = app
            .session
            .model
            .nodes()
            .iter()
            .filter(|(_, n)| fieldcraft_model::units::to_geometry_length(n.xyz[2]).abs() < 1e-6)
            .map(|(l, _)| *l)
            .collect();
        let setup = [
            ("model.material.create", json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}, "density": 7.85e-9})),
            ("model.set.create", json!({"name": "all", "geometry": [{"body": body}]})),
            ("model.section.create", json!({"name": "Solid", "set": "all", "material": "Steel", "kind": {"type": "solid"}})),
            ("model.set.create", json!({"name": "base", "nodes": base})),
            ("model.boundary_condition.create", json!({"name": "Fix", "type": "fixed", "target": {"set": "base"}})),
            ("model.load.create", json!({"name": "g", "type": "gravity", "acceleration": [0, 0, -98100]})),
            ("model.step.create", json!({"name": "Weight", "procedure": {"type": "static"}, "boundary_conditions": ["Fix"], "loads": ["g"]})),
        ];
        for (id, p) in setup {
            if let Err(e) = app.run(id, p) {
                eprintln!("SETUP {id}: {e}");
            }
        }
        let mut p = json!({});
        if let Some(n) = std::env::var("FC_MAX_FACTOR").ok().and_then(|s| s.parse::<u64>().ok()) {
            p["max_factor_entries"] = json!(n);
        }
        let solved = timed(&mut out, "solve_s", || app.run("solve.static", p));
        out.insert("mem_after_solve".into(), mem());
        match solved {
            Err(e) => {
                out.insert("solve_error".into(), json!(e.to_string().chars().take(300).collect::<String>()));
            }
            Ok(_) => {
                app.ui.select_workspace(crate::Workspace::Results);
                let _ = app.run("results.contour", json!({"step": "Weight", "field": "von_mises"}));
                let t = Instant::now();
                let _ = app.plot();
                let plot_s = t.elapsed().as_secs_f64();
                out.insert("results_first".into(), json!({"plot_s": plot_s, "draw": draw(&mut app)}));
                let _ = app.run("results.contour", json!({"step": "Weight", "field": "displacement"}));
                let t = Instant::now();
                let _ = app.plot();
                let plot_s = t.elapsed().as_secs_f64();
                out.insert("results_switch".into(), json!({"plot_s": plot_s, "draw": draw(&mut app)}));
                out.insert("results_orbit".into(), orbit(&mut app, 10));
                let _ = app.run("view.section", json!({"plane": "y"}));
                out.insert("results_cut".into(), draw(&mut app));
                out.insert("mem_after_results".into(), mem());
            }
        }
    }
    println!("RESULT {}", Value::Object(out));
}
