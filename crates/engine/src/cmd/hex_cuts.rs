//! Cut-plane study (fork only, round 30): the six census parts whose holes or branches run in a
//! second direction, cut by planes a user would pick (datum offset planes and `geometry.partition`,
//! which never change the part's shape), then meshed by Partitioned Mesh with every cell in hex.
//! Per cut set: all hex or not, elements, worst scaled Jacobian, mesh volume against the part's,
//! and how the cells meet (merged nodes or ties). `FC_CUTS` = a part name, or empty for all.

use serde_json::{Value, json};

use crate::Session;

/// The hand-picked cut sets per part: (axis 0 x / 1 y / 2 z, offset in mm).
fn cut_sets(part: &str) -> Vec<Vec<(usize, f64)>> {
    match part {
        // Legs y < 8 (hole along y) and x < 8 (hole along x), inside fillet r 4 round (12, 12).
        "l-bracket" => vec![vec![(0, 12.0), (1, 12.0)], vec![(0, 8.0), (1, 8.0)]],
        // Base y < 6 (holes along y), web 27 < x < 33 (hole along x), fillets r 3 round (24, 9), (36, 9).
        "t-bracket" => vec![vec![(0, 24.0), (0, 36.0), (1, 9.0)], vec![(0, 27.0), (0, 33.0), (1, 6.0)]],
        // Base z < 15 (bolt holes along z), block |x| < 25 (bore along y).
        "bearing-housing" => vec![vec![(2, 15.0)], vec![(2, 15.0), (0, -25.0), (0, 25.0)]],
        // Bar 120 x 20 x 12: holes along z at x = 10, 110, along y at x = 60 (r 3).
        "lever-cross-holes" => vec![vec![(0, 50.0), (0, 70.0)], vec![(0, 54.0), (0, 66.0)], vec![(0, 20.0), (0, 50.0), (0, 70.0), (0, 100.0)]],
        // Stepped shaft along z (r 10 / 15 / 10, shoulders at 40 and 80), cross hole along x at z = 60 (r 3).
        "shaft-cross-hole" => vec![vec![(2, 55.0), (2, 65.0)], vec![(2, 55.0), (2, 65.0), (1, 0.0)], vec![(2, 55.0), (2, 65.0), (1, 0.0), (0, 0.0)]],
        // Run along x (r 20, bore 16), branch along z from x = 0.
        "pipe-tee" => {
            vec![vec![(0, -20.0), (0, 20.0)], vec![(0, -20.0), (0, 20.0), (2, 20.0)], vec![(0, -20.0), (0, 20.0), (2, 20.0), (0, 0.0), (1, 0.0)]]
        }
        _ => Vec::new(),
    }
}

/// The volume a body's tessellation encloses (divergence theorem), mm³.
fn volume(shape: &fieldcraft_geometry::Shape) -> f64 {
    let Ok(m) = shape.tessellate(0.005) else { return f64::NAN };
    let at = |v: u32| m.positions.get(v as usize).copied().unwrap_or([0.0; 3]);
    m.triangles
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(at);
            (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0
        })
        .sum()
}

/// Cut the one body of `s` and mesh its cells all hex; the reply or why it failed.
pub(super) fn cut_and_mesh(s: &mut Session, cuts: &[(usize, f64)], size: f64, order: u32) -> Result<Value, String> {
    for (i, (k, off)) in cuts.iter().enumerate() {
        let name = format!("Cut{i}");
        let plane = ["yz", "zx", "xy"][*k];
        s.execute("geometry.datum", &json!({"name": name, "by": {"type": "offset", "plane": plane, "offset": off}})).map_err(|e| e.to_string())?;
        s.execute("geometry.partition", &json!({"name": format!("P{i}"), "datum": name})).map_err(|e| format!("cut {i}: {e}"))?;
    }
    s.execute("mesh.cells", &json!({"default": "hex", "size": size, "order": order})).map_err(|e| e.to_string())
}

/// A session with the census part `name` opened from STEP (as a client's file arrives).
pub(super) fn open_part(name: &str) -> Option<(crate::tests::TempDir, Session, f64)> {
    let (_, _, script, size) = super::hex_census::parts().into_iter().find(|p| p.0 == name)?;
    let (_d, mut native) = super::datum::tests::scripted(Value::Array(script));
    let dir = crate::tests::TempDir::new();
    let path = dir.path().join("part.step");
    native.execute("geometry.export.step", &json!({"path": path.to_str().unwrap_or_default()})).ok()?;
    let mut s = Session::default();
    s.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).ok()?;
    s.execute("geometry.open", &json!({"path": path.to_str().unwrap_or_default()})).ok()?;
    Some((dir, s, size))
}

#[test]
#[ignore = "fork-only cut-plane study"]
fn hex_cuts() {
    let only = std::env::var("FC_CUTS").unwrap_or_default();
    for name in ["l-bracket", "t-bracket", "bearing-housing", "lever-cross-holes", "shaft-cross-hole", "pipe-tee"] {
        if !only.is_empty() && only != name {
            continue;
        }
        for cuts in cut_sets(name) {
            let Some((_dir, mut s, size)) = open_part(name) else {
                println!("CUTS {}", json!({"part": name, "error": "could not build or open"}));
                continue;
            };
            let part_volume = s.design.as_ref().map(|d| d.bodies.iter().map(|b| volume(b)).sum::<f64>()).unwrap_or(f64::NAN);
            let t = std::time::Instant::now();
            let r = cut_and_mesh(&mut s, &cuts, size, 2);
            let mut out = json!({"part": name, "cuts": cuts, "size": size, "seconds": (t.elapsed().as_secs_f64() * 10.0).round() / 10.0});
            match r {
                Err(e) => out["error"] = json!(e.chars().take(1500).collect::<String>()),
                Ok(v) => {
                    let cells = v["cells"].as_array().cloned().unwrap_or_default();
                    out["all_hex"] = json!(cells.iter().all(|c| c["kind"] == "hex20"));
                    out["cells"] = json!(cells
                        .iter()
                        .map(|c| json!({"body": c["body"], "method": c["method"], "kind": c["kind"], "elements": c["elements"], "why": c.get("why").and_then(Value::as_str).map(|w| w.chars().take(600).collect::<String>())}))
                        .collect::<Vec<_>>());
                    out["interfaces"] = json!(
                        v["interfaces"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .map(|i| json!({"joined": i.get("merged").map(|_| "merged").or(i.get("tied").map(|_| "tied")), "detail": i}))
                            .collect::<Vec<_>>()
                    );
                    out["elements"] = v["elements"].clone();
                    if let Ok(q) = s.execute("mesh.quality", &json!({})) {
                        out["sj_min"] = q["metrics"]["scaled_jacobian"]["min"].clone();
                    }
                    let mesh_volume: f64 = cells.iter().filter_map(|c| c["quality"]["volume"].as_f64()).sum();
                    out["volume_error"] = json!((mesh_volume - part_volume) / part_volume);
                    out["mesh_volume_mm3"] = json!(mesh_volume);
                    out["part_volume_mm3"] = json!(part_volume);
                }
            }
            println!("CUTS {out}");
        }
    }
}

/// Why the lever's cells are tied: the nodes each side puts on the cut x = 50.
#[test]
#[ignore = "fork-only cut-plane study"]
fn lever_cut_nodes() {
    let Some((_dir, mut s, size)) = open_part("lever-cross-holes") else { return };
    let r = cut_and_mesh(&mut s, &[(0, 50.0), (0, 70.0)], size, 1).unwrap_or_default();
    println!("{}", r["interfaces"]);
    let on: Vec<(u32, [f64; 3])> = s.model.nodes().iter().filter(|(_, n)| (n.xyz[0] - 0.05).abs() < 1e-9).map(|(l, n)| (*l, n.xyz)).collect();
    let mut coords: Vec<[i64; 2]> = on.iter().map(|(_, p)| [(p[1] * 1e7).round() as i64, (p[2] * 1e7).round() as i64]).collect();
    let labels = coords.len();
    coords.sort_unstable();
    coords.dedup();
    println!("x = 50: {labels} nodes, {} distinct places", coords.len());
    let mut ys: Vec<i64> = coords.iter().map(|c| c[0]).collect();
    ys.sort_unstable();
    ys.dedup();
    let mut zs: Vec<i64> = coords.iter().map(|c| c[1]).collect();
    zs.sort_unstable();
    zs.dedup();
    println!("y levels {:?}\nz levels {:?}", ys, zs);
}

/// The suggestion step on every census part with holes in two directions: suggest, accept,
/// mesh; per part the cuts, all hex or not, quality, joins and volume.
#[test]
#[ignore = "fork-only cut-plane study"]
fn suggested_cuts() {
    let only = std::env::var("FC_CUTS").unwrap_or_default();
    for name in ["lever-cross-holes", "bearing-housing", "l-bracket", "t-bracket", "shaft-cross-hole", "pipe-tee", "plate-hole", "clevis"] {
        if !only.is_empty() && only != name {
            continue;
        }
        let Some((_dir, mut s, size)) = open_part(name) else { continue };
        let part_volume = s.design.as_ref().map(|d| d.bodies.iter().map(|b| volume(b)).sum::<f64>()).unwrap_or(f64::NAN);
        let sug = s.execute("mesh.cuts.suggest", &json!({}));
        let mut out = json!({"part": name});
        match sug {
            Err(e) => out["suggest_error"] = json!(e.to_string()),
            Ok(v) => {
                out["suggested"] = v.clone();
                if v["cuts"].as_array().is_some_and(|c| !c.is_empty()) {
                    if let Err(e) = s.execute("mesh.cuts.accept", &json!({})) {
                        out["accept_error"] = json!(e.to_string());
                    }
                }
                match s.execute("mesh.cells", &json!({"default": "hex", "size": size, "order": 2})) {
                    Err(e) => out["mesh_error"] = json!(e.to_string().chars().take(600).collect::<String>()),
                    Ok(r) => {
                        let cells = r["cells"].as_array().cloned().unwrap_or_default();
                        out["all_hex"] = json!(cells.iter().all(|c| c["kind"] == "hex20"));
                        out["cells"] = json!(cells.len());
                        out["elements"] = r["elements"].clone();
                        out["joined"] = json!(r["interfaces"].as_array().into_iter().flatten().map(|i| i["joined"].clone()).collect::<Vec<_>>());
                        let mesh_volume: f64 = cells.iter().filter_map(|c| c["quality"]["volume"].as_f64()).sum();
                        out["volume_error"] = json!((mesh_volume - part_volume) / part_volume);
                        if let Ok(q) = s.execute("mesh.quality", &json!({})) {
                            out["sj_min"] = q["metrics"]["scaled_jacobian"]["min"].clone();
                        }
                    }
                }
            }
        }
        println!("SUGGEST {out}");
    }
}

/// Every body's planar faces on `x[axis] = at`, as set members.
fn faces_on(s: &Session, axis: usize, at: f64) -> Vec<Value> {
    let mut out = Vec::new();
    for b in s.design.as_ref().map(|d| d.bodies.as_slice()).unwrap_or(&[]) {
        for (f, surface) in b.faces().iter().zip(b.face_surfaces().unwrap_or_default()) {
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

/// The lever (120 x 20 x 12 bar) held at x = 0 and bent by 100 N along z at x = 120, meshed
/// from the suggested cuts: the bending stress on the top face at x = 35 (25 mm from the
/// holes on either side) against beam theory, σ = P (L − x) c / I, and the tip deflection
/// against tet10 at the same size and half of it.
#[test]
#[ignore = "fork-only cut-plane study"]
fn lever_bending() {
    let (p, l, b, h) = (100.0, 120.0, 20.0, 12.0);
    let i = b * h * h * h / 12.0;
    let sigma = p * (l - 35.0) * (h / 2.0) / i;
    println!("beam theory: sigma_xx at x = 35 on the top face {sigma:.4} MPa");
    let setup = |s: &mut Session| {
        let all: Vec<Value> = s.design.as_ref().map(|d| d.bodies.iter().map(|b| json!({"body": b.name})).collect()).unwrap_or_default();
        for c in [
            json!({"command": "model.set.create", "params": {"name": "all", "geometry": all}}),
            json!({"command": "model.set.create", "params": {"name": "root", "geometry": faces_on(s, 0, 0.0)}}),
            json!({"command": "model.set.create", "params": {"name": "tip", "geometry": faces_on(s, 0, l)}}),
            json!({"command": "model.material.create", "params": {"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}}}),
            json!({"command": "model.section.create", "params": {"name": "Solid", "set": "all", "material": "Steel", "kind": {"type": "solid"}}}),
            json!({"command": "model.boundary_condition.create", "params": {"name": "Fix", "type": "fixed", "target": {"set": "root"}}}),
            json!({"command": "model.load.create", "params": {"name": "P", "type": "force", "target": {"set": "tip"}, "vector": [0.0, 0.0, -p]}}),
            json!({"command": "model.step.create", "params": {"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": ["Fix"], "loads": ["P"]}}),
        ] {
            s.execute(c["command"].as_str().unwrap_or_default(), &c["params"]).unwrap();
        }
        s.execute("solve.static", &json!({})).unwrap();
        let probes = [[35.0, 5.0, h], [35.0, 10.0, h], [35.0, 15.0, h], [l, 10.0, h / 2.0]];
        let r = s.execute("solve.probe", &json!({"step": "Load", "at": probes})).unwrap();
        let nodes = r["nodes"].as_array().cloned().unwrap_or_default();
        let sx: Vec<f64> = nodes.iter().take(3).map(|n| n["stress"][0].as_f64().unwrap_or(f64::NAN)).collect();
        let tip = nodes.get(3).map(|n| n["displacement"][2].as_f64().unwrap_or(f64::NAN)).unwrap_or(f64::NAN);
        (sx, tip)
    };
    let Some((_d, mut s, size)) = open_part("lever-cross-holes") else { return };
    s.execute("mesh.cuts.suggest", &json!({})).unwrap();
    s.execute("mesh.cuts.accept", &json!({})).unwrap();
    let m = s.execute("mesh.cells", &json!({"default": "hex", "size": size, "order": 2})).unwrap();
    let joined: Vec<Value> = m["interfaces"].as_array().into_iter().flatten().map(|i| json!([i["joined"], i.get("merged")])).collect();
    let (sx, tip) = setup(&mut s);
    println!(
        "hex20 from the suggested cuts ({} elements, joins {joined:?}): sigma_xx {sx:.4?} ({:+.2?} %), tip uz {tip:.6} mm",
        m["elements"],
        sx.iter().map(|v| 100.0 * (v / sigma - 1.0)).collect::<Vec<_>>()
    );
    for t in [size, size / 2.0] {
        let Some((_d, mut s, _)) = open_part("lever-cross-holes") else { return };
        let r = s.execute("mesh.tet.generate", &json!({"size": t, "order": "quadratic"})).unwrap();
        let (sx, tip) = setup(&mut s);
        println!(
            "tet10 at {t} mm ({} elements): sigma_xx {sx:.4?} ({:+.2?} %), tip uz {tip:.6} mm",
            r["elements"],
            sx.iter().map(|v| 100.0 * (v / sigma - 1.0)).collect::<Vec<_>>()
        );
    }
}

/// Pictures of the suggestion step (FC_PICS = folder): each part with its suggested planes,
/// then its mesh from them.
#[test]
#[ignore = "fork-only cut-plane study"]
fn suggestion_pictures() {
    let Ok(dir) = std::env::var("FC_PICS") else { return };
    for name in ["lever-cross-holes", "bearing-housing"] {
        let Some((_d, mut s, size)) = open_part(name) else { continue };
        let cam = json!({"yaw": -50, "pitch": 28, "fit": true});
        s.execute("mesh.cuts.suggest", &json!({})).unwrap();
        s.execute("view.image.save", &json!({"path": format!("{dir}/{name}-suggested.png"), "size": [1600, 900], "camera": cam})).unwrap();
        s.execute("mesh.cuts.accept", &json!({})).unwrap();
        s.execute("mesh.cells", &json!({"default": "hex", "size": size, "order": 2})).unwrap();
        s.execute("view.image.save", &json!({"path": format!("{dir}/{name}-mesh.png"), "size": [1600, 900], "camera": cam})).unwrap();
    }
}
