//! Clean-up census (fork only, round 38): small assemblies with the usual import problems, made
//! in SolidCraft and taken through STEP; per assembly what the checks find, how they name it, and
//! whether the mesh and the model check get through. `FC_CLEAN` = an assembly name, or empty for
//! all. Runs on develop and on the branch with our open work; commands a branch lacks are noted.

use serde_json::{Value, json};

use crate::Session;

/// A box: a new body named `body`, or an operation (`join`, `cut`) on `target`.
fn bx(corner: [f64; 3], size: [f64; 3], body: &str, op: Option<&str>) -> Value {
    let mut p = json!({"corner": corner, "length": size[0], "width": size[1], "height": size[2]});
    match op {
        None => p["body_name"] = json!(body),
        Some(op) => {
            p["operation"] = json!(op);
            p["targets"] = json!([body]);
        }
    }
    json!({"command": "solid.box", "params": p})
}

/// A cylinder along `axis` from `base`.
fn cyl(base: [f64; 3], r: f64, h: f64, axis: &str, body: &str, op: Option<&str>) -> Value {
    let mut p = json!({"base": base, "radius": r, "height": h, "axis": axis});
    match op {
        None => p["body_name"] = json!(body),
        Some(op) => {
            p["operation"] = json!(op);
            p["targets"] = json!([body]);
        }
    }
    json!({"command": "solid.cylinder", "params": p})
}

/// The assemblies: (name, the problem it has, script, what a user should be told).
pub(super) fn assemblies() -> Vec<(&'static str, &'static str, Vec<Value>)> {
    let base = || bx([0.0, 0.0, 0.0], [100.0, 60.0, 10.0], "Base", None);
    vec![
        (
            "touching",
            "control: a block standing on a plate, faces exactly together",
            vec![base(), bx([40.0, 0.0, 10.0], [20.0, 60.0, 40.0], "Block", None)],
        ),
        ("overlap-0.2", "the block sinks 0.2 mm into the plate", vec![base(), bx([40.0, 0.0, 9.8], [20.0, 60.0, 40.0], "Block", None)]),
        ("gap-0.1", "the block floats 0.1 mm above the plate", vec![base(), bx([40.0, 0.0, 10.1], [20.0, 60.0, 40.0], "Block", None)]),
        (
            "duplicate",
            "the plate is in the file twice",
            vec![base(), bx([0.0, 0.0, 0.0], [100.0, 60.0, 10.0], "Base copy", None), bx([40.0, 0.0, 10.0], [20.0, 60.0, 40.0], "Block", None)],
        ),
        (
            "loose-bolt",
            "a bolt with radial clearance in its hole and a washer 0.05 mm off the plate: nothing holds them",
            vec![
                base(),
                cyl([50.0, 30.0, -1.0], 5.5, 12.0, "Z", "Base", Some("cut")),
                cyl([50.0, 30.0, 10.05], 9.0, 2.0, "Z", "Washer", None),
                cyl([50.0, 30.0, 9.0], 5.5, 5.0, "Z", "Washer", Some("cut")),
                cyl([50.0, 30.0, -8.0], 5.0, 20.05, "Z", "Bolt", None),
                cyl([50.0, 30.0, 12.05], 8.0, 5.0, "Z", "Bolt", Some("join")),
            ],
        ),
        (
            "tiny-fillets",
            "the block's edges rounded at 0.5 mm",
            vec![
                base(),
                bx([40.0, 0.0, 10.0], [20.0, 60.0, 40.0], "Block", None),
                json!({"command": "solid.fillet", "params": {"edges": [[40, 30, 50], [60, 30, 50]], "radius": 0.5}}),
            ],
        ),
        (
            "engraved",
            "three letters 0.3 mm deep engraved in the plate's top",
            vec![
                base(),
                bx([10.0, 10.0, 9.7], [1.0, 8.0, 1.0], "Base", Some("cut")),
                bx([13.0, 10.0, 9.7], [1.0, 8.0, 1.0], "Base", Some("cut")),
                bx([13.0, 10.0, 9.7], [4.0, 1.0, 1.0], "Base", Some("cut")),
                bx([19.0, 10.0, 9.7], [4.0, 1.0, 1.0], "Base", Some("cut")),
                bx([19.0, 17.0, 9.7], [4.0, 1.0, 1.0], "Base", Some("cut")),
                bx([19.0, 10.0, 9.7], [1.0, 8.0, 1.0], "Base", Some("cut")),
                bx([40.0, 0.0, 10.0], [20.0, 60.0, 40.0], "Block", None),
            ],
        ),
        (
            "sliver-step",
            "the block is two boxes 0.05 mm apart in width: a sliver step along its side",
            vec![base(), bx([40.0, 0.0, 10.0], [20.0, 60.0, 20.0], "Block", None), bx([40.0, 0.0, 30.0], [20.0, 60.05, 20.0], "Block", Some("join"))],
        ),
        (
            "embedded-pin",
            "a dowel pin modelled wholly inside the block (a hole that was never cut)",
            vec![base(), bx([40.0, 0.0, 10.0], [20.0, 60.0, 40.0], "Block", None), cyl([50.0, 30.0, 15.0], 3.0, 20.0, "Z", "Pin", None)],
        ),
        (
            "stray-speck",
            "a 0.5 mm cube left floating beside the parts",
            vec![base(), bx([40.0, 0.0, 10.0], [20.0, 60.0, 40.0], "Block", None), bx([120.0, 30.0, 5.0], [0.5, 0.5, 0.5], "Speck", None)],
        ),
        (
            "press-fit",
            "a shaft 0.02 mm larger than its bore (a press fit, or a modelling slip)",
            vec![base(), cyl([50.0, 30.0, -1.0], 10.0, 12.0, "Z", "Base", Some("cut")), cyl([50.0, 30.0, -10.0], 10.02, 40.0, "Z", "Shaft", None)],
        ),
        (
            "mixed",
            "one block 0.2 mm into the plate, another 0.1 mm above it",
            vec![base(), bx([10.0, 0.0, 9.8], [20.0, 60.0, 30.0], "Left", None), bx([70.0, 0.0, 10.1], [20.0, 60.0, 30.0], "Right", None)],
        ),
    ]
}

/// A session with the assembly opened from STEP (mm display).
pub(super) fn open(name: &str) -> Option<(crate::tests::TempDir, Session)> {
    let (_, _, script) = assemblies().into_iter().find(|a| a.0 == name)?;
    let built = std::panic::catch_unwind(|| super::datum::tests::scripted(Value::Array(script)));
    let Ok((_d, mut native)) = built else { return None };
    let dir = crate::tests::TempDir::new();
    let path = dir.path().join("assembly.step");
    native.execute("geometry.export.step", &json!({"path": path.to_str().unwrap_or_default()})).ok()?;
    let mut s = Session::default();
    s.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).ok()?;
    s.execute("geometry.open", &json!({"path": path.to_str().unwrap_or_default()})).ok()?;
    Some((dir, s))
}

fn short(v: &Value, n: usize) -> String {
    v.to_string().chars().take(n).collect()
}

/// What the checks say about the open assembly, and whether it meshes and checks.
pub(super) fn survey(s: &mut Session) -> Value {
    let mut out = json!({});
    let bodies: Vec<String> = s.design.as_ref().map(|d| d.bodies.iter().map(|b| b.name.clone()).collect()).unwrap_or_default();
    out["bodies"] = json!(bodies);
    match s.execute("geometry.check", &json!({})) {
        Ok(c) => {
            out["check_counts"] = c["counts"].clone();
            out["check_summary"] = c["summary"].clone();
            out["check_first"] = json!(
                c["findings"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .take(4)
                    .map(|f| format!(
                        "{} {} {} {}",
                        f["kind"].as_str().unwrap_or(""),
                        f["body"].as_str().unwrap_or(""),
                        f["other_body"].as_str().unwrap_or(""),
                        short(&f["value"], 30)
                    ))
                    .collect::<Vec<_>>()
            );
            out["unchecked"] = c["unchecked"].clone();
        }
        Err(e) => out["check"] = json!(format!("error: {e}")),
    }
    // Small details per body, where the branch has the command.
    let mut details = Vec::new();
    for b in &bodies {
        match s.execute("geometry.defeature.details", &json!({"body": b, "size": 4})) {
            Ok(d) => {
                if let Some(list) = d["details"].as_array().filter(|l| !l.is_empty()) {
                    details.push(format!(
                        "{b}: {}",
                        list.iter().map(|x| x["category"].as_str().unwrap_or("?").to_string()).collect::<Vec<_>>().join(", ")
                    ));
                }
            }
            Err(e) if e.to_string().contains("unknown command") => {
                details.push("no command".into());
                break;
            }
            Err(e) => details.push(format!("{b}: error {}", short(&json!(e.to_string()), 120))),
        }
    }
    out["details"] = json!(details);
    match s.execute("mesh.tet.generate", &json!({"size": 4})) {
        Ok(m) => {
            out["mesh"] = json!(format!("{} elements", m["elements"]));
            out["mesh_warnings"] = m["warnings"].clone();
        }
        Err(e) => {
            out["mesh"] = json!(format!("refused: {}", short(&json!(e.to_string()), 240)));
            return out;
        }
    }
    let _ = s.execute("model.material.create", &json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}}));
    let geometry: Vec<Value> = bodies.iter().map(|b| json!({"body": b})).collect();
    let _ = s.execute("model.set.create", &json!({"name": "all", "geometry": geometry}));
    let _ = s.execute("model.section.create", &json!({"name": "Solid", "set": "all", "material": "Steel", "kind": {"type": "solid"}}));
    // Held under the plate, pushed down on everything above z = 10.
    let k = crate::units::geometry().to_si(fieldcraft_model::units::Quantity::Length, 1.0).unwrap_or(f64::NAN);
    let under: Vec<u32> = s.model.nodes().iter().filter(|(_, n)| n.xyz[2].abs() < 1e-9).map(|(l, _)| *l).collect();
    let top = s.model.nodes().values().map(|n| n.xyz[2]).fold(f64::MIN, f64::max);
    let up: Vec<u32> = s.model.nodes().iter().filter(|(_, n)| (n.xyz[2] - top).abs() < 1e-3 * k).map(|(l, _)| *l).collect();
    let _ = s.execute("model.set.create", &json!({"name": "under", "nodes": under}));
    let _ = s.execute("model.set.create", &json!({"name": "top", "nodes": up}));
    let _ = s.execute("model.boundary_condition.create", &json!({"name": "Held", "type": "fixed", "target": {"set": "under"}}));
    let _ = s.execute("model.load.create", &json!({"name": "Push", "type": "force", "target": {"set": "top"}, "vector": [0, 0, -1000]}));
    let _ =
        s.execute("model.step.create", &json!({"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": ["Held"], "loads": ["Push"]}));
    if let Ok(c) = s.execute("model.check", &json!({})) {
        out["model_check"] = json!(
            c["diagnostics"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|d| d["message"].as_str().unwrap_or("").chars().take(220).collect::<String>())
                .collect::<Vec<_>>()
        );
    }
    out["solve"] = match s.execute("solve.static", &json!({})) {
        Ok(r) => json!(format!("max |U| {}", short(&r["max_displacement"]["value"], 12))),
        Err(e) => json!(format!("refused: {}", short(&json!(e.to_string()), 240))),
    };
    out
}

#[test]
#[ignore = "fork-only clean-up census"]
fn cleanup_census() {
    let only = std::env::var("FC_CLEAN").unwrap_or_default();
    for (name, problem, _) in assemblies() {
        if !only.is_empty() && only != name {
            continue;
        }
        let Some((_d, mut s)) = open(name) else {
            println!("CLEAN {}", json!({"assembly": name, "error": "could not build or open"}));
            continue;
        };
        let mut r = survey(&mut s);
        r["assembly"] = json!(name);
        r["problem"] = json!(problem);
        println!("CLEAN {r}");
    }
}

/// How the tet mesh joins the bodies: nodes shared between them, and where.
#[test]
#[ignore = "fork-only clean-up census"]
fn cleanup_probe() {
    let name = std::env::var("FC_CLEAN").unwrap_or_default();
    let Some((_d, mut s)) = open(&name) else { return };
    let r = s.execute("mesh.tet.generate", &json!({"size": 4})).unwrap();
    println!("PROBE mesh interfaces {} shared {} warnings {}", short(&r["interfaces"], 900), short(&r["shared"], 400), r["warnings"]);
    let bodies: Vec<String> = s.design.as_ref().map(|d| d.bodies.iter().map(|b| b.name.clone()).collect()).unwrap_or_default();
    let mut nodes_of = Vec::new();
    for b in &bodies {
        let _ = s.execute("model.set.create", &json!({"name": format!("b_{}", b.replace(' ', "_")), "geometry": [{"body": b}]}));
        let set = s
            .model
            .resolve_set(&format!("b_{}", b.replace(' ', "_")))
            .map(|r| r.nodes.into_iter().collect::<std::collections::BTreeSet<u32>>())
            .unwrap_or_default();
        let zs: Vec<f64> = set.iter().filter_map(|n| s.model.node(*n)).map(|n| n.xyz[2] * 1000.0).collect();
        let (lo, hi) = (zs.iter().copied().fold(f64::MAX, f64::min), zs.iter().copied().fold(f64::MIN, f64::max));
        println!("PROBE body {b}: {} nodes, z {lo:.3} .. {hi:.3} mm", set.len());
        nodes_of.push(set);
    }
    for i in 0..nodes_of.len() {
        for j in i + 1..nodes_of.len() {
            let shared: Vec<u32> = nodes_of[i].intersection(&nodes_of[j]).copied().collect();
            let zs: Vec<f64> = shared.iter().filter_map(|n| s.model.node(*n)).map(|n| n.xyz[2] * 1000.0).collect();
            let (lo, hi) = (zs.iter().copied().fold(f64::MAX, f64::min), zs.iter().copied().fold(f64::MIN, f64::max));
            println!("PROBE shared {} & {}: {} nodes, z {lo:.3} .. {hi:.3}", bodies[i], bodies[j], shared.len());
        }
    }
    let v: f64 = s.execute("model.info", &json!({})).map(|i| i["volume"].as_f64().unwrap_or(f64::NAN)).unwrap_or(f64::NAN);
    println!("PROBE model volume {v}");
}

/// Round 38 check: the plate held at its two ends, the block pushed down; the block's top
/// (mean vertical displacement), von Mises in the block's middle and under the plate between
/// the block and an end, for the touching control, and the gap and the overlap as meshed today
/// and after Fit Bodies.
#[test]
#[ignore = "fork-only clean-up census"]
fn fit_check() {
    let k = crate::units::geometry().to_si(fieldcraft_model::units::Quantity::Length, 1.0).unwrap_or(f64::NAN);
    let size: f64 = std::env::var("FC_SIZE").ok().and_then(|v| v.parse().ok()).unwrap_or(3.0);
    for (name, fit) in [("touching", false), ("gap-0.1", false), ("gap-0.1", true), ("overlap-0.2", false), ("overlap-0.2", true)] {
        let Some((_d, mut s)) = open(name) else { continue };
        let mut note = String::new();
        if fit {
            match s.execute("geometry.bodies.fit", &json!({"body": "Block", "to": "Base"})) {
                Ok(r) => note = format!("fitted: change {:.1} mm³", r["volume"]["change"].as_f64().unwrap_or(f64::NAN)),
                Err(e) => note = format!("fit refused: {e}"),
            }
        }
        let m = match s.execute("mesh.tet.generate", &json!({"size": size, "order": "quadratic"})) {
            Ok(m) => m,
            Err(e) => {
                println!("FIT {name} {note}: mesh refused {e}");
                continue;
            }
        };
        let _ = s.execute("model.material.create", &json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}}));
        let _ = s.execute("model.set.create", &json!({"name": "all", "geometry": [{"body": "Base"}, {"body": "Block"}]}));
        let _ = s.execute("model.section.create", &json!({"name": "Solid", "set": "all", "material": "Steel", "kind": {"type": "solid"}}));
        let nodes = |s: &Session, f: &dyn Fn([f64; 3]) -> bool| -> Vec<u32> {
            s.model.nodes().iter().filter(|(_, n)| f(n.xyz.map(|v| v / k))).map(|(l, _)| *l).collect()
        };
        let top_z = s.model.nodes().values().map(|n| n.xyz[2] / k).fold(f64::MIN, f64::max);
        let ends = nodes(&s, &|p| p[0].abs() < 1e-6 || (p[0] - 100.0).abs() < 1e-6);
        let top = nodes(&s, &|p| (p[2] - top_z).abs() < 1e-6);
        let mid = nodes(&s, &|p| (p[0] - 50.0).abs() <= 6.0 && (p[1] - 30.0).abs() <= 6.0 && (p[2] - 30.0).abs() <= 3.0);
        let under = nodes(&s, &|p| (p[0] - 20.0).abs() <= 3.0 && (p[1] - 30.0).abs() <= 6.0 && p[2].abs() < 1e-6);
        for (n, set) in [("ends", &ends), ("top", &top), ("mid", &mid), ("under", &under)] {
            let _ = s.execute("model.set.create", &json!({"name": n, "nodes": set}));
        }
        let _ = s.execute("model.boundary_condition.create", &json!({"name": "Held", "type": "fixed", "target": {"set": "ends"}}));
        let each = -12000.0 / top.len().max(1) as f64;
        let _ = s.execute(
            "model.load.create",
            &json!({"name": "Push", "type": "force", "target": {"set": "top"}, "vector": [0, 0, each * top.len() as f64]}),
        );
        let _ = s.execute(
            "model.step.create",
            &json!({"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": ["Held"], "loads": ["Push"]}),
        );
        if let Err(e) = s.execute("solve.static", &json!({})) {
            println!("FIT {name} {note}: solve refused {e}");
            continue;
        }
        let mut mean = |set: &str, f: &dyn Fn(&Value) -> Option<f64>| -> f64 {
            let r = s.execute("solve.probe", &json!({"step": "Load", "set": set})).unwrap_or_default();
            let v: Vec<f64> = r["nodes"].as_array().into_iter().flatten().filter_map(f).collect();
            v.iter().sum::<f64>() / v.len().max(1) as f64
        };
        let uz = mean("top", &|n| n["displacement"][2].as_f64());
        let vm_mid = mean("mid", &|n| n["von_mises"].as_f64());
        let vm_under = mean("under", &|n| n["von_mises"].as_f64());
        println!(
            "FIT {name} {note}: elements {} | top uz {uz:.6} mm | von Mises block middle {vm_mid:.4} MPa | under the plate {vm_under:.4} MPa | worst SJ {}",
            m["elements"],
            short(&m["bodies"][0]["quality"]["min_scaled_jacobian"], 8)
        );
    }
}

/// Fit Bodies on each census assembly where two parts should touch.
#[test]
#[ignore = "fork-only clean-up census"]
fn fit_census() {
    let cases = [
        ("mixed", "Left", "Base"),
        ("mixed", "Right", "Base"),
        ("press-fit", "Base", "Shaft"),
        ("embedded-pin", "Block", "Pin"),
        ("duplicate", "Base copy", "Base"),
        ("loose-bolt", "Washer", "Base"),
        ("touching", "Block", "Base"),
    ];
    let mut opened: Option<(String, crate::tests::TempDir, Session)> = None;
    for (name, body, to) in cases {
        if opened.as_ref().is_none_or(|(n, ..)| n != name) {
            opened = open(name).map(|(d, s)| (name.to_string(), d, s));
        }
        let Some((_, _, s)) = opened.as_mut() else { continue };
        let r = s.execute("geometry.bodies.fit", &json!({"body": body, "to": to}));
        println!(
            "FITC {name} {body} to {to}: {}",
            match r {
                Ok(r) => format!(
                    "gaps {} overlap {} change {:.2} mm³ ({:.3} %) moved {:.3} warnings {}",
                    r["gaps"].as_array().map_or(0, Vec::len),
                    short(&r["overlap"]["volume"], 10),
                    r["volume"]["change"].as_f64().unwrap_or(f64::NAN),
                    r["volume"]["change_percent"].as_f64().unwrap_or(f64::NAN),
                    r["moved"].as_f64().unwrap_or(0.0),
                    r["warnings"]
                ),
                Err(e) => format!("refused: {e}"),
            }
        );
    }
    // The mixed assembly after both: checked and meshed.
    if let Some((_, _, s)) = opened.as_mut().filter(|(n, ..)| n == "mixed") {
        let c = s.execute("geometry.check", &json!({})).unwrap_or_default();
        println!("FITC mixed after: check {}", c["counts"]);
    }
}
