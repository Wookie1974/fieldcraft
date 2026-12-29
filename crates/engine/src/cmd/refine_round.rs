//! Fork-only refinement round (29 Dec): how a peak stress at a fillet or notch settles with
//! the mesh, from the default mesh up, hex and tet.

use serde_json::{Value, json};

use crate::Session;

/// (name, script, the faces of the concentration by surface kind, nominal stress per newton)
fn parts() -> Vec<(&'static str, Value, f64)> {
    use std::f64::consts::PI;
    // Stepped shaft: d 20 (z 0..50), D 40 (z 50..100), fillet r 2 on the small side.
    let shaft = json!([
        {"command": "solid.cylinder", "params": {"base": [0, 0, 0], "radius": 10, "height": 52, "body_name": "Shaft"}},
        {"command": "solid.cylinder", "params": {"base": [0, 0, 50], "radius": 20, "height": 50, "operation": "join", "targets": ["Shaft"]}},
        {"command": "solid.fillet", "params": {"edges": [[10, 0, 50]], "radius": 2}}
    ]);
    // Flat bar 40 wide (x), 5 thick, 120 long (z), two opposite U notches r 3, depth 5 (net width 30).
    let bar = json!([
        {"command": "solid.box", "params": {"corner": [-20, 0, 0], "length": 40, "width": 5, "height": 120, "body_name": "Bar"}},
        {"command": "solid.box", "params": {"corner": [-21, -1, 57], "length": 6, "width": 7, "height": 6, "operation": "cut", "targets": ["Bar"]}},
        {"command": "solid.box", "params": {"corner": [15, -1, 57], "length": 6, "width": 7, "height": 6, "operation": "cut", "targets": ["Bar"]}},
        {"command": "solid.fillet", "params": {"edges": [[-15, 2.5, 57], [-15, 2.5, 63], [15, 2.5, 57], [15, 2.5, 63]], "radius": 3}}
    ]);
    vec![("stepped-shaft", shaft, 1.0 / (PI * 100.0)), ("notched-bar", bar, 1.0 / (30.0 * 5.0))]
}

fn short(v: &Value, n: usize) -> String {
    v.to_string().chars().take(n).collect()
}

/// Solve `s` (meshed) pulled 1000 N along −z at z = 0, held axially at the top; the largest
/// first principal stress over the nodes with `z_lo <= z <= z_hi` (mm), over the nominal.
fn kt(s: &mut Session, nominal: f64, z_lo: f64, z_hi: f64) -> Result<(f64, usize), String> {
    let e = |r: crate::Result<Value>| r.map_err(|e| e.to_string());
    let mm = |x: f64| x * 1000.0;
    let nodes: Vec<(u32, [f64; 3])> = s.model.nodes().iter().map(|(l, n)| (*l, n.xyz.map(mm))).collect();
    let (zmin, zmax) = nodes.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), (_, p)| (a.min(p[2]), b.max(p[2])));
    let at = |z: f64| -> Vec<u32> { nodes.iter().filter(|(_, p)| (p[2] - z).abs() < 1e-6).map(|(l, _)| *l).collect() };
    let near = |q: [f64; 3]| nodes.iter().min_by(|a, b| d(a.1, q).total_cmp(&d(b.1, q))).map(|n| n.0).unwrap_or(0);
    fn d(a: [f64; 3], b: [f64; 3]) -> f64 {
        (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>()
    }
    let (top, bottom) = (at(zmax), at(zmin));
    e(s.execute("model.material.create", &json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000.0, "poisson": 0.3}})))?;
    let bodies: Vec<Value> = s.design.as_ref().map(|d| d.bodies.iter().map(|b| json!({"body": b.name})).collect()).unwrap_or_default();
    e(s.execute("model.set.create", &json!({"name": "all", "geometry": bodies})))?;
    e(s.execute("model.section.create", &json!({"name": "S", "set": "all", "material": "Steel", "kind": {"type": "solid"}})))?;
    e(s.execute("model.set.create", &json!({"name": "top", "nodes": top})))?;
    e(s.execute("model.set.create", &json!({"name": "bottom", "nodes": bottom})))?;
    let c = near([0.0, 0.0, zmax]);
    let side = near([5.0, 0.0, zmax]);
    e(s.execute("model.set.create", &json!({"name": "c", "nodes": [c]})))?;
    e(s.execute("model.set.create", &json!({"name": "side", "nodes": [side]})))?;
    e(s.execute("model.boundary_condition.create", &json!({"name": "Axial", "type": "displacement", "target": {"set": "top"}, "values": [null, null, 0.0]})))?;
    e(s.execute("model.boundary_condition.create", &json!({"name": "Pin", "type": "displacement", "target": {"set": "c"}, "values": [0.0, 0.0, 0.0]})))?;
    e(s.execute("model.boundary_condition.create", &json!({"name": "Turn", "type": "displacement", "target": {"set": "side"}, "values": [null, 0.0, 0.0]})))?;
    e(s.execute("model.load.create", &json!({"name": "Pull", "type": "force", "target": {"set": "bottom"}, "vector": [0.0, 0.0, -1000.0]})))?;
    e(s.execute("model.step.create", &json!({"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": ["Axial", "Pin", "Turn"], "loads": ["Pull"]})))?;
    let r = e(s.execute("solve.static", &json!({})))?;
    let region: Vec<u32> = nodes.iter().filter(|(_, p)| p[2] >= z_lo && p[2] <= z_hi).map(|(l, _)| *l).collect();
    let p = e(s.execute("solve.probe", &json!({"step": "Load", "nodes": region})))?;
    let mut peak = f64::NEG_INFINITY;
    let list = p.as_object().and_then(|o| o.values().find(|v| v.as_array().is_some_and(|a| a.first().is_some_and(|x| x.get("principal").is_some())))).cloned();
    for n in list.as_ref().and_then(Value::as_array).into_iter().flatten() {
        if let Some(v) = n["principal"][0].as_f64() {
            peak = peak.max(v);
        }
    }
    if !peak.is_finite() {
        return Err(format!("no principal stresses in the probe: {}", short(&p, 300)));
    }
    let _ = r;
    Ok((peak / (1000.0 * nominal), s.model.elements().len()))
}

#[test]
#[ignore = "fork-only refinement round"]
fn refine_round() {
    let only = std::env::var("FC_PART").ok();
    for (name, script, nominal) in parts() {
        if only.as_deref().is_some_and(|o| o != name) {
            continue;
        }
        eprintln!("\n### {name}");
        let (_d, mut native) = super::datum::tests::scripted(script);
        let dir = crate::tests::TempDir::new();
        let path = dir.path().join("part.step");
        native.execute("geometry.export.step", &json!({"path": path.to_str().unwrap()})).unwrap();
        let open = || {
            let mut s = Session::default();
            s.execute("geometry.open", &json!({"path": path.to_str().unwrap()})).unwrap();
            s
        };
        // The faces of the concentration: tori (the shaft's fillet) and cylinders that are not
        // the shaft's own (the notch roots), by name.
        let s0 = open();
        let body = s0.design.as_ref().unwrap().bodies[0].name.clone();
        let shape = s0.design.as_ref().unwrap().body(&body).unwrap();
        let surfaces = shape.face_surfaces().unwrap();
        let mut faces: Vec<Value> = Vec::new();
        for (f, srf) in shape.faces().iter().zip(surfaces) {
            match srf {
                Some(fieldcraft_geometry::FaceSurface::Torus { .. }) => faces.push(json!({"body": body, "face": f.name})),
                Some(fieldcraft_geometry::FaceSurface::Cylinder { radius, .. }) if (radius - 3.0).abs() < 1e-6 => faces.push(json!({"body": body, "face": f.name})),
                _ => {}
            }
        }
        eprintln!("concentration faces: {}", faces.len());
        let (z_lo, z_hi) = if name == "stepped-shaft" { (44.0, 56.0) } else { (52.0, 68.0) };
        let runs: Vec<(String, Vec<(&str, Value)>)> = vec![
            ("tet10 default".into(), vec![("mesh.tet.generate", json!({"order": 2}))]),
            ("hex8 auto default".into(), vec![("mesh.cells", json!({"default": "auto"}))]),
            ("hex20 auto default".into(), vec![("mesh.cells", json!({"default": "auto", "order": 2}))]),
            ("tet10 size 2".into(), vec![("mesh.tet.generate", json!({"order": 2, "size": 2}))]),
            ("hex20 auto size 2".into(), vec![("mesh.cells", json!({"default": "auto", "order": 2, "size": 2}))]),
            ("hex20 auto size 1".into(), vec![("mesh.cells", json!({"default": "auto", "order": 2, "size": 1}))]),
            (
                "tet10 local 0.4 at the concentration".into(),
                vec![("mesh.size.set", json!({"name": "Fillet", "size": 0.4, "faces": faces.clone()})), ("mesh.tet.generate", json!({"order": 2}))],
            ),
            (
                "hex20 auto local 0.4".into(),
                vec![("mesh.size.set", json!({"name": "Fillet", "size": 0.4, "faces": faces.clone()})), ("mesh.cells", json!({"default": "auto", "order": 2}))],
            ),
            (
                "tet10 local 0.2".into(),
                vec![("mesh.size.set", json!({"name": "Fillet", "size": 0.2, "faces": faces.clone()})), ("mesh.tet.generate", json!({"order": 2}))],
            ),
        ];
        for (label, steps) in runs {
            let mut s = open();
            let t = std::time::Instant::now();
            let mut ok = true;
            let mut note = String::new();
            for (id, p) in steps {
                match s.execute(id, &p) {
                    Ok(r) => {
                        if id.starts_with("mesh.cells") {
                            note = short(&json!(r["cells"].as_array().into_iter().flatten().map(|c| c["method"].clone()).collect::<Vec<_>>()), 80);
                        }
                    }
                    Err(e) => {
                        eprintln!("{label}: {id} REFUSED: {}", short(&json!(e.to_string()), 300));
                        ok = false;
                        break;
                    }
                }
            }
            if !ok {
                continue;
            }
            match kt(&mut s, nominal, z_lo, z_hi) {
                Ok((k, n)) => eprintln!("{label}: Kt {k:.3} ({n} el, {:.1} s) {note}", t.elapsed().as_secs_f64()),
                Err(e) => eprintln!("{label}: solve REFUSED {}", short(&json!(e), 300)),
            }
        }
    }
}
