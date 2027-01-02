//! Shell census (fork only, round 34): thin-walled parts made in SolidCraft, taken through
//! STEP, then Midsurface, Surface Mesh (quad4) and one shell section per thickness; per part
//! where the route stops and what it reports. `FC_SHELL` = a part name, or empty for all.

use serde_json::{Value, json};

use crate::Session;

fn bx(corner: [f64; 3], size: [f64; 3], body: Option<&str>, op: &str) -> Value {
    let mut p = json!({"corner": corner, "length": size[0], "width": size[1], "height": size[2]});
    match body {
        Some(b) => p["body_name"] = json!(b),
        None => {
            p["operation"] = json!(op);
            p["targets"] = json!(["Part"]);
        }
    }
    json!({"command": "solid.box", "params": p})
}

fn cyl(base: [f64; 3], r: f64, h: f64, axis: &str, body: Option<&str>, op: &str) -> Value {
    let mut p = json!({"base": base, "radius": r, "height": h, "axis": axis});
    match body {
        Some(b) => p["body_name"] = json!(b),
        None => {
            p["operation"] = json!(op);
            p["targets"] = json!(["Part"]);
        }
    }
    json!({"command": "solid.cylinder", "params": p})
}

fn profile(plane: &str, points: &[[f64; 2]], depth: f64) -> Vec<Value> {
    vec![
        json!({"command": "sketch.create", "params": {"plane": plane, "name": "Profile"}}),
        json!({"command": "sketch.line", "params": {"points": points, "closed": true}}),
        json!({"command": "sketch.finish", "params": {}}),
        json!({"command": "solid.extrude", "params": {"distance": depth, "body_name": "Part"}}),
    ]
}

/// The parts: (name, what it is, script, element size).
pub(super) fn parts() -> Vec<(&'static str, &'static str, Vec<Value>, f64)> {
    let mut out = Vec::new();
    // 1 Sheet-metal angle, 2 mm, bent with inner radius 2.
    let mut v = profile("XY", &[[0.0, 0.0], [60.0, 0.0], [60.0, 2.0], [2.0, 2.0], [2.0, 40.0], [0.0, 40.0]], 40.0);
    v.push(json!({"command": "solid.fillet", "params": {"edges": [[2, 2, 20]], "radius": 2}}));
    v.push(json!({"command": "solid.fillet", "params": {"edges": [[0, 0, 20]], "radius": 4}}));
    out.push(("angle-bent", "sheet-metal angle with a bend", v.clone(), 4.0));
    // 2 The same with two holes.
    let mut w = v;
    w.push(cyl([40.0, -1.0, 20.0], 4.0, 5.0, "Y", None, "cut"));
    w.push(cyl([-1.0, 25.0, 20.0], 4.0, 5.0, "X", None, "cut"));
    out.push(("angle-bent-holes", "bent angle with a hole in each leg", w, 3.0));
    // 3 Channel, 3 mm, sharp corners.
    out.push((
        "channel",
        "channel",
        profile("XY", &[[0.0, 0.0], [80.0, 0.0], [80.0, 40.0], [77.0, 40.0], [77.0, 3.0], [3.0, 3.0], [3.0, 40.0], [0.0, 40.0]], 200.0),
        6.0,
    ));
    // 4 Box section 60 x 40, 3 mm.
    out.push((
        "box-section",
        "rectangular tube",
        vec![bx([0.0, 0.0, 0.0], [60.0, 40.0, 200.0], Some("Part"), ""), bx([3.0, 3.0, -1.0], [54.0, 34.0, 202.0], None, "cut")],
        6.0,
    ));
    // 5 Hat section, 2 mm.
    out.push((
        "hat",
        "hat section",
        profile(
            "XY",
            &[
                [0.0, 0.0],
                [22.0, 0.0],
                [22.0, 28.0],
                [48.0, 28.0],
                [48.0, 0.0],
                [70.0, 0.0],
                [70.0, 2.0],
                [50.0, 2.0],
                [50.0, 30.0],
                [20.0, 30.0],
                [20.0, 2.0],
                [0.0, 2.0],
            ],
            150.0,
        ),
        4.0,
    ));
    // 6 Z section, 3 mm.
    out.push((
        "z-section",
        "Z section",
        profile("XY", &[[0.0, 0.0], [30.0, 0.0], [30.0, 57.0], [60.0, 57.0], [60.0, 60.0], [27.0, 60.0], [27.0, 3.0], [0.0, 3.0]], 200.0),
        6.0,
    ));
    // 7 Ribbed panel: plate 4, three ribs 3 x 30.
    let mut v = vec![bx([0.0, 0.0, 0.0], [200.0, 150.0, 4.0], Some("Part"), "")];
    for y in [35.0, 73.5, 112.0] {
        v.push(bx([0.0, y, 4.0], [200.0, 3.0, 30.0], None, "join"));
    }
    out.push(("ribbed-panel", "plate with three ribs", v, 6.0));
    // 8 Stiffened plate: plate 5, two T stiffeners (web 4 x 40, flange 40 x 4).
    let mut v = vec![bx([0.0, 0.0, 0.0], [300.0, 200.0, 5.0], Some("Part"), "")];
    for y in [60.0, 140.0] {
        v.push(bx([0.0, y - 2.0, 5.0], [300.0, 4.0, 40.0], None, "join"));
        v.push(bx([0.0, y - 20.0, 45.0], [300.0, 40.0, 4.0], None, "join"));
    }
    out.push(("stiffened-plate", "plate with two T stiffeners", v, 8.0));
    // 9 Tank with a nozzle: shell R 100, 4 mm, flat ends 4 mm, nozzle R 20, 3 mm.
    out.push((
        "tank-nozzle",
        "tank with flat ends and a nozzle",
        vec![
            cyl([0.0, 0.0, 0.0], 100.0, 300.0, "X", Some("Part"), ""),
            cyl([150.0, 0.0, 0.0], 20.0, 150.0, "Z", None, "join"),
            cyl([4.0, 0.0, 0.0], 96.0, 292.0, "X", None, "cut"),
            cyl([150.0, 0.0, 50.0], 17.0, 101.0, "Z", None, "cut"),
        ],
        10.0,
    ));
    // 10 Stepped plate, 4 and 6 mm.
    out.push((
        "stepped-plate",
        "plate of two thicknesses",
        vec![bx([0.0, 0.0, 0.0], [200.0, 100.0, 4.0], Some("Part"), ""), bx([100.0, 0.0, 4.0], [100.0, 100.0, 2.0], None, "join")],
        6.0,
    ));
    // 11 Perforated plate, 3 mm, six holes.
    let mut v = vec![bx([0.0, 0.0, 0.0], [200.0, 100.0, 3.0], Some("Part"), "")];
    for (x, y) in [(40.0, 30.0), (100.0, 30.0), (160.0, 30.0), (40.0, 70.0), (100.0, 70.0), (160.0, 70.0)] {
        v.push(cyl([x, y, -1.0], 6.0, 5.0, "Z", None, "cut"));
    }
    out.push(("perforated-plate", "plate with six holes", v, 4.0));
    // 12 Tapered plate, 3 to 5 mm.
    out.push(("tapered-plate", "plate tapering from 3 to 5 mm", profile("XZ", &[[0.0, 0.0], [200.0, 0.0], [200.0, 5.0], [0.0, 3.0]], 100.0), 6.0));
    // 13 Round tube R 30, 3 mm.
    out.push((
        "pipe",
        "round tube",
        vec![cyl([0.0, 0.0, 0.0], 30.0, 200.0, "Z", Some("Part"), ""), cyl([0.0, 0.0, -1.0], 27.0, 202.0, "Z", None, "cut")],
        6.0,
    ));
    // 14 Open box (housing), 3 mm.
    out.push((
        "open-box",
        "open box",
        vec![bx([0.0, 0.0, 0.0], [120.0, 80.0, 60.0], Some("Part"), ""), bx([3.0, 3.0, 3.0], [114.0, 74.0, 60.0], None, "cut")],
        6.0,
    ));
    out
}

/// A session with the part opened from STEP.
#[allow(dead_code)]
pub(super) fn open_part(name: &str) -> Option<(crate::tests::TempDir, Session, f64)> {
    let (_, _, script, size) = parts().into_iter().find(|p| p.0 == name)?;
    let built = std::panic::catch_unwind(|| super::datum::tests::scripted(Value::Array(script)));
    let Ok((_d, mut native)) = built else { return None };
    let dir = crate::tests::TempDir::new();
    let path = dir.path().join("part.step");
    native.execute("geometry.export.step", &json!({"path": path.to_str().unwrap_or_default()})).ok()?;
    // FC_KEEP_STEP: a folder to keep each part's STEP file in, for a kernel repro.
    if let Ok(keep) = std::env::var("FC_KEEP_STEP") {
        let _ = std::fs::copy(&path, std::path::Path::new(&keep).join(format!("{name}.step")));
    }
    let mut s = Session::default();
    s.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).ok()?;
    s.execute("geometry.open", &json!({"path": path.to_str().unwrap_or_default()})).ok()?;
    Some((dir, s, size))
}

/// Midsurface, quad shells and sections: (the session, per stage what it said or where it
/// stopped).
#[allow(dead_code)]
pub(super) fn shell_route(s: &mut Session, size: f64) -> Value {
    let body = s.design.as_ref().and_then(|d| d.bodies.first()).map(|b| b.name.clone()).unwrap_or_default();
    let mut out = json!({});
    let mid = match s.execute("geometry.midsurface", &json!({"name": "Mid", "body": body})) {
        Err(e) => {
            out["stopped"] = json!(format!("midsurface: {e}"));
            return out;
        }
        Ok(m) => m,
    };
    out["sheets"] = json!(mid["sheets"].as_array().map(Vec::len));
    out["thicknesses"] = json!(mid["thicknesses"].as_array().into_iter().flatten().map(|t| t["thickness"].clone()).collect::<Vec<_>>());
    out["uncovered"] = json!(
        mid["uncovered"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|u| format!("{} ({})", u["face"].as_str().unwrap_or(""), u["reason"].as_str().unwrap_or("")))
            .collect::<Vec<_>>()
    );
    out["mid_warnings"] = mid["warnings"].clone();
    out["area"] = mid["area"].clone();
    let surface = mid["body"].as_str().unwrap_or_default().to_string();
    match s.execute("mesh.shell", &json!({"size": size, "kind": "quad4", "body": surface})) {
        Err(e) => {
            out["stopped"] = json!(format!("mesh.shell: {e}"));
            return out;
        }
        Ok(m) => {
            out["elements"] = m["elements"].clone();
            out["quads"] = m["quads"].clone();
            out["triangles"] = m["triangles"].clone();
            out["free_curves"] = m["free_curves"].clone();
            out["shell_warnings"] = m["warnings"].clone();
            out["junction_edges"] = m["junction_edges"].clone();
        }
    }
    // One section per thickness, as Midsurface lists them.
    let _ = s.execute("model.material.create", &json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}}));
    for (i, t) in mid["thicknesses"].as_array().into_iter().flatten().enumerate() {
        let set = format!("t{i}");
        if let Err(e) = s.execute("model.set.create", &json!({"name": set, "geometry": t["geometry"]})) {
            out["stopped"] = json!(format!("thickness set {i}: {e}"));
            return out;
        }
        if let Err(e) = s.execute(
            "model.section.create",
            &json!({"name": format!("s{i}"), "set": set, "material": "Steel", "kind": {"type": "shell", "thickness": t["thickness"]}}),
        ) {
            out["stopped"] = json!(format!("section {i}: {e}"));
            return out;
        }
    }
    // Pieces of the mesh connected through shared nodes.
    let mut parent: std::collections::BTreeMap<u32, u32> = s.model.nodes().keys().map(|&l| (l, l)).collect();
    fn find(p: &mut std::collections::BTreeMap<u32, u32>, x: u32) -> u32 {
        let mut r = x;
        while let Some(&q) = p.get(&r) {
            if q == r {
                break;
            }
            r = q;
        }
        p.insert(x, r);
        r
    }
    for e in s.model.elements().values() {
        let Some(&first) = e.nodes.first() else { continue };
        for &n in &e.nodes {
            let (a, b) = (find(&mut parent, first), find(&mut parent, n));
            if a != b {
                parent.insert(a, b);
            }
        }
    }
    let used: std::collections::BTreeSet<u32> = s.model.elements().values().flat_map(|e| e.nodes.iter().copied()).collect();
    let roots: std::collections::BTreeSet<u32> = used.iter().map(|&n| find(&mut parent, n)).collect();
    out["pieces"] = json!(roots.len());
    let mut covered = std::collections::BTreeSet::new();
    for sec in s.model.sections().values() {
        if let Ok(r) = s.model.resolve_set(&sec.set) {
            covered.extend(r.elements.iter().copied());
        }
    }
    out["elements_without_section"] = json!(s.model.elements().keys().filter(|l| !covered.contains(l)).count());
    if let Ok(c) = s.execute("model.check", &json!({})) {
        out["check"] = json!(
            c["diagnostics"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|d| d["message"].as_str().unwrap_or("").chars().take(200).collect::<String>())
                .collect::<Vec<_>>()
        );
    }
    out
}
#[test]
#[ignore = "fork-only shell census"]
fn shell_census() {
    let only = std::env::var("FC_SHELL").unwrap_or_default();
    for (name, kind, _, _) in parts() {
        if !only.is_empty() && only != name {
            continue;
        }
        let Some((_d, mut s, size)) = open_part(name) else {
            println!("SHELL {}", json!({"part": name, "error": "could not build or open"}));
            continue;
        };
        let t = std::time::Instant::now();
        let mut r = shell_route(&mut s, size);
        r["part"] = json!(name);
        r["kind"] = json!(kind);
        r["seconds"] = json!((t.elapsed().as_secs_f64() * 10.0).round() / 10.0);
        println!("SHELL {r}");
    }
}
