//! Fork-only probe: which parts through STEP make SolidCraft's midsurface offset refuse
//! ("an extended offset face's trim reaches past both …", solidcraft#45007). Each part is built,
//! exported as STEP, opened again and given a midsurface, natively and through STEP. Prints one
//! `OFFSET {json}` line per part.

use serde_json::{Value, json};

use crate::Session;

fn cyl(base: [f64; 3], r: f64, h: f64, axis: &str, body: Option<&str>, op: &str) -> Value {
    let mut p = json!({"base": base, "radius": r, "height": h, "axis": axis});
    if let Some(b) = body {
        p["body_name"] = json!(b);
    }
    if !op.is_empty() {
        p["operation"] = json!(op);
        p["targets"] = json!(["Part"]);
    }
    json!({"command": "solid.cylinder", "params": p})
}

fn bx(corner: [f64; 3], size: [f64; 3], body: Option<&str>, op: &str) -> Value {
    let mut p = json!({"corner": corner, "length": size[0], "width": size[1], "height": size[2]});
    if let Some(b) = body {
        p["body_name"] = json!(b);
    }
    if !op.is_empty() {
        p["operation"] = json!(op);
        p["targets"] = json!(["Part"]);
    }
    json!({"command": "solid.box", "params": p})
}

fn midsurface(s: &mut Session) -> String {
    let body = s.design.as_ref().and_then(|d| d.bodies.first()).map(|b| b.name.clone()).unwrap_or_default();
    match s.execute("geometry.midsurface", &json!({"name": "Mid", "body": body})) {
        Ok(r) => format!("ok: {} sheets", r["sheets"].as_array().map_or(0, Vec::len)),
        Err(e) => format!("refused: {e}"),
    }
}

#[test]
#[ignore = "fork-only offset probe"]
fn offset_probe() {
    let tube =
        |r: f64, t: f64, l: f64| vec![cyl([0.0, 0.0, 0.0], r, l, "X", Some("Part"), ""), cyl([-1.0, 0.0, 0.0], r - t, l + 2.0, "X", None, "cut")];
    let mut parts: Vec<(&str, Vec<Value>)> = Vec::new();
    parts.push(("tube", tube(50.0, 4.0, 150.0)));
    let mut v = tube(50.0, 4.0, 150.0);
    v.push(cyl([75.0, 0.0, 0.0], 7.0, 60.0, "Z", None, "cut"));
    parts.push(("tube, one radial hole R7 through the top", v));
    let mut v = tube(50.0, 4.0, 150.0);
    v.push(cyl([75.0, 0.0, -60.0], 7.0, 120.0, "Z", None, "cut"));
    parts.push(("tube, radial hole R7 through both sides", v));
    let mut v = tube(50.0, 4.0, 150.0);
    v.insert(1, cyl([75.0, 0.0, 0.0], 10.0, 80.0, "Z", None, "join"));
    v.push(cyl([75.0, 0.0, 30.0], 7.0, 51.0, "Z", None, "cut"));
    parts.push(("tube with nozzle (#45007 recipe)", v));
    // Half a tube: the round wall open at its sides.
    let mut v = tube(50.0, 4.0, 150.0);
    v.push(bx([-5.0, -60.0, -60.0], [160.0, 120.0, 60.0], None, "cut"));
    parts.push(("half tube", v.clone()));
    v.push(cyl([75.0, 0.0, 0.0], 7.0, 60.0, "Z", None, "cut"));
    parts.push(("half tube, one hole R7", v));
    let mut v = vec![bx([0.0, 0.0, 0.0], [150.0, 100.0, 4.0], Some("Part"), "")];
    v.push(cyl([75.0, 50.0, -1.0], 7.0, 6.0, "Z", None, "cut"));
    parts.push(("flat plate, one hole R7", v));
    let mut v = tube(50.0, 4.0, 150.0);
    v.push(bx([70.0, -5.0, 0.0], [10.0, 10.0, 60.0], None, "cut"));
    parts.push(("tube, square radial hole", v));
    if std::env::var("FC_OFFSET_ROUND2").is_ok() {
        parts.clear();
        let nozzle = |r: f64, bore: f64, top: f64, through: bool| {
            let mut v = tube(50.0, 4.0, 150.0);
            v.insert(1, cyl([75.0, 0.0, 0.0], r, top, "Z", None, "join"));
            if bore > 0.0 {
                let from = if through { 30.0 } else { 52.0 };
                v.push(cyl([75.0, 0.0, from], bore, top + 1.0 - from, "Z", None, "cut"));
            }
            v
        };
        parts.push(("tube + solid boss R10 (no bore)", nozzle(10.0, 0.0, 80.0, true)));
        parts.push(("tube + nozzle R10, bore not into the tube", nozzle(10.0, 7.0, 80.0, false)));
        parts.push(("tube + nozzle R10 h60", nozzle(10.0, 7.0, 60.0, true)));
        parts.push(("tube + nozzle R20/17", nozzle(20.0, 17.0, 80.0, true)));
        parts.push(("tube + nozzle R10/7 (recipe)", nozzle(10.0, 7.0, 80.0, true)));
        // A straight pipe standing on a flat plate.
        let mut v = vec![bx([0.0, 0.0, 0.0], [150.0, 100.0, 4.0], Some("Part"), "")];
        v.push(cyl([75.0, 50.0, 0.0], 10.0, 60.0, "Z", None, "join"));
        v.push(cyl([75.0, 50.0, -1.0], 7.0, 62.0, "Z", None, "cut"));
        parts.push(("plate + nozzle R10/7", v));
        // A flat rib standing on the tube.
        let mut v = tube(50.0, 4.0, 150.0);
        v.insert(1, bx([50.0, -2.0, 0.0], [50.0, 4.0, 70.0], None, "join"));
        parts.push(("tube + radial flat rib 4 mm", v));
    }
    for (name, script) in parts {
        let built = std::panic::catch_unwind(|| super::datum::tests::scripted(Value::Array(script)));
        let Ok((_d, mut native)) = built else {
            println!("OFFSET {}", json!({"part": name, "built": false}));
            continue;
        };
        native.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).unwrap();
        let dir = crate::tests::TempDir::new();
        let path = dir.path().join("part.step");
        native.execute("geometry.export.step", &json!({"path": path.to_str().unwrap()})).unwrap();
        let here = midsurface(&mut native);
        let mut s = Session::default();
        s.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).unwrap();
        s.execute("geometry.open", &json!({"path": path.to_str().unwrap()})).unwrap();
        let through = midsurface(&mut s);
        println!("OFFSET {}", json!({"part": name, "native": here, "step": through}));
    }
}
