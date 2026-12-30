//! Fork only (round 36): Shell Sections from Midsurface and the Midsurface suggestion on the
//! shell census (14 thin parts) and the hex census (20 parts), each opened from STEP.

use serde_json::{Value, json};

use crate::Session;

/// A part's script opened from STEP, in mm.
fn opened(script: Vec<Value>) -> Option<(crate::tests::TempDir, Session)> {
    let built = std::panic::catch_unwind(|| super::datum::tests::scripted(Value::Array(script)));
    let Ok((_d, mut native)) = built else { return None };
    let dir = crate::tests::TempDir::new();
    let path = dir.path().join("part.step");
    native.execute("geometry.export.step", &json!({"path": path.to_str().unwrap_or_default()})).ok()?;
    let mut s = Session::default();
    s.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).ok()?;
    let t = std::time::Instant::now();
    s.execute("geometry.open", &json!({"path": path.to_str().unwrap_or_default()})).ok()?;
    let open = t.elapsed().as_secs_f64();
    let t = std::time::Instant::now();
    let measured: Vec<_> = s.design.as_deref().map(|d| d.bodies.iter().map(|b| b.measure().is_ok()).collect()).unwrap_or_default();
    let faces: Vec<usize> = s.design.as_deref().map(|d| d.bodies.iter().map(|b| b.faces().len()).collect()).unwrap_or_default();
    println!("TIME open {open:.2} s, measure {:.2} s ({} bodies, faces {faces:?})", t.elapsed().as_secs_f64(), measured.len());
    Some((dir, s))
}

#[test]
#[ignore = "fork-only census"]
fn sections_census() {
    let only = std::env::var("FC_SHELL").unwrap_or_default();
    for (name, _, script, size) in super::shell_census::parts() {
        if !only.is_empty() && only != name {
            continue;
        }
        let Some((_d, mut s)) = opened(script) else {
            println!("SECTIONS {}", json!({"part": name, "error": "could not build or open"}));
            continue;
        };
        let solid: f64 = s.design.as_deref().map(|d| d.bodies.iter().filter_map(|b| b.measure().ok()).map(|m| m.volume).sum()).unwrap_or(0.0);
        let thin = super::shell_sections::thin_walled(&s).map(|t| super::shell_sections::thin_reason(&s, &t));
        let body = s.design.as_ref().and_then(|d| d.bodies.first()).map(|b| b.name.clone()).unwrap_or_default();
        let mut out = json!({"part": name, "hint": thin});
        let run = |s: &mut Session, c: &str, p: Value| s.execute(c, &p).map_err(|e| format!("{c}: {e}"));
        let r = (|| -> Result<Value, String> {
            run(&mut s, "geometry.midsurface", json!({"name": "Mid", "body": body}))?;
            run(&mut s, "mesh.shell", json!({"size": size, "kind": "quad4"}))?;
            run(&mut s, "model.material.create", json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}}))?;
            run(&mut s, "model.section.midsurface", json!({}))
        })();
        match r {
            Err(e) => out["stopped"] = json!(e),
            Ok(r) => {
                let (volume, missing) = super::shell_sections::tests_support::shell_volume(&s);
                let shells = volume * 1e9;
                out["sections"] = json!(
                    r["sections"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .map(|x| format!("{} ({} faces)", x["name"].as_str().unwrap_or(""), x["faces"]))
                        .collect::<Vec<_>>()
                );
                out["unsure"] = r["unsure"].clone();
                out["warnings"] = r["warnings"].clone();
                out["elements"] = json!(s.model.elements().len());
                out["without_section"] = json!(missing);
                out["solid_mm3"] = json!(solid.round());
                out["shells_mm3"] = json!(shells.round());
                out["ratio"] = json!(((shells / solid) * 10000.0).round() / 10000.0);
            }
        }
        println!("SECTIONS {out}");
    }
}

#[test]
#[ignore = "fork-only census"]
fn hint_census() {
    let mut parts: Vec<(String, Vec<Value>)> = super::shell_census::parts().into_iter().map(|p| (format!("shell/{}", p.0), p.2)).collect();
    parts.extend(super::hex_census::parts().into_iter().map(|p| (format!("hex/{}", p.0), p.2)));
    for (name, script) in parts {
        let Some((_d, s)) = opened(script) else {
            println!("HINT {}", json!({"part": name, "error": "could not build or open"}));
            continue;
        };
        let t = std::time::Instant::now();
        let thin = super::shell_sections::thin_walled(&s);
        let secs = t.elapsed().as_secs_f64();
        println!(
            "HINT {}",
            json!({"part": name, "hint": thin.as_ref().map(|t| super::shell_sections::thin_reason(&s, t)), "share": thin.map(|t| (t.share * 100.0).round()), "seconds": (secs * 100.0).round() / 100.0})
        );
    }
}
