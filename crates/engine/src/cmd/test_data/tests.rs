use super::*;
use crate::gauge::tests::{glue, pulled};

/// Write `text` as a CSV file and import it as `Run`.
fn import_text(s: &mut Session, text: &str) -> Result<Value> {
    let dir = crate::tests::TempDir::new();
    let path = dir.path().join("run 4.csv");
    std::fs::write(&path, text).unwrap();
    s.execute("model.test_data.import", &json!({"name": "Run", "path": path.to_str().unwrap(), "replace": true}))
}

fn compared(s: &mut Session, p: Value) -> Value {
    s.execute("results.test_data", &p).unwrap()
}

fn row_of(r: &Value, value: &str) -> Value {
    r["rows"].as_array().unwrap().iter().find(|x| x["value"] == value).unwrap_or_else(|| panic!("no row {value}: {r}")).clone()
}

fn close(v: &Value, want: f64) {
    let got = v.as_f64().unwrap_or_else(|| panic!("{v} is not a number"));
    assert!((got - want).abs() <= 1e-8 * want.abs().max(1.0), "{got} vs {want}");
}

/// The bar pulled to εₓ = 5e-4, 100 MPa: its strain along, across and at 45°, the travel 5e-4 x at points
/// on and inside it and the stress, each measured a known amount off, in a spreadsheet's German notation.
#[test]
fn a_pulled_bar_beside_its_measurements() {
    let mut s = pulled("hex20", [5, 2, 1]);
    glue(
        &mut s,
        json!({"name": "SG1", "surface": "z1", "at": [50, 10, 10], "direction": [1, 0, 0], "length": 4, "width": 2, "rosette": [0, 45, 90]}),
    );
    glue(&mut s, json!({"name": "SG2", "surface": "z1", "at": [20, 10, 10], "direction": [0, 1, 0], "length": 4, "width": 2}));
    let csv = "\u{FEFF}Name;Gauge;Angle [deg];x [mm];y [mm];z [mm];Quantity;Value;Unit;Uncertainty;Note\r\n\
        SG 1 / 0°;SG1;0;;;;;490,0;µm/m;5;\"cold; morning\"\r\n\
        SG 1 / 45°;SG1;45;;;;strain;0,0176;%;0,001;\r\n\
        SG 2;SG2;;;;;;-150;um/m;;\r\n\
        LVDT 1;;;100;10;5;displacement_x;0,052;mm;0,001;\r\n\
        LVDT 2;;;40;3;4;displacement_x;18;µm;4;\r\n\
        X-ray;;;50;10;10;stress_xx;0,11;GPa;;\r\n";
    let r = import_text(&mut s, csv).unwrap();
    assert_eq!(r, json!({"name": "Run", "values": 6, "gauges": 3, "points": 3, "with_uncertainty": 4}));
    let r = compared(&mut s, json!({}));
    assert_eq!((&r["compared"], &r["not_compared"], &r["source"]), (&json!(6), &json!(0), &json!("run 4.csv")), "{r}");

    let along = row_of(&r, "SG 1 / 0°");
    assert_eq!((&along["unit"], &along["quantity"], &along["step"]), (&json!("µm/m"), &json!("strain"), &json!("Load")));
    for (key, want) in [("measured", 490.0), ("calculated", 500.0), ("difference", 10.0), ("normalised", 2.0), ("relative", 10.0 / 490.0)] {
        close(&along[key], want);
    }
    let between = row_of(&r, "SG 1 / 45°");
    close(&between["difference"], -1.0);
    close(&between["normalised"], -0.1);
    let across = row_of(&r, "SG 2");
    assert!(across["normalised"].is_null() && across["uncertainty"].is_null() && across["difference"].as_f64().unwrap().abs() < 1e-6, "{across}");
    let end = row_of(&r, "LVDT 1");
    assert_eq!(end["unit"], "mm");
    for (key, want) in [("measured", 0.052), ("calculated", 0.05), ("difference", -0.002), ("normalised", -2.0), ("distance", 0.0)] {
        close(&end[key], want);
    }
    close(&row_of(&r, "LVDT 2")["calculated"], 0.02);
    close(&row_of(&r, "X-ray")["difference"], -10.0);

    // Per quantity: the differences 10, −1 and 0 µm/m have the mean 3 and the spread √37.
    let strain = &r["summary"]["strain"];
    for (key, want) in [("mean", 3.0), ("spread", 37f64.sqrt()), ("largest", 10.0)] {
        assert!((strain[key].as_f64().unwrap() - want).abs() < 1e-5, "{key}: {strain}");
    }
    assert_eq!((&strain["compared"], &strain["with_uncertainty"], &strain["within"]), (&json!(3), &json!(2), &json!(1)));
    let travel = &r["summary"]["displacement_x"];
    close(&travel["mean"], 0.0);
    assert_eq!((&travel["within"], &travel["unit"]), (&json!(1), &json!("mm")));
    assert!(r["summary"]["stress_xx"]["spread"].is_null(), "one value has no spread: {r}");

    // The file's numbers are kept as they are whatever system is shown.
    s.execute("model.units", &json!({"system": "m-kg-s-N-Pa"})).unwrap();
    close(&row_of(&compared(&mut s, json!({"name": "Run"})), "LVDT 1")["measured"], 0.000052);
}

/// A sensor on the design's round surface is off the mesh's facets by their sagitta: read on the
/// mesh, the distance said. One farther off than the tolerance is outside the part.
#[test]
fn a_point_on_the_design_is_read_on_the_nearest_mesh() {
    let mut s = crate::results::axes::tests::tube([3, 4]);
    let rows: String = [10.0f64, 33.75, 60.0]
        .iter()
        .map(|a| {
            let (sin, cos) = a.to_radians().sin_cos();
            format!("at {a},{},{},5,displacement,0,mm\n", 40.0 * cos, 40.0 * sin)
        })
        .collect();
    import_text(&mut s, &format!("name,x [mm],y [mm],z [mm],quantity,value,unit\n{rows}off,45,0,5,displacement,0,mm\n")).unwrap();
    // Lamé, plane strain: u(b) = 2 (1 − ν²) p a² b / (E (b² − a²)).
    let want = 2.0 * 0.91 * 10.0 * 400.0 * 40.0 / (210_000.0 * 1200.0);
    let r = compared(&mut s, json!({}));
    for row in r["rows"].as_array().unwrap().iter().take(3) {
        let (u, d) = (row["calculated"].as_f64().unwrap(), row["distance"].as_f64().unwrap());
        assert!((u / want - 1.0).abs() < 2e-3 && d < 0.02, "{row}");
        assert!(row["relative"].is_null(), "nothing is relative to a measured 0: {row}");
    }
    let off = row_of(&r, "off");
    assert!(off["calculated"].is_null() && off["reason"].as_str().is_some_and(|w| w.contains("outside the part")), "{off}");
    let r = compared(&mut s, json!({"tolerance": 6}));
    let off = row_of(&r, "off");
    assert!((off["distance"].as_f64().unwrap() - 5.0).abs() < 1e-6 && off["calculated"].is_number(), "{off}");
}

/// What cannot be compared is listed with its reason and leaves the others and their summary alone.
#[test]
fn values_without_a_match_say_why() {
    let mut s = pulled("hex8", [10, 4, 2]);
    s.run_script(&json!([
        {"command": "model.material.edit", "params": {"name": "Steel", "density": 7.85e-9, "elastic": {"type": "isotropic", "young": 200000, "poisson": 0.3}}},
        {"command": "model.step.create", "params": {"name": "Modes", "procedure": {"type": "frequency", "modes": 1}, "boundary_conditions": ["bx", "by", "bz"]}},
        {"command": "model.step.create", "params": {"name": "Later", "procedure": {"type": "static"}, "boundary_conditions": ["bx", "by", "bz"], "loads": ["Pull"]}},
        {"command": "solve.static", "params": {"step": "Load"}},
        {"command": "solve.frequency", "params": {"step": "Modes"}},
    ]))
    .unwrap();
    glue(
        &mut s,
        json!({"name": "Rosette", "surface": "z1", "at": [50, 10, 10], "direction": [1, 0, 0], "length": 4, "width": 2, "rosette": [0, 45]}),
    );
    glue(&mut s, json!({"name": "Edge", "surface": "z1", "at": [100, 10, 10], "direction": [1, 0, 0], "length": 4, "width": 2}));
    let csv = "name,gauge,angle,x,y,z,quantity,value,step\n\
        good,,,50,10,5,displacement_x,0.025,\n\
        away,,,500,10,5,displacement_x,1,\n\
        warm,,,50,10,5,temperature,300,\n\
        later,,,50,10,5,displacement_x,1,Later\n\
        shape,,,50,10,5,displacement_x,1,Modes\n\
        which,Rosette,,,,,,1,\n\
        angle,Rosette,30,,,,,1,\n\
        edge,Edge,,,,,,1,\n";
    import_text(&mut s, csv).unwrap();
    let r = compared(&mut s, json!({"step": "Load"}));
    close(&row_of(&r, "good")["calculated"], 0.025);
    for (name, says) in [
        ("away", "outside the part"),
        ("warm", "has no temperature"),
        ("later", "not solved"),
        ("shape", "not values to compare"),
        ("which", "give the angle"),
        ("angle", "no grid at that angle"),
        ("edge", "hangs over the edge"),
    ] {
        let row = row_of(&r, name);
        assert!(row["calculated"].is_null() && row["difference"].is_null() && row["reason"].as_str().is_some_and(|w| w.contains(says)), "{row}");
    }
    assert_eq!((&r["compared"], &r["not_compared"], &r["summary"]["displacement_x"]["compared"]), (&json!(1), &json!(7), &json!(1)), "{r}");
    // Every row again without its step: nothing is read from a stale result.
    s.execute("model.load.edit", &json!({"name": "Pull", "type": "pressure", "set": "x1", "magnitude": -50})).unwrap();
    let r = compared(&mut s, json!({"step": "Load"}));
    assert!(r["compared"] == 0 && row_of(&r, "good")["reason"].as_str().unwrap().contains("stale"), "{r}");
}

/// A temperature's difference and uncertainty are steps, whatever the unit's zero.
#[test]
fn temperatures_differ_by_steps() {
    let input = DisplaySystem::default();
    let read = |text: &str| parse(text.as_bytes(), Separator::Auto, DecimalMark::Auto, &input);
    let v = read("name,x,y,z,quantity,value,unit,uncertainty\nT1,0,0,0,temperature,80,°C,2\n").unwrap().remove(0);
    assert!((v.value - 353.15).abs() < 1e-9 && (v.uncertainty.unwrap() - 2.0).abs() < 1e-12, "{v:?}");
    let out = row(&v, "Heat", &Ok((358.15, Some(0.0))), &input);
    assert!((out["difference"].as_f64().unwrap() - 5.0).abs() < 1e-9 && (out["normalised"].as_f64().unwrap() - 2.5).abs() < 1e-9, "{out}");
    assert!(out["relative"].is_null(), "{out}");
}

/// A bad file is refused whole, with the line, and leaves the model as it was.
#[test]
fn bad_files_are_refused_with_their_line() {
    let mut s = pulled("hex8", [4, 2, 1]);
    glue(&mut s, json!({"name": "SG1", "surface": "z1", "at": [50, 10, 10], "direction": [1, 0, 0], "length": 4, "width": 2}));
    import_text(&mut s, "name,gauge,value\nkept,SG1,1e-4\n").unwrap();
    let before = s.model.clone();
    let head = "name,gauge,x,y,z,quantity,value,unit,uncertainty,step\n";
    for (text, says) in [
        (String::new(), "line 1"),
        ("name,wert\nA,1\n".into(), "unknown column `wert`"),
        ("name,name,value\nA,B,1\n".into(), "twice"),
        ("gauge,value\nSG1,1\n".into(), "no column `name`"),
        (head.into(), "1 to"),
        (format!("{head}A,SG1,,,,,1,µm/m,,\nA,SG1,,,,,1,µm/m,,\n"), "`A` is there twice"),
        (format!("{head}A,SG1,,,,,1,MPa,,\n"), "line 2: `MPa` is not a unit of strain"),
        (format!("{head}A,SG1,1,2,3,,1,,,\n"), "line 2"),
        (format!("{head}A,SG1,,,,stress_xx,1,,,\n"), "reads strain"),
        (format!("{head}A,nope,,,,,1,,,\n"), "nope"),
        (format!("{head}A,,1,2,,displacement_x,1,mm,,\n"), "no complete position"),
        (format!("{head}A,,1,2,3,,1,mm,,\n"), "no quantity"),
        (format!("{head}A,,1,2,3,strain,1,,,\n"), "name the gauge"),
        (format!("{head}A,,1,2,3,contact_status,1,,,\n"), "not a quantity to compare"),
        (format!("{head}ok,,1,2,3,displacement_x,1,mm,,\nA,,1,2,3,displacement_x,1,MPa,,\n"), "line 3"),
        (format!("{head}A,,1,2,3,safety_factor,1,mm,,\n"), "has no unit"),
        (format!("{head}A,,1,2,3,displacement_x,x,mm,,\n"), "line 2"),
        (format!("{head}A,,1,2,3,displacement_x,NaN,mm,,\n"), "line 2"),
        (format!("{head}A,,1,2,3,displacement_x,,mm,,\n"), "no value"),
        (format!("{head}A,,1,2,3,displacement_x,1,mm,0,\n"), "uncertainty"),
        (format!("{head}A,,1,2,3,displacement_x,1,mm,-1,\n"), "uncertainty"),
        (format!("{head}A,,1,2,3,displacement_x,1,mm,,Nope\n"), "step `Nope`"),
        (format!("{head}A,,1e300,2,3,displacement_x,1,mm,,\n"), "`A`"),
        (format!("{head}A,,1,2\n"), "line 2"),
    ] {
        let e = import_text(&mut s, &text).expect_err(&text).to_string();
        assert!(e.contains(says), "{text:?}: {e}");
        assert_eq!(s.model, before, "{text:?}");
    }
    // More rows than a table holds.
    let many: String = std::iter::once("name,gauge,value\n".to_string()).chain((0..=MAX_VALUES).map(|i| format!("v{i},SG1,1\n"))).collect();
    assert!(import_text(&mut s, &many).unwrap_err().to_string().contains("more than"));
    assert!(s.execute("model.test_data.import", &json!({"name": "R", "path": "/no/such/file.csv"})).is_err());
    assert!(s.execute("model.test_data.import", &json!({"name": "R", "path": "x.csv", "separator": "|"})).is_err());
    for bad in [json!({"name": "nope"}), json!({"tolerance": -1}), json!({"step": "nope"})] {
        assert!(s.execute("results.test_data", &bad).is_err(), "{bad}");
    }
    s.execute("model.test_data.delete", &json!({"name": "Run"})).unwrap();
    assert!(s.execute("model.test_data.delete", &json!({"name": "Run"})).is_err());
}

/// Two runs of one gauge, 2 µm/m either side of the solve: calculated − measured is −2 and +2 on rows of
/// their own, and a mean of 0 does not hide the largest. The same file again, in either order, says the same.
#[test]
fn repeated_readings_keep_their_rows_and_their_signs() {
    let mut s = pulled("hex20", [5, 2, 1]);
    glue(&mut s, json!({"name": "SG3", "surface": "z1", "at": [50, 10, 10], "direction": [1, 0, 0], "length": 4, "width": 2}));
    let (a, b) = ("A,SG3,502,µm/m,Load\n", "B,SG3,498,µm/m,Load\n");
    import_text(&mut s, &format!("name,gauge,value,unit,step\n{a}{b}")).unwrap();
    let first = compared(&mut s, json!({}));
    close(&row_of(&first, "A")["difference"], -2.0);
    close(&row_of(&first, "B")["difference"], 2.0);
    let strain = &first["summary"]["strain"];
    assert!(strain["mean"].as_f64().unwrap().abs() < 1e-6 && strain["compared"] == 2, "{strain}");
    assert!((strain["largest"].as_f64().unwrap().abs() - 2.0).abs() < 1e-6, "{strain}");
    import_text(&mut s, &format!("name,gauge,value,unit,step\n{a}{b}")).unwrap();
    assert_eq!(compared(&mut s, json!({})), first);
    import_text(&mut s, &format!("name,gauge,value,unit,step\n{b}{a}")).unwrap();
    assert_eq!(compared(&mut s, json!({}))["summary"], first["summary"]);
    assert_eq!(s.model.test_data().len(), 1);
    // One label twice in one table is a mistake, not a second run.
    assert!(import_text(&mut s, &format!("name,gauge,value,unit,step\n{a}{a}")).is_err());

    // The gauge turned across the pull reads −ν ε = −150 µm/m, and the table is compared with that.
    s.execute(
        "model.strain_gauge.edit",
        &json!({"name": "SG3", "surface": "z1", "at": [50, 10, 10], "direction": [0, 1, 0], "length": 4, "width": 2}),
    )
    .unwrap();
    close(&row_of(&compared(&mut s, json!({})), "A")["calculated"], -150.0);
}

/// 1000 µm/m calculated against 990, 1010 and 970: each reading counts once, whichever part it is of.
#[test]
fn the_mean_counts_readings_whatever_their_order() {
    let units = Session::default().units().clone();
    let of = |measured: &[f64]| summary("strain", &measured.iter().map(|m| ((1000.0 - m) * 1e-6, None)).collect::<Vec<_>>(), &units);
    let s = of(&[990.0, 1010.0, 970.0]);
    close(&s["mean"], 10.0);
    close(&s["largest"], 30.0);
    assert_eq!(s["compared"], 3);
    assert_eq!(of(&[970.0, 1010.0, 990.0]), s);
    // Of two of one size, the same one either way round.
    assert_eq!(of(&[1010.0, 990.0]), of(&[990.0, 1010.0]));
}
