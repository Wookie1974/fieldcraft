//! Fork-only scale study: bolted plate stacks of about 20, 100 and 500 bodies taken through
//! import, checks, touching faces, meshing, contacts and a static solve, timing each step and
//! reading the process's memory. `FC_SCALE_UNITS` (units of 6 bodies), `FC_SCALE_DIR`.

use serde_json::{Value, json};

use crate::Session;

fn rss() -> (u64, u64) {
    let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let kb = |k: &str| s.lines().find(|l| l.starts_with(k)).and_then(|l| l.split_whitespace().nth(1)).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
    (kb("VmRSS:") / 1024, kb("VmHWM:") / 1024)
}

fn step(s: &mut Session, what: &str, id: &str, p: Value) -> Option<Value> {
    let t = std::time::Instant::now();
    let r = s.execute(id, &p);
    let (now, peak) = rss();
    let secs = t.elapsed().as_secs_f64();
    match &r {
        Ok(v) => eprintln!("STEP {what:<22} {secs:8.2} s  rss {now:6} MB  peak {peak:6} MB  {}", v.to_string().chars().take(260).collect::<String>()),
        Err(e) => eprintln!("STEP {what:<22} {secs:8.2} s  rss {now:6} MB  peak {peak:6} MB  FAILED: {}", e.to_string().chars().take(400).collect::<String>()),
    }
    r.ok()
}

/// One unit at `x`: a base plate, a top plate on it and four bolts through both (holes the bolts'
/// size, so each bolt touches both plates on its whole shank).
fn unit(k: usize, x: f64) -> Vec<Value> {
    let (base, top) = (format!("Base{k}"), format!("Top{k}"));
    let mut c = vec![
        json!({"command": "solid.box", "params": {"length": 100, "width": 100, "height": 10, "corner": [x, 0, 0], "body_name": base, "operation": "new_body"}}),
        json!({"command": "solid.box", "params": {"length": 100, "width": 100, "height": 10, "corner": [x, 0, 10], "body_name": top, "operation": "new_body"}}),
    ];
    for (j, (bx, by)) in [(20.0, 20.0), (80.0, 20.0), (20.0, 80.0), (80.0, 80.0)].into_iter().enumerate() {
        c.push(json!({"command": "solid.cylinder", "params": {"base": [x + bx, by, -1], "radius": 5, "height": 22, "operation": "cut", "targets": [base.clone(), top.clone()]}}));
        c.push(json!({"command": "solid.cylinder", "params": {"base": [x + bx, by, -5], "radius": 5, "height": 30, "operation": "new_body", "body_name": format!("Bolt{k}_{j}")}}));
    }
    c
}

/// The chordal tolerance mesh.cells used (its default when none was given is not in the reply).
fn params_tolerance(_m: &Value) -> f64 {
    std::env::var("FC_SCALE_TOL").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0)
}

#[test]
#[ignore = "fork-only scale study"]
fn scale_study() {
    let Ok(units) = std::env::var("FC_SCALE_UNITS").map(|u| u.parse::<usize>().unwrap()) else { return };
    let dir = std::env::var("FC_SCALE_DIR").unwrap();
    let size: f64 = std::env::var("FC_SCALE_SIZE").ok().and_then(|v| v.parse().ok()).unwrap_or(6.0);
    let commands: Vec<Value> = (0..units).flat_map(|k| unit(k, 130.0 * k as f64)).collect();
    eprintln!("UNITS {units} -> {} bodies, mesh size {size}", units * 6);
    let t = std::time::Instant::now();
    let bytes = fieldcraft_geometry::script_design(&json!({"commands": commands}).to_string()).unwrap();
    eprintln!("STEP {:<22} {:8.2} s", "build design", t.elapsed().as_secs_f64());
    let design = format!("{dir}/stack{units}.solidcraft");
    std::fs::write(&design, bytes).unwrap();
    let mut s = Session::default();
    step(&mut s, "open design", "geometry.open", json!({"path": design}));
    let step_path = format!("{dir}/stack{units}.step");
    step(&mut s, "export STEP", "geometry.export.step", json!({"path": step_path}));
    let mut s = Session::default();
    let opened = step(&mut s, "import STEP", "geometry.open", json!({"path": step_path}));
    let bodies = opened.as_ref().and_then(|v| v["bodies"].as_array().map(Vec::len)).unwrap_or(0);
    eprintln!("CHECK bodies imported {bodies} of {}", units * 6);
    // Placement: every unit's base plate where it was built.
    if let Some(d) = s.design.as_deref() {
        let mut misplaced = 0;
        for k in 0..units {
            if let Some(b) = d.body(&format!("Base{k}")) {
                let m = b.measure().unwrap();
                let lo = m.bbox_min;
                if (lo[0] - 130.0 * k as f64).abs() > 1e-6 || lo[1].abs() > 1e-6 || lo[2].abs() > 1e-6 {
                    misplaced += 1;
                }
            } else {
                misplaced += 1;
            }
        }
        eprintln!("CHECK base plates misplaced or missing: {misplaced}");
    }
    step(&mut s, "geometry.check", "geometry.check", json!({"size": size}));
    let bonds = if std::env::var_os("FC_SKIP_BOND").is_none() { step(&mut s, "touching (bond.find)", "interaction.bond.find", json!({})) } else { None };
    if let Some(b) = bonds {
        let pairs = b["pairs"].as_array().or_else(|| b["bonds"].as_array()).map(Vec::len);
        eprintln!("CHECK touching pairs {pairs:?} (expected {} = 9 per unit)", 9 * units);
    }
    let cells = std::env::var_os("FC_CELLS").is_some();
    let meshed = if cells {
        let mut params = json!({"size": size, "default": "tet"});
        if let Some(tol) = std::env::var("FC_SCALE_TOL").ok().and_then(|v| v.parse::<f64>().ok()) {
            params["tolerance"] = json!(tol);
        }
        step(&mut s, "mesh.cells (tet, tied)", "mesh.cells", params)
    } else {
        step(&mut s, "mesh.tet.generate", "mesh.tet.generate", json!({"size": size}))
    };
    if let Some(m) = meshed.as_ref().filter(|_| cells) {
        let joined: Vec<&str> = m["interfaces"].as_array().into_iter().flatten().filter_map(|i| i["joined"].as_str()).collect();
        let tied = joined.iter().filter(|j| j.contains("tie")).count();
        eprintln!("CHECK cells {} interfaces {} (tied {tied}, merged {}), elements {}, warnings {}", m["cells"].as_array().map_or(0, Vec::len), joined.len(), joined.iter().filter(|j| **j == "merged").count(), m["elements"], m["warnings"]);
        // Every "apart" interface's element faces: are they in a tie's surfaces all the same?
        let mut tied_faces: std::collections::BTreeSet<fieldcraft_model::ElementFace> = std::collections::BTreeSet::new();
        for (name, _) in s.model.ties() {
            for side in ["_main", "_secondary"] {
                if let Some(r) = s.model.resolve_set_partial(&format!("{name}{side}")) {
                    tied_faces.extend(r.faces);
                }
            }
        }
        let apart: Vec<&Value> = m["interfaces"].as_array().into_iter().flatten().filter(|i| i["joined"] == "apart").collect();
        eprintln!("CHECK apart interfaces {}: {}", apart.len(), apart.iter().take(4).map(|i| format!("{} {}", i["cells"], i["contact"])).collect::<Vec<_>>().join("; "));
        if !apart.is_empty() {
            let design = s.design.clone().unwrap();
            let shapes: Vec<&fieldcraft_geometry::Shape> = design.bodies.iter().collect();
            let chordal = params_tolerance(&m);
            let meetings = super::cells::interfaces::contact_meetings(&s.model, &shapes, chordal, |_, _| false).unwrap();
            let (mut faces, mut covered) = (0usize, 0usize);
            for mt in &meetings {
                let key = json!([mt.a.face, mt.b.face]);
                if !apart.iter().any(|i| i["contact"] == key && i["cells"] == json!([mt.a.body, mt.b.body])) {
                    continue;
                }
                let zr = |fs: &[fieldcraft_model::ElementFace]| -> (f64, f64, usize) {
                    let mut lo = f64::INFINITY; let mut hi = f64::NEG_INFINITY;
                    for f in fs { for n in s.model.face_nodes(*f).unwrap_or_default() { let z = crate::units::to_geometry_point(s.model.node(n).unwrap().xyz)[2]; lo = lo.min(z); hi = hi.max(z); } }
                    (lo, hi, fs.len())
                };
                let m2 = super::cells::interfaces::matching(&s.model, &mt.a, &mt.b, 1e-9);
                eprintln!("APART {} {} z {:?} | {} {} z {:?} match {:?}", mt.a.body, mt.a.face, zr(&mt.a.faces), mt.b.body, mt.b.face, zr(&mt.b.faces), std::mem::discriminant(&m2));
                for f in mt.a.faces.iter().chain(&mt.b.faces) {
                    faces += 1;
                    covered += usize::from(tied_faces.contains(f));
                }
            }
            eprintln!("CHECK apart element faces {faces}, of them in a tie surface {covered}");
        }
    }
    if let Some(m) = meshed.filter(|_| !cells) {
        let n = m["bodies"].as_array().map(Vec::len).unwrap_or(0);
        let el: u64 = m["bodies"].as_array().into_iter().flatten().filter_map(|b| b["elements"].as_u64()).sum();
        eprintln!("CHECK meshed bodies {n} of {}, elements {el}, warnings {}", units * 6, m["warnings"]);
    }
    let c = step(&mut s, "contact.find", "interaction.contact.find", json!({}));
    if let Some(c) = c {
        eprintln!("CHECK mesh parts {} (expected {units}: each unit joined), touching {}", c["parts"], c["touching"].as_array().map_or(0, Vec::len));
    }
    let m = &s.model;
    let mm = crate::units::to_geometry_point;
    let faces_at = |z: f64| -> Vec<Value> {
        m.elements()
            .iter()
            .flat_map(|(&e, el)| (1..=el.kind.faces().len() as u8).map(move |f| (e, f)))
            .filter(|&(e, f)| m.face_nodes(fieldcraft_model::ElementFace { element: e, face: f }).unwrap_or_default().iter().all(|n| m.node(*n).is_some_and(|nd| (mm(nd.xyz)[2] - z).abs() < 1e-6)))
            .map(|(e, f)| json!({"element": e, "face": f}))
            .collect()
    };
    let (bottom, top) = (faces_at(0.0), faces_at(20.0));
    let all: Vec<u32> = m.elements().keys().copied().collect();
    step(&mut s, "sets", "model.set.create", json!({"name": "all", "elements": all}));
    step(&mut s, "set bottom", "model.set.create", json!({"name": "bottom", "faces": bottom}));
    step(&mut s, "set top", "model.set.create", json!({"name": "top", "faces": top}));
    step(&mut s, "material", "model.material.create", json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}}));
    step(&mut s, "section", "model.section.create", json!({"name": "Solid", "set": "all", "material": "Steel", "kind": {"type": "solid"}}));
    step(&mut s, "bc", "model.boundary_condition.create", json!({"name": "Fix", "type": "fixed", "target": {"set": "bottom"}}));
    step(&mut s, "load", "model.load.create", json!({"name": "Press", "type": "pressure", "set": "top", "magnitude": 1}));
    step(&mut s, "step", "model.step.create", json!({"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": ["Fix"], "loads": ["Press"]}));
    {
        let t = std::time::Instant::now();
        let names: Vec<String> = s.model.sets().keys().cloned().collect();
        let mut members = 0usize;
        for n in &names {
            members += s.model.resolve_set_partial(n).map_or(0, |r| r.faces.len() + r.nodes.len());
        }
        eprintln!("PROFILE resolving all {} sets: {:.2} s ({members} members)", names.len(), t.elapsed().as_secs_f64());
        let t = std::time::Instant::now();
        let g = fieldcraft_render::glyphs::Glyphs::from_model(&s.model);
        eprintln!("PROFILE glyphs from model: {:.2} s ({})", t.elapsed().as_secs_f64(), g.model_unit());
    }
    step(&mut s, "model.check", "model.check", json!({}));
    let solved = step(&mut s, "solve.static", "solve.static", json!({}));
    if let Some(r) = solved {
        // The top faces exclude the bolt heads' tops (z = 25), so the load is the plates' top area
        // less the holes: 100 × 100 − 4 π 5² per unit, at 1 MPa.
        let area = units as f64 * (100.0 * 100.0 - 4.0 * std::f64::consts::PI * 25.0);
        eprintln!("CHECK applied {} reaction {} expected |F| {area:.1} N, dofs {}", r["applied_total"], r["reaction_total"], r["dofs"]);
    }
    step(&mut s, "results.contour", "results.contour", json!({"step": "Load", "field": "von_mises"}));
    let t = std::time::Instant::now();
    let pic = format!("{dir}/stack{units}.png");
    step(&mut s, "view.image.save", "view.image.save", json!({"path": pic, "size": [1600, 1000]}));
    eprintln!("DONE {:.1} s", t.elapsed().as_secs_f64());
}

#[test]
#[ignore = "fork-only probe"]
fn tessellation_tags_probe() {
    let commands: Vec<Value> = unit(0, 0.0);
    let bytes = fieldcraft_geometry::script_design(&json!({"commands": commands}).to_string()).unwrap();
    let d = fieldcraft_geometry::open_design(&bytes).unwrap();
    let base = d.body("Base0").unwrap();
    for tol in [2.2, 11.0] {
        let mesh = base.tessellate(tol).unwrap();
        let mut z: std::collections::BTreeMap<u32, (f64, f64, usize)> = std::collections::BTreeMap::new();
        for (tri, &f) in mesh.triangles.iter().zip(&mesh.tri_face) {
            let e = z.entry(f).or_insert((f64::INFINITY, f64::NEG_INFINITY, 0));
            for &v in tri {
                let p = mesh.positions[v as usize];
                e.0 = e.0.min(p[2]);
                e.1 = e.1.max(p[2]);
            }
            e.2 += 1;
        }
        eprintln!("TOL {tol}: faces {} tags {:?}", base.faces().len(), z.iter().map(|(k, v)| format!("{k}:{}:z{:.0}-{:.0}:n{}", base.faces().get(*k as usize).map_or("?", |f| f.name.as_str()), v.0, v.1, v.2)).collect::<Vec<_>>());
    }
}
