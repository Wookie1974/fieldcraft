//! Hex census (fork only, 30 Dec): twenty common machine parts, each made in SolidCraft, taken
//! through STEP as a client's file arrives, and meshed by the automatic route (Partitioned Mesh,
//! Auto, quadratic). Per part: all hex, mostly hex or tetrahedra, the quality, and what stopped
//! the bricks. `FC_CENSUS` = a part name, or empty for all.

use serde_json::{Value, json};

use crate::Session;

fn cyl(base: [f64; 3], r: f64, h: f64, axis: &str, op: &str, name: Option<&str>) -> Value {
    let mut p = json!({"base": base, "radius": r, "height": h, "axis": axis});
    match name {
        Some(n) => p["body_name"] = json!(n),
        None => {
            p["operation"] = json!(op);
            p["targets"] = json!(["Part"]);
        }
    }
    json!({"command": "solid.cylinder", "params": p})
}

fn bx(corner: [f64; 3], l: f64, w: f64, h: f64, op: Option<&str>) -> Value {
    let mut p = json!({"corner": corner, "length": l, "width": w, "height": h});
    match op {
        Some(op) => {
            p["operation"] = json!(op);
            p["targets"] = json!(["Part"]);
        }
        None => p["body_name"] = json!("Part"),
    }
    json!({"command": "solid.box", "params": p})
}

fn profile(points: &[[f64; 2]], depth: f64) -> Vec<Value> {
    vec![
        json!({"command": "sketch.create", "params": {"plane": "XY", "name": "Profile"}}),
        json!({"command": "sketch.line", "params": {"points": points, "closed": true}}),
        json!({"command": "sketch.finish", "params": {}}),
        json!({"command": "solid.extrude", "params": {"distance": depth, "body_name": "Part"}}),
    ]
}

/// The parts: (name, what it stands for, SolidCraft script, element size in mm).
pub(super) fn parts() -> Vec<(&'static str, &'static str, Vec<Value>, f64)> {
    let mut out = Vec::new();
    // 1 L bracket, a fillet in the inside corner, a hole in each leg.
    let mut v = profile(&[[0.0, 0.0], [60.0, 0.0], [60.0, 8.0], [8.0, 8.0], [8.0, 50.0], [0.0, 50.0]], 40.0);
    v.push(json!({"command": "solid.fillet", "params": {"edges": [[8, 8, 20]], "radius": 4}}));
    v.push(cyl([40.0, -1.0, 20.0], 4.0, 10.0, "Y", "cut", None));
    v.push(cyl([-1.0, 32.0, 20.0], 4.0, 10.0, "X", "cut", None));
    out.push(("l-bracket", "bracket", v, 3.0));
    // 2 L bracket with both corners rounded, no holes.
    let mut v = profile(&[[0.0, 0.0], [60.0, 0.0], [60.0, 8.0], [8.0, 8.0], [8.0, 50.0], [0.0, 50.0]], 40.0);
    v.push(json!({"command": "solid.fillet", "params": {"edges": [[8, 8, 20]], "radius": 6}}));
    v.push(json!({"command": "solid.fillet", "params": {"edges": [[0, 0, 20]], "radius": 10}}));
    out.push(("bracket-filleted", "bracket with fillets", v, 3.0));
    // 3 Flange with hub and six bolt holes.
    let mut v = vec![
        cyl([0.0, 0.0, 0.0], 50.0, 12.0, "Z", "", Some("Part")),
        cyl([0.0, 0.0, 12.0], 25.0, 25.0, "Z", "join", None),
        cyl([0.0, 0.0, -1.0], 15.0, 40.0, "Z", "cut", None),
    ];
    for k in 0..6 {
        let a = std::f64::consts::PI / 3.0 * f64::from(k);
        v.push(cyl([38.0 * a.cos(), 38.0 * a.sin(), -1.0], 5.0, 14.0, "Z", "cut", None));
    }
    out.push(("flange-hub", "flange", v, 3.0));
    // 4 Flanged pipe end.
    let mut v = vec![
        cyl([0.0, 0.0, 0.0], 40.0, 8.0, "Z", "", Some("Part")),
        cyl([0.0, 0.0, 8.0], 20.0, 92.0, "Z", "join", None),
        cyl([0.0, 0.0, -1.0], 16.0, 102.0, "Z", "cut", None),
    ];
    for k in 0..4 {
        let a = std::f64::consts::FRAC_PI_2 * f64::from(k) + std::f64::consts::FRAC_PI_4;
        v.push(cyl([30.0 * a.cos(), 30.0 * a.sin(), -1.0], 3.5, 10.0, "Z", "cut", None));
    }
    out.push(("flanged-pipe", "flange", v, 4.0));
    // 5 Stepped shaft.
    let shaft = || {
        vec![
            cyl([0.0, 0.0, 0.0], 10.0, 40.0, "Z", "", Some("Part")),
            cyl([0.0, 0.0, 40.0], 15.0, 40.0, "Z", "join", None),
            cyl([0.0, 0.0, 80.0], 10.0, 30.0, "Z", "join", None),
        ]
    };
    out.push(("shaft-stepped", "stepped shaft", shaft(), 3.0));
    // 6 Stepped shaft with a keyway.
    let mut v = shaft();
    v.push(bx([-2.5, 12.0, 50.0], 5.0, 4.0, 20.0, Some("cut")));
    out.push(("shaft-keyed", "keyed shaft", v, 3.0));
    // 7 Stepped shaft with shoulder fillets.
    let mut v = shaft();
    v.push(json!({"command": "solid.fillet", "params": {"edges": [[10, 0, 40], [10, 0, 80]], "radius": 2}}));
    out.push(("shaft-filleted", "stepped shaft with fillets", v, 3.0));
    // 8 Stepped shaft with a cross hole.
    let mut v = shaft();
    v.push(cyl([-20.0, 0.0, 60.0], 3.0, 40.0, "X", "cut", None));
    out.push(("shaft-cross-hole", "shaft with a cross hole", v, 3.0));
    // 9 Bearing housing (pillow block): base with two bolt holes, a block with a bore across.
    let v = vec![
        bx([-60.0, -20.0, 0.0], 120.0, 40.0, 15.0, None),
        bx([-25.0, -20.0, 15.0], 50.0, 40.0, 45.0, Some("join")),
        cyl([0.0, -21.0, 40.0], 15.0, 42.0, "Y", "cut", None),
        cyl([-45.0, 0.0, -1.0], 6.0, 17.0, "Z", "cut", None),
        cyl([45.0, 0.0, -1.0], 6.0, 17.0, "Z", "cut", None),
    ];
    out.push(("bearing-housing", "bearing housing", v, 3.0));
    // 10 Housing with two ribs (shelled box).
    let v = vec![
        bx([0.0, 0.0, 0.0], 100.0, 60.0, 40.0, None),
        json!({"command": "solid.shell", "params": {"faces": [[50, 30, 40]], "thickness": 4, "body": "Part"}}),
        bx([30.0, 4.0, 4.0], 3.0, 52.0, 25.0, Some("join")),
        bx([67.0, 4.0, 4.0], 3.0, 52.0, 25.0, Some("join")),
    ];
    out.push(("housing-ribs", "housing", v, 3.0));
    // 11 Ribbed base plate with a boss.
    let v = vec![
        bx([0.0, 0.0, 0.0], 80.0, 60.0, 5.0, None),
        bx([10.0, 0.0, 5.0], 2.0, 60.0, 20.0, Some("join")),
        bx([39.0, 0.0, 5.0], 2.0, 60.0, 20.0, Some("join")),
        bx([68.0, 0.0, 5.0], 2.0, 60.0, 20.0, Some("join")),
        cyl([25.0, 30.0, 5.0], 6.0, 15.0, "Z", "join", None),
    ];
    out.push(("ribbed-plate", "ribbed plate", v, 2.0));
    // 12 Pipe tee.
    let v = vec![
        cyl([-60.0, 0.0, 0.0], 20.0, 120.0, "X", "", Some("Part")),
        cyl([0.0, 0.0, 0.0], 20.0, 60.0, "Z", "join", None),
        cyl([-61.0, 0.0, 0.0], 16.0, 122.0, "X", "cut", None),
        cyl([0.0, 0.0, 0.0], 16.0, 61.0, "Z", "cut", None),
    ];
    out.push(("pipe-tee", "pipe tee", v, 4.0));
    // 13 Clevis: a fork with a pin hole across the slot.
    let v = vec![
        bx([0.0, 0.0, 0.0], 50.0, 30.0, 30.0, None),
        bx([20.0, -1.0, 10.0], 31.0, 32.0, 10.0, Some("cut")),
        cyl([38.0, 15.0, -1.0], 5.0, 32.0, "Z", "cut", None),
    ];
    out.push(("clevis", "clevis", v, 2.5));
    // 14 Plate with two countersunk holes (a chamfered rim) and two blind holes.
    let mut v = vec![bx([0.0, 0.0, 0.0], 100.0, 60.0, 10.0, None)];
    for x in [20.0, 80.0] {
        v.push(cyl([x, 15.0, -1.0], 3.5, 12.0, "Z", "cut", None));
    }
    v.push(json!({"command": "solid.chamfer", "params": {"edges": [[23.5, 15, 10], [83.5, 15, 10]], "distance": 2}}));
    for x in [20.0, 80.0] {
        v.push(cyl([x, 45.0, 4.0], 3.0, 7.0, "Z", "cut", None));
    }
    out.push(("plate-countersunk-blind", "plate with countersunk and blind holes", v, 2.0));
    // 15 Block with a filleted blind pocket.
    let v = vec![
        bx([0.0, 0.0, 0.0], 60.0, 40.0, 20.0, None),
        bx([10.0, 10.0, 10.0], 40.0, 20.0, 11.0, Some("cut")),
        json!({"command": "solid.fillet", "params": {"edges": [[10, 10, 15], [50, 10, 15], [10, 30, 15], [50, 30, 15]], "radius": 3}}),
    ];
    out.push(("pocket-block", "block with a filleted pocket", v, 2.0));
    // 16 Plate with one hole (thin).
    let v = vec![bx([0.0, 0.0, 0.0], 100.0, 40.0, 4.0, None), cyl([30.0, 20.0, -1.0], 5.0, 6.0, "Z", "cut", None)];
    out.push(("plate-hole", "plate with a hole", v, 2.0));
    // 17 T bracket with holes in both directions.
    let mut v = profile(&[[0.0, 0.0], [60.0, 0.0], [60.0, 6.0], [33.0, 6.0], [33.0, 50.0], [27.0, 50.0], [27.0, 6.0], [0.0, 6.0]], 40.0);
    v.push(json!({"command": "solid.fillet", "params": {"edges": [[27, 6, 20], [33, 6, 20]], "radius": 3}}));
    v.push(cyl([12.0, -1.0, 20.0], 4.0, 8.0, "Y", "cut", None));
    v.push(cyl([48.0, -1.0, 20.0], 4.0, 8.0, "Y", "cut", None));
    v.push(cyl([26.0, 35.0, 20.0], 4.0, 8.0, "X", "cut", None));
    out.push(("t-bracket", "bracket", v, 2.0));
    // 18 Lever with crossing holes.
    let v = vec![
        bx([0.0, 0.0, 0.0], 120.0, 20.0, 12.0, None),
        cyl([10.0, 10.0, -1.0], 4.0, 14.0, "Z", "cut", None),
        cyl([110.0, 10.0, -1.0], 4.0, 14.0, "Z", "cut", None),
        cyl([60.0, -1.0, 6.0], 3.0, 22.0, "Y", "cut", None),
    ];
    out.push(("lever-cross-holes", "lever", v, 3.0));
    // 19 Spoked pulley.
    let mut v = vec![
        cyl([0.0, 0.0, 0.0], 50.0, 12.0, "Z", "", Some("Part")),
        cyl([0.0, 0.0, -1.0], 44.0, 14.0, "Z", "cut", None),
        cyl([0.0, 0.0, 0.0], 12.0, 12.0, "Z", "join", None),
        cyl([0.0, 0.0, -1.0], 6.0, 14.0, "Z", "cut", None),
    ];
    for (x, y, l, w) in [(11.0, -3.0, 34.0, 6.0), (-45.0, -3.0, 34.0, 6.0), (-3.0, 11.0, 6.0, 34.0), (-3.0, -45.0, 6.0, 34.0)] {
        v.push(bx([x, y, 3.0], l, w, 6.0, Some("join")));
    }
    out.push(("spoked-pulley", "pulley", v, 3.0));
    // 20 Angle with a gusset.
    let mut v = profile(&[[0.0, 0.0], [50.0, 0.0], [50.0, 5.0], [5.0, 5.0], [5.0, 50.0], [0.0, 50.0]], 60.0);
    v.push(json!({"command": "sketch.create", "params": {"plane": "XY", "name": "Gusset"}}));
    v.push(json!({"command": "sketch.line", "params": {"points": [[5, 5], [40, 5], [5, 40]], "closed": true}}));
    v.push(json!({"command": "sketch.finish", "params": {}}));
    v.push(json!({"command": "solid.extrude", "params": {"distance": 4, "operation": "join", "targets": ["Part"]}}));
    out.push(("gusset-angle", "ribbed bracket", v, 2.0));
    out
}

#[test]
#[ignore = "fork-only hex census"]
fn hex_census() {
    let only = std::env::var("FC_CENSUS").unwrap_or_default();
    for (name, kind, script, size) in parts() {
        if !only.is_empty() && only != name {
            continue;
        }
        let built = std::panic::catch_unwind(|| crate::cmd::datum::tests::scripted(Value::Array(script.clone())));
        let Ok((_d, mut native)) = built else {
            println!("CENSUS {}", json!({"part": name, "error": "SolidCraft could not build the part"}));
            continue;
        };
        let dir = crate::tests::TempDir::new();
        let path = dir.path().join("part.step");
        if let Err(e) = native.execute("geometry.export.step", &json!({"path": path.to_str().unwrap_or_default()})) {
            println!("CENSUS {}", json!({"part": name, "error": format!("export: {e}")}));
            continue;
        }
        let mut s = Session::default();
        s.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).ok();
        if let Err(e) = s.execute("geometry.open", &json!({"path": path.to_str().unwrap_or_default()})) {
            println!("CENSUS {}", json!({"part": name, "error": format!("import: {e}")}));
            continue;
        }
        let t = std::time::Instant::now();
        let r = s.execute("mesh.cells", &json!({"default": "auto", "size": size, "order": 2}));
        let secs = t.elapsed().as_secs_f64();
        let mut out = json!({"part": name, "kind": kind, "size": size, "seconds": (secs * 10.0).round() / 10.0});
        match r {
            Err(e) => out["error"] = json!(e.to_string().chars().take(400).collect::<String>()),
            Ok(v) => {
                let cells: Vec<Value> = v["cells"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|c| json!({"method": c["method"], "kind": c["kind"], "elements": c["elements"], "why": c.get("why").and_then(Value::as_str).map(|w| w.chars().take(4000).collect::<String>())}))
                    .collect();
                out["cells"] = json!(cells);
                let info = s.execute("model.info", &json!({})).unwrap_or_default();
                out["elements"] = info["elements"].clone();
                if let Ok(q) = s.execute("mesh.quality", &json!({})) {
                    let sj = &q["metrics"]["scaled_jacobian"];
                    out["sj_min"] = sj["min"].clone();
                    out["sj_mean"] = sj["mean"].clone();
                    out["poor"] = q["poor"]["count"].clone();
                }
            }
        }
        println!("CENSUS {out}");
    }
}

/// The census by Auto Hex (round 32): per part the route it took and its plain sentence.
#[test]
#[ignore = "fork-only hex census"]
fn hex_auto_census() {
    let only = std::env::var("FC_CENSUS").unwrap_or_default();
    for (name, kind, script, size) in parts() {
        if !only.is_empty() && only != name {
            continue;
        }
        let Ok((_d, mut native)) = std::panic::catch_unwind(|| crate::cmd::datum::tests::scripted(Value::Array(script.clone()))) else {
            println!("AUTO {}", json!({"part": name, "error": "SolidCraft could not build the part"}));
            continue;
        };
        let dir = crate::tests::TempDir::new();
        let path = dir.path().join("part.step");
        if native.execute("geometry.export.step", &json!({"path": path.to_str().unwrap_or_default()})).is_err() {
            continue;
        }
        let mut s = Session::default();
        s.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).ok();
        if s.execute("geometry.open", &json!({"path": path.to_str().unwrap_or_default()})).is_err() {
            continue;
        }
        let t = std::time::Instant::now();
        let r = s.execute("mesh.hex.auto", &json!({"size": size, "order": 2}));
        let secs = (t.elapsed().as_secs_f64() * 10.0).round() / 10.0;
        let out = match r {
            Ok(v) => json!({"part": name, "kind": kind, "size": size, "seconds": secs, "body": v["bodies"][0]}),
            Err(e) => json!({"part": name, "kind": kind, "size": size, "seconds": secs, "error": e.to_string()}),
        };
        println!("AUTO {out}");
    }
}

/// Round 47 study: a census part (`FC_PART`, default the cross-drilled shaft) cut by hand by the
/// planes `FC_CUTS` (`[[offset, "xy" | "zx" | "yz", 0], …]`), to see which pieces mesh in bricks
/// and how they join. Both parts Auto Hex leaves in tetrahedra go all hex20 this way, but the
/// pieces that run another way (the strip along the cross hole, the countersunk slab) are meshed
/// alone and tied to the rest, right where the hole's stress rises.
#[test]
#[ignore = "fork-only study"]
fn cross_hole_by_hand() {
    let cuts: Vec<(f64, &str, f64)> =
        serde_json::from_str(&std::env::var("FC_CUTS").unwrap_or_else(|_| "[[56,\"xy\",0],[64,\"xy\",0],[-4,\"zx\",0],[4,\"zx\",0]]".into()))
            .map(|v: Vec<(f64, String, f64)>| {
                v.into_iter()
                    .map(|(o, p, _)| {
                        (
                            o,
                            if p == "xy" {
                                "xy"
                            } else if p == "zx" {
                                "zx"
                            } else {
                                "yz"
                            },
                            0.0,
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
    let part = std::env::var("FC_PART").unwrap_or_else(|_| "shaft-cross-hole".into());
    let (_, _, script, size) = parts().into_iter().find(|p| p.0 == part).unwrap();
    let (_d, mut native) = crate::cmd::datum::tests::scripted(Value::Array(script));
    let dir = crate::tests::TempDir::new();
    let path = dir.path().join("part.step");
    native.execute("geometry.export.step", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut s = Session::default();
    s.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).unwrap();
    s.execute("geometry.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    for (k, (offset, plane, _)) in cuts.iter().enumerate() {
        s.execute("geometry.datum", &json!({"name": format!("Cut-{}", k + 1), "by": {"type": "offset", "plane": plane, "offset": offset}})).unwrap();
    }
    let r = s.execute("mesh.cuts.accept", &json!({}));
    println!("ACCEPT {}", r.map(|v| v.to_string()).unwrap_or_else(|e| e.to_string()).chars().take(1500).collect::<String>());
    let r = s.execute("mesh.cells", &json!({"default": "auto", "size": size, "order": 2}));
    match r {
        Ok(v) => {
            for c in v["cells"].as_array().into_iter().flatten() {
                println!("CELL {} {} {} {} sj {}", c["body"], c["method"], c["kind"], c["elements"], c["quality"]["min_scaled_jacobian"]);
            }
            for i in v["interfaces"].as_array().into_iter().flatten() {
                println!("JOIN {} {}", i["cells"], i["joined"]);
            }
        }
        Err(e) => println!("CELLS error {e}"),
    }
}
