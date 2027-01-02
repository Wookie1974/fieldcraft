//! Fork-only study (round 65): the prototype tools that wait for Mickey's yes (Auto Hex, Join
//! Bodies, Fit Bodies, Refine Here, Select Similar Faces, Beam Line with its supports, Midsurface)
//! run on the random parts of [`super::mesh_fuzz`]. Each result must be right or refused with a
//! reason; each tool's one undo step gives the model back as it was, and a saved and reopened
//! model is the same model. Run with
//! `FC_FUZZ_N=100 FC_FUZZ_OUT=out.jsonl cargo test -p fieldcraft-engine --lib proto_fuzz -- --ignored --nocapture`.

#[cfg(test)]
mod tests {
    use std::f64::consts::PI;
    use std::io::Write;

    use serde_json::{Value, json};

    use super::super::mesh_fuzz::tests::{Meet, Part, Rng, b, box_area, cut_box, faces_where, join_box, nodes_where, part, skin_area, words};
    use crate::Session;

    const YOUNG: f64 = 210_000.0;
    const FORCE: f64 = 1000.0;

    fn env<T: std::str::FromStr>(k: &str, d: T) -> T {
        std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
    }

    fn shard_skip(i: usize) -> bool {
        let shard: Option<(usize, usize)> = std::env::var("FC_FUZZ_SHARD").ok().and_then(|v| {
            let (k, m) = v.split_once('/')?;
            Some((k.parse().ok()?, m.parse().ok()?))
        });
        shard.is_some_and(|(k, m)| m > 0 && i % m != k)
    }

    fn open(script: &[Value]) -> Result<(crate::tests::TempDir, Session), String> {
        let bytes = fieldcraft_geometry::script_design(&json!({"commands": script}).to_string()).map_err(|e| format!("design: {e}"))?;
        let (dir, path) = crate::tests::design_file(&bytes);
        let mut s = Session::default();
        s.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).map_err(|e| e.to_string())?;
        s.execute("geometry.open", &json!({"path": path})).map_err(|e| format!("open: {e}"))?;
        Ok((dir, s))
    }

    fn body_names(s: &Session) -> Vec<String> {
        s.design.as_ref().map(|d| d.bodies.iter().map(|b| b.name.clone()).collect()).unwrap_or_default()
    }

    /// The top-level parts of two models that differ (empty when they are the same).
    fn model_diff(a: &fieldcraft_model::Model, b: &fieldcraft_model::Model) -> Vec<String> {
        if a == b {
            return Vec::new();
        }
        let (x, y) = (serde_json::to_value(a).unwrap_or_default(), serde_json::to_value(b).unwrap_or_default());
        let keys: std::collections::BTreeSet<String> = x.as_object().into_iter().chain(y.as_object()).flat_map(|o| o.keys().cloned()).collect();
        let mut out: Vec<String> = keys.into_iter().filter(|k| x.get(k) != y.get(k)).collect();
        if out.is_empty() {
            out.push("(equal as JSON, unequal in memory)".into());
        }
        out
    }

    /// Undo once after a tool: the model and the design's bodies as before it. When one undo is
    /// not enough, how many it takes (up to six), to tell a tool of several steps from one whose
    /// undo loses something.
    fn undo_check(s: &mut Session, before: &fieldcraft_model::Model, bodies: &[String]) -> Value {
        let mut t = s.clone();
        let mut first: Option<Value> = None;
        for k in 1..=6 {
            if let Err(e) = t.execute("edit.undo", &json!({})) {
                return first.unwrap_or_else(|| json!({"ok": false, "error": e.to_string()}));
            }
            let diff = model_diff(before, &t.model);
            let same_bodies = body_names(&t) == bodies;
            let ok = diff.is_empty() && same_bodies;
            if k == 1 {
                first = Some(json!({"ok": ok, "diff": diff, "bodies": same_bodies}));
                if ok {
                    break;
                }
            } else if ok {
                if let Some(f) = first.as_mut() {
                    f["steps"] = json!(k);
                }
                break;
            }
        }
        first.unwrap_or(Value::Null)
    }

    /// Save and open again in a fresh session: the same model and bodies.
    fn reopen_check(s: &mut Session, dir: &std::path::Path, tag: &str) -> Value {
        let path = dir.join(format!("{tag}.fieldcraft"));
        let Some(path) = path.to_str() else { return json!({"ok": false, "error": "path"}) };
        if let Err(e) = s.execute("file.save", &json!({"path": path})) {
            return json!({"ok": false, "error": format!("save: {e}")});
        }
        let mut t = Session::default();
        match t.execute("file.open", &json!({"path": path})) {
            Err(e) => json!({"ok": false, "error": format!("open: {e}")}),
            Ok(r) => {
                let diff = model_diff(&s.model, &t.model);
                let same_bodies = body_names(&t) == body_names(s);
                json!({"ok": diff.is_empty() && same_bodies, "diff": diff, "bodies": [body_names(s), body_names(&t)], "warnings": r.get("warnings")})
            }
        }
    }

    /// Volume (mm³) of the mesh of every body, with the invalid and cracked counts.
    fn mesh_state(s: &Session) -> (f64, u64, u64) {
        // On a copy: the set it makes would be two more undo steps.
        let mut s = s.clone();
        let s = &mut s;
        let geometry: Vec<Value> = body_names(s).iter().map(|b| json!({"body": b})).collect();
        let _ = s.execute("model.set.create", &json!({"name": "pf-all", "geometry": geometry}));
        let q = s.execute("mesh.verify", &json!({"set": "pf-all"})).unwrap_or(Value::Null);
        let _ = s.execute("model.set.delete", &json!({"name": "pf-all"}));
        let dup = s.execute("mesh.check.duplicates", &json!({})).unwrap_or(Value::Null);
        (q["volume"].as_f64().unwrap_or(f64::NAN), q["invalid"].as_u64().unwrap_or(0), dup["counts"]["cracks"].as_u64().unwrap_or(0))
    }

    /// Pull the meshed part with FORCE along `axis` (held at its low end, pulled at its high end):
    /// the mean end movement (mm) and the length (mm).
    fn pull(s: &mut Session, axis: usize) -> Result<(f64, f64), String> {
        let pts: Vec<[f64; 3]> = s.model.nodes().values().map(|n| n.xyz.map(|v| v * 1000.0)).collect();
        let top = pts.iter().map(|q| q[axis]).fold(f64::MIN, f64::max);
        let low = pts.iter().map(|q| q[axis]).fold(f64::MAX, f64::min);
        let eps = 1e-3;
        let end = faces_where(&s.model, |q| (q[axis] - top).abs() < eps);
        let held = nodes_where(&s.model, |q| (q[axis] - low).abs() < eps);
        let tip = nodes_where(&s.model, |q| (q[axis] - top).abs() < eps);
        let all: Vec<Value> = body_names(s).iter().map(|b| json!({"body": b})).collect();
        let mut vals = [None::<f64>; 6];
        vals[axis] = Some(0.0);
        let first = *held.first().ok_or("no held node")?;
        let second = *held.last().ok_or("no held node")?;
        let third = if axis == 2 { [None, Some(0.0), None] } else { [None, None, Some(0.0)] };
        let mut v = [0.0; 3];
        v[axis] = FORCE;
        let c = vec![
            ("model.material.create", json!({"name": "S", "elastic": {"type": "isotropic", "young": YOUNG, "poisson": 0.3}})),
            ("model.set.create", json!({"name": "all", "geometry": all})),
            ("model.section.create", json!({"name": "s", "set": "all", "material": "S", "kind": {"type": "solid"}})),
            ("model.set.create", json!({"name": "held", "nodes": held})),
            ("model.set.create", json!({"name": "end", "faces": end})),
            ("model.set.create", json!({"name": "tip", "nodes": tip})),
            ("model.boundary_condition.create", json!({"name": "h", "type": "displacement", "target": {"set": "held"}, "values": vals})),
            ("model.set.create", json!({"name": "p1", "nodes": [first]})),
            ("model.set.create", json!({"name": "p2", "nodes": [second]})),
            (
                "model.boundary_condition.create",
                json!({"name": "a", "type": "displacement", "target": {"set": "p1"}, "values": [0, 0, 0, null, null, null]}),
            ),
            (
                "model.boundary_condition.create",
                json!({"name": "b", "type": "displacement", "target": {"set": "p2"}, "values": [third[0], third[1], third[2], null, null, null]}),
            ),
            ("model.load.create", json!({"name": "pull", "type": "force", "distribution": "total", "target": {"set": "end"}, "vector": v})),
            ("model.step.create", json!({"name": "s", "procedure": {"type": "static"}, "boundary_conditions": ["h", "a", "b"], "loads": ["pull"]})),
            ("solve.static", json!({"step": "s"})),
        ];
        for (cmd, prm) in c {
            s.execute(cmd, &prm).map_err(|e| format!("{cmd}: {e}"))?;
        }
        Ok((tip_mean(s, axis)?, top - low))
    }

    /// The planar faces (by body and name) of the design facing along `axis` (`sign` ±1) at the
    /// part's extreme there.
    fn end_faces(s: &Session, axis: usize, sign: f64) -> Vec<Value> {
        use fieldcraft_geometry::FaceSurface;
        let Some(d) = s.design.as_ref() else { return Vec::new() };
        let mut found: Vec<(f64, Value)> = Vec::new();
        for body in &d.bodies {
            let Ok(surfaces) = body.face_surfaces() else { continue };
            for (f, x) in body.faces().iter().zip(&surfaces) {
                if let Some(FaceSurface::Plane { normal, point }) = x
                    && normal[axis] * sign > 0.999
                {
                    found.push((point[axis] * sign, json!({"body": body.name, "face": f.name})));
                }
            }
        }
        let far = found.iter().map(|f| f.0).fold(f64::MIN, f64::max);
        found.into_iter().filter(|f| (f.0 - far).abs() < 1e-6).map(|f| f.1).collect()
    }

    /// [`pull`] with every set made from geometry, so a new mesh keeps them (Refine Here): the
    /// low end face fixed, the high end face pulled and probed.
    fn pull_geometry(s: &mut Session, axis: usize) -> Result<f64, String> {
        let held = end_faces(s, axis, -1.0);
        let end = end_faces(s, axis, 1.0);
        if held.is_empty() || end.is_empty() {
            return Err("no end faces".into());
        }
        let all: Vec<Value> = body_names(s).iter().map(|b| json!({"body": b})).collect();
        let mut v = [0.0; 3];
        v[axis] = FORCE;
        let c = vec![
            ("model.material.create", json!({"name": "S", "elastic": {"type": "isotropic", "young": YOUNG, "poisson": 0.3}})),
            ("model.set.create", json!({"name": "all", "geometry": all})),
            ("model.section.create", json!({"name": "s", "set": "all", "material": "S", "kind": {"type": "solid"}})),
            ("model.set.create", json!({"name": "held", "geometry": held})),
            ("model.set.create", json!({"name": "tip", "geometry": end})),
            ("model.boundary_condition.create", json!({"name": "h", "type": "fixed", "target": {"set": "held"}})),
            ("model.load.create", json!({"name": "pull", "type": "force", "distribution": "total", "target": {"set": "tip"}, "vector": v})),
            ("model.step.create", json!({"name": "s", "procedure": {"type": "static"}, "boundary_conditions": ["h"], "loads": ["pull"]})),
            ("solve.static", json!({"step": "s"})),
        ];
        for (cmd, prm) in c {
            s.execute(cmd, &prm).map_err(|e| format!("{cmd}: {e}"))?;
        }
        tip_mean_area(s, axis)
    }

    fn tip_mean(s: &mut Session, axis: usize) -> Result<f64, String> {
        let probe = s.execute("solve.probe", &json!({"step": "s", "set": "tip"})).map_err(|e| e.to_string())?;
        let us: Vec<f64> = probe["nodes"].as_array().into_iter().flatten().filter_map(|n| n["displacement"][axis].as_f64()).collect();
        if us.is_empty() {
            return Err("no tip movement".into());
        }
        Ok(us.iter().sum::<f64>() / us.len() as f64)
    }

    /// The tip's mean movement weighted by area (each skin face on the tip plane shares its area
    /// among its nodes), so a mesh finer on part of the face does not weigh that part more.
    fn tip_mean_area(s: &mut Session, axis: usize) -> Result<f64, String> {
        let probe = s.execute("solve.probe", &json!({"step": "s", "set": "tip"})).map_err(|e| e.to_string())?;
        let by_node: std::collections::HashMap<u64, f64> =
            probe["nodes"].as_array().into_iter().flatten().filter_map(|n| Some((n["node"].as_u64()?, n["displacement"][axis].as_f64()?))).collect();
        let pts: Vec<[f64; 3]> = s.model.nodes().values().map(|n| n.xyz.map(|v| v * 1000.0)).collect();
        let top = pts.iter().map(|q| q[axis]).fold(f64::MIN, f64::max);
        let faces = faces_where(&s.model, |q| (q[axis] - top).abs() < 1e-3);
        let (mut sum, mut area) = (0.0, 0.0);
        for f in faces {
            let (Some(e), Some(k)) = (f["element"].as_u64().and_then(|e| s.model.element(e as u32)), f["face"].as_u64()) else { continue };
            let Some(local) = e.kind.faces().get(k as usize - 1) else { continue };
            let nodes: Vec<u32> = local.iter().filter_map(|&j| e.nodes.get(j).copied()).collect();
            let x: Vec<[f64; 3]> = nodes.iter().filter_map(|n| s.model.node(*n).map(|p| p.xyz.map(|c| c * 1000.0))).collect();
            let Some(a) = fieldcraft_fem::mortar::face_area_vector(&x) else { continue };
            let a = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
            let us: Vec<f64> = nodes.iter().filter_map(|n| by_node.get(&u64::from(*n)).copied()).collect();
            if us.is_empty() {
                continue;
            }
            sum += a * us.iter().sum::<f64>() / us.len() as f64;
            area += a;
        }
        if area > 0.0 { Ok(sum / area) } else { tip_mean(s, axis) }
    }

    /// The hand value of the pull (mm), where the part has one: a block's P L/(E A), a stepped
    /// shaft's P/E (h1/A1 + h2/A2).
    fn pull_hand(p: &Part, length: f64) -> Option<f64> {
        match p.family {
            "block" => Some(FORCE * length * length / (YOUNG * p.volume)),
            _ => None,
        }
    }

    fn out_file(default: &str) -> std::fs::File {
        std::fs::File::create(std::env::var("FC_FUZZ_OUT").unwrap_or_else(|_| default.into())).unwrap()
    }

    fn rel(a: f64, b: f64) -> f64 {
        (a - b) / b
    }

    /// Auto Hex, Fit and Join Bodies, Select Similar Faces and Refine Here on the random parts.
    #[test]
    #[ignore = "fork-only study: the prototype tools on random parts"]
    fn proto_fuzz() {
        let n: usize = env("FC_FUZZ_N", 20);
        let seed: u64 = env("FC_FUZZ_SEED", 1);
        let only: Option<String> = std::env::var("FC_FUZZ_ONLY").ok();
        let tools: String = env("FC_FUZZ_TOOLS", "auto,join,similar,refine".to_string());
        let mut out = out_file("proto_fuzz.jsonl");
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15 ^ seed.wrapping_mul(0x2545_F491_4F6C_DD1D));
        let mut tally: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
        let mut record = |rec: Value, out: &mut std::fs::File| {
            *tally.entry(format!("{} {}", rec["tool"].as_str().unwrap_or("?"), rec["verdict"].as_str().unwrap_or("?"))).or_default() += 1;
            writeln!(out, "{rec}").unwrap();
            out.flush().unwrap();
        };
        for i in 0..n {
            let p = part(i, &mut rng);
            if only.as_deref().is_some_and(|o| !p.name.contains(o)) || shard_skip(i) {
                continue;
            }
            let Ok((dir, base)) = open(&p.script) else {
                record(json!({"part": p.name, "tool": "open", "verdict": "no-design"}), &mut out);
                continue;
            };
            let extent = p.volume.cbrt();
            let size = (((extent / 4.0).max(p.small * 0.8)) * 100.0).round() / 100.0;
            let tol = if p.curved { 0.03 } else { 0.005 };
            let bodies = body_names(&base);
            if tools.contains("auto") {
                record(auto_hex(&p, &base, dir.path(), size, tol, &bodies), &mut out);
            }
            if tools.contains("join") && p.meet != Meet::One {
                for rec in join_bodies(&p, &base, dir.path(), size, &bodies) {
                    record(rec, &mut out);
                }
            }
            if tools.contains("similar")
                && let Some(rec) = similar(&p, &base, &mut rng_for(i))
            {
                record(rec, &mut out);
            }
            if tools.contains("refine") && matches!(p.family, "block" | "shaft" | "plate-holes" | "ribs" | "pocket") {
                record(refine(&p, &base, dir.path(), size, &bodies), &mut out);
            }
        }
        for (k, v) in &tally {
            eprintln!("TALLY {k}: {v}");
        }
    }

    /// Parts no structured route takes, for Auto Hex's other routes: a block drilled through
    /// down and across (the holes of one radius crossing at its middle), and an L bracket with a
    /// hole through each leg.
    fn hard_part(i: usize, r: &mut Rng) -> Part {
        let family = ["cross", "bracket"][i % 2];
        let name = format!("{family}-{i}");
        let cyl_axis = |base: [f64; 3], axis: &str, rad: f64, h: f64| json!({"command": "solid.cylinder", "params": {"base": base, "axis": axis, "radius": rad, "height": h, "operation": "cut", "targets": ["P"]}});
        let (script, volume, small) = if family == "cross" {
            let (l, w, h) = (r.range(30.0, 80.0), r.range(30.0, 80.0), r.range(30.0, 80.0));
            let rad = r.range(3.0, l.min(w).min(h) / 5.0);
            let script = vec![
                b([0.0, 0.0, 0.0], l, w, h, "P"),
                cyl_axis([l / 2.0, w / 2.0, -1.0], "Z", rad, h + 2.0),
                cyl_axis([-1.0, w / 2.0, h / 2.0], "X", rad, l + 2.0),
            ];
            // Two holes of one radius crossing at right angles share a Steinmetz solid, 16 r³ / 3.
            (script, l * w * h - PI * rad * rad * (h + l) + 16.0 * rad.powi(3) / 3.0, 2.0 * rad)
        } else {
            let (l, w, t, hgt) = (r.range(40.0, 100.0), r.range(20.0, 60.0), r.range(4.0, 12.0), r.range(30.0, 80.0));
            let (r1, r2) = (r.range(2.5, (w / 5.0).min((l - t) / 5.0)), r.range(2.5, (w / 5.0).min(hgt / 5.0)));
            let script = vec![
                b([0.0, 0.0, 0.0], l, w, t, "P"),
                join_box([0.0, 0.0, t], t, w, hgt, "P"),
                cyl_axis([t + (l - t) / 2.0, w / 2.0, -1.0], "Z", r1, t + 2.0),
                cyl_axis([-1.0, w / 2.0, t + hgt / 2.0], "X", r2, t + 2.0),
            ];
            (script, l * w * t + t * w * hgt - PI * (r1 * r1 + r2 * r2) * t, t.min(2.0 * r1))
        };
        Part { name, family, script, volume, area: f64::NAN, bodies: vec!["P".into()], curved: true, meet: Meet::One, small, contact: 0.0 }
    }

    /// Auto Hex on parts no structured route takes: the route each takes, the volume, a valid
    /// mesh, one undo and save + reopen.
    #[test]
    #[ignore = "fork-only study: Auto Hex's other routes"]
    fn proto_auto_hard() {
        let n: usize = env("FC_FUZZ_N", 20);
        let mut out = out_file("proto_auto_hard.jsonl");
        let mut r = Rng(0xA076_1D64_78BD_642F ^ env::<u64>("FC_FUZZ_SEED", 1));
        let mut tally: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
        for i in 0..n {
            let p = hard_part(i, &mut r);
            if shard_skip(i) {
                continue;
            }
            let Ok((dir, base)) = open(&p.script) else {
                writeln!(out, "{}", json!({"part": p.name, "verdict": "no-design"})).unwrap();
                continue;
            };
            let size = ((p.volume.cbrt() / 6.0).max(p.small * 0.8) * 100.0).round() / 100.0;
            let bodies = body_names(&base);
            let rec = auto_hex(&p, &base, dir.path(), size, 0.03, &bodies);
            *tally.entry(format!("{} {}", rec["family"].as_str().unwrap_or("?"), rec["verdict"].as_str().unwrap_or("?"))).or_default() += 1;
            writeln!(out, "{rec}").unwrap();
            out.flush().unwrap();
        }
        for (k, v) in &tally {
            eprintln!("TALLY {k}: {v}");
        }
    }

    /// A random assembly of 4 to 12 bodies on a base plate: blocks and L brackets standing on
    /// it (touching, 0.02 mm above it or 0.05 mm into it), a washer with a block on it, a tube
    /// through a hole in it, a cover plate bolted through it. The exact volume of each body, and
    /// which bodies stand off the plate (gaps) or into it (overlaps).
    struct Assembly {
        name: String,
        script: Vec<Value>,
        bodies: Vec<String>,
        /// Σ of each body's own volume (mm³): overlaps counted in each body.
        volume: f64,
        gaps: Vec<(String, f64)>,
        overlaps: Vec<(String, f64)>,
        kinds: Vec<&'static str>,
    }

    fn assembly(i: usize, r: &mut Rng) -> Assembly {
        let (l, w, t) = (r.range(120.0, 250.0), r.range(80.0, 160.0), r.range(6.0, 15.0));
        let items = r.int(2, 8);
        let cols = ((items as f64).sqrt().ceil() as usize).max(1);
        let rows = items.div_ceil(cols);
        let (cl, cw) = (l / cols as f64, w / rows as f64);
        let mut script = vec![b([0.0, 0.0, 0.0], l, w, t, "Base")];
        let mut bodies = vec!["Base".to_string()];
        let mut base_volume = l * w * t;
        let mut volume = 0.0;
        let (mut gaps, mut overlaps, mut kinds) = (Vec::new(), Vec::new(), Vec::new());
        let cut = |target: &str, base: [f64; 3], rad: f64, h: f64| json!({"command": "solid.cylinder", "params": {"base": base, "axis": "Z", "radius": rad, "height": h, "operation": "cut", "targets": [target]}});
        let new_cyl = |name: &str, base: [f64; 3], rad: f64, h: f64| json!({"command": "solid.cylinder", "params": {"base": base, "axis": "Z", "radius": rad, "height": h, "body_name": name, "operation": "new"}});
        let join_cyl = |target: &str, base: [f64; 3], rad: f64, h: f64| json!({"command": "solid.cylinder", "params": {"base": base, "axis": "Z", "radius": rad, "height": h, "operation": "join", "targets": [target]}});
        for k in 0..items {
            let (x0, y0) = ((k % cols) as f64 * cl, (k / cols) as f64 * cw);
            let (cx, cy) = (x0 + cl / 2.0, y0 + cw / 2.0);
            let side = cl.min(cw);
            let name = format!("I{k}");
            // How the item meets the plate: most touch, some stand a hair off, some press in.
            let roll = r.next();
            let dz = if roll < 0.1 {
                0.02
            } else if roll < 0.2 {
                -0.05
            } else {
                0.0
            };
            let kind = ["block", "bracket", "washer", "tube", "bolt"][r.int(0, 4)];
            kinds.push(kind);
            match kind {
                "block" | "bracket" => {
                    let (a, c) = (r.range(side * 0.3, side * 0.7), r.range(side * 0.3, side * 0.7));
                    let h = r.range(10.0, 60.0);
                    let corner = [cx - a / 2.0, cy - c / 2.0, t + dz];
                    if kind == "block" {
                        script.push(b(corner, a, c, h, &name));
                        volume += a * c * h;
                        if dz < 0.0 {
                            overlaps.push((name.clone(), -dz * a * c));
                        }
                    } else {
                        let ft = r.range(3.0, 8.0);
                        script.push(b(corner, a, c, ft, &name));
                        script.push(join_box([corner[0], corner[1], corner[2] + ft], ft, c, h, &name));
                        volume += a * c * ft + ft * c * h;
                        if dz < 0.0 {
                            overlaps.push((name.clone(), -dz * a * c));
                        }
                    }
                    if dz > 0.0 {
                        gaps.push((name.clone(), dz));
                    }
                    bodies.push(name);
                }
                "washer" => {
                    let ro = r.range(side * 0.2, side * 0.4);
                    let ri = ro * r.range(0.3, 0.6);
                    let tw = r.range(2.0, 5.0);
                    script.push(new_cyl(&name, [cx, cy, t + dz], ro, tw));
                    script.push(cut(&name, [cx, cy, t + dz - 1.0], ri, tw + 2.0));
                    volume += PI * (ro * ro - ri * ri) * tw;
                    if dz > 0.0 {
                        gaps.push((name.clone(), dz));
                    } else if dz < 0.0 {
                        overlaps.push((name.clone(), -dz * PI * (ro * ro - ri * ri)));
                    }
                    bodies.push(name.clone());
                    // A block standing on the washer, over its hole.
                    let a = ro * 1.2;
                    let h = r.range(8.0, 30.0);
                    let top = format!("{name}b");
                    script.push(b([cx - a / 2.0, cy - a / 2.0, t + dz + tw], a, a, h, &top));
                    volume += a * a * h;
                    bodies.push(top);
                }
                "tube" => {
                    // A tube through a hole in the plate, touching its wall.
                    let ro = r.range(side * 0.15, side * 0.35);
                    let ri = ro * r.range(0.5, 0.8);
                    let h = r.range(20.0, 80.0);
                    script.push(cut("Base", [cx, cy, -1.0], ro, t + 2.0));
                    base_volume -= PI * ro * ro * t;
                    script.push(new_cyl(&name, [cx, cy, -10.0], ro, h + t + 10.0));
                    script.push(cut(&name, [cx, cy, -11.0], ri, h + t + 12.0));
                    volume += PI * (ro * ro - ri * ri) * (h + t + 10.0);
                    bodies.push(name);
                }
                _ => {
                    // A cover plate held by a bolt through it and the plate (shank touching both
                    // holes' walls, head on the cover).
                    let (a, c, tc) = (side * 0.8, side * 0.8, r.range(3.0, 10.0));
                    let rb = r.range(3.0, side * 0.12);
                    let cover = format!("{name}c");
                    script.push(b([cx - a / 2.0, cy - c / 2.0, t], a, c, tc, &cover));
                    script.push(cut(&cover, [cx, cy, t - 1.0], rb, tc + 2.0));
                    script.push(cut("Base", [cx, cy, -1.0], rb, t + 2.0));
                    base_volume -= PI * rb * rb * t;
                    volume += a * c * tc - PI * rb * rb * tc;
                    let hh = r.range(3.0, 8.0);
                    script.push(new_cyl(&name, [cx, cy, 0.0], rb, t + tc));
                    script.push(join_cyl(&name, [cx, cy, t + tc], rb * 1.8, hh));
                    volume += PI * rb * rb * (t + tc) + PI * (rb * 1.8).powi(2) * hh;
                    bodies.push(cover);
                    bodies.push(name);
                }
            }
        }
        Assembly { name: format!("asm-{i}"), script, bodies, volume: volume + base_volume, gaps, overlaps, kinds }
    }

    /// The planar faces of body `Base` (or of the only body) facing down at its lowest.
    fn base_bottom(s: &Session) -> Vec<Value> {
        use fieldcraft_geometry::FaceSurface;
        let Some(d) = s.design.as_ref() else { return Vec::new() };
        let body = d.body("Base").or_else(|| if d.bodies.len() == 1 { d.bodies.first() } else { None });
        let Some(body) = body else { return Vec::new() };
        let Ok(surfaces) = body.face_surfaces() else { return Vec::new() };
        let found: Vec<(f64, Value)> = body
            .faces()
            .iter()
            .zip(&surfaces)
            .filter_map(|(f, x)| match x {
                Some(FaceSurface::Plane { normal, point }) if normal[2] < -0.999 => Some((point[2], json!({"body": body.name, "face": f.name}))),
                _ => None,
            })
            .collect();
        let low = found.iter().map(|f| f.0).fold(f64::MAX, f64::min);
        found.into_iter().filter(|f| (f.0 - low).abs() < 1e-6).map(|f| f.1).collect()
    }

    /// The routes an assembly goes through: develop's tet and Partitioned meshes, Auto Hex, and
    /// Fit Bodies with Join Bodies before a tet mesh.
    fn assembly_routes(size: f64) -> Vec<(&'static str, Vec<(&'static str, Value)>)> {
        vec![
            ("tet", vec![("mesh.tet.generate", json!({"size": size, "order": "linear"}))]),
            ("cells", vec![("mesh.cells", json!({"default": "auto", "size": size, "order": 1}))]),
            ("auto-hex", vec![("mesh.hex.auto", json!({"size": size, "order": 1}))]),
            (
                "fit+join",
                vec![
                    ("geometry.bodies.fit", json!({"all": true})),
                    ("JOIN", Value::Null),
                    ("mesh.tet.generate", json!({"size": size, "order": "linear"})),
                ],
            ),
        ]
    }

    /// Round 69: do rings of ties give wrong numbers? Each assembly through one route
    /// (`FC_RING_ROUTE`: auto-hex, default, with `FC_RING_KEEP` set or not; or join, Fit Bodies
    /// and Join Bodies with a tet10 mesh as the reference), two loads (gravity down, and sideways
    /// along x), held at the base's underside. Prints per assembly whether Auto Hex's ties form a
    /// ring, each body's top point's displacement and von Mises (nearest node to the top centre of
    /// its bounding box), the largest displacement and stress, and for auto-hex every node's.
    #[test]
    #[ignore = "fork-only study: rings of ties"]
    fn ring_study() {
        let n: usize = env("FC_FUZZ_N", 100);
        let route = std::env::var("FC_RING_ROUTE").unwrap_or_else(|_| "auto-hex".into());
        let mut out = out_file("ring_study.jsonl");
        let mut r = Rng(0xBF58_476D_1CE4_E5B9 ^ env::<u64>("FC_FUZZ_SEED", 1));
        for i in 0..n {
            let a = assembly(i, &mut r);
            if shard_skip(i) {
                continue;
            }
            let Ok((_dir, base)) = open(&a.script) else { continue };
            let size = ((a.volume.cbrt() / 8.0).max(4.0) * 100.0).round() / 100.0;
            // Each body's top centre, in metres.
            let tops: Vec<(String, [f64; 3])> = base
                .design
                .as_ref()
                .map(|d| {
                    d.bodies
                        .iter()
                        .filter_map(|b| {
                            b.measure().ok().map(|m| {
                                (
                                    b.name.clone(),
                                    [
                                        0.5 * (m.bbox_min[0] + m.bbox_max[0]) * 1e-3,
                                        0.5 * (m.bbox_min[1] + m.bbox_max[1]) * 1e-3,
                                        m.bbox_max[2] * 1e-3,
                                    ],
                                )
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            // The base's underside, where it sits: held there whatever the route joins.
            let floor = base.design.as_ref().and_then(|d| d.body("Base")).and_then(|b| b.measure().ok()).map_or(0.0, |m| m.bbox_min[2]);
            let mut s = base.clone();
            let meshed = if route == "join" {
                s.execute("geometry.bodies.fit", &json!({"all": true}))
                    .and_then(|_| {
                        let all = body_names(&s);
                        s.execute("geometry.bodies.join", &json!({"bodies": all}))
                    })
                    .and_then(|_| s.execute("mesh.tet.generate", &json!({"size": size, "order": "quadratic"})))
            } else {
                s.execute("mesh.hex.auto", &json!({"size": size, "order": 1}))
            };
            let mut rec = json!({"asm": a.name, "route": route, "keep": std::env::var("FC_RING_KEEP").is_ok()});
            if let Err(e) = meshed {
                rec["error"] = json!(e.to_string());
                writeln!(out, "{rec}").unwrap();
                continue;
            }
            // The bodies each tie joins (follower, leader) by the first face of its sets.
            let body_of = |s: &Session, set: &str| -> String {
                let e = s.model.set(set).and_then(|x| x.faces.first()).map(|f| f.element).unwrap_or(0);
                body_names(s).into_iter().find(|b| s.model.body_elements(b).contains(&e)).unwrap_or_default()
            };
            let held: Vec<Value> = if route == "join" {
                body_names(&s)
                    .iter()
                    .flat_map(|name| {
                        let Some(b) = s.design.as_ref().and_then(|d| d.body(name)) else { return Vec::new() };
                        let Ok(surfaces) = b.face_surfaces() else { return Vec::new() };
                        b.faces()
                            .iter()
                            .zip(surfaces)
                            .filter(|(_, x)| matches!(x, Some(fieldcraft_geometry::FaceSurface::Plane { normal, point }) if normal[2] < -0.999 && (point[2] - floor).abs() < 1e-6))
                            .map(|(f, _)| json!({"body": name, "face": f.name}))
                            .collect()
                    })
                    .collect()
            } else {
                base_bottom(&s)
            };
            let roles: Vec<(String, String)> = s.model.ties().values().map(|t| (body_of(&s, &t.secondary), body_of(&s, &t.main))).collect();
            let pairs: Vec<(&str, &str)> = roles.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
            rec["ring"] = json!(crate::cmd::auto_hex::ring_of(&pairs).is_some());
            rec["roles"] = json!(roles);
            let bodies = body_names(&s);
            let setup = [
                (
                    "model.material.create",
                    json!({"name": "Steel", "density": 7.85e-9, "elastic": {"type": "isotropic", "young": 210000.0, "poisson": 0.3}}),
                ),
                ("model.set.create", json!({"name": "all", "geometry": bodies.iter().map(|b| json!({"body": b})).collect::<Vec<_>>()})),
                ("model.section.create", json!({"name": "sec", "set": "all", "material": "Steel", "kind": {"type": "solid"}})),
                ("model.set.create", json!({"name": "held", "geometry": held})),
                ("model.boundary_condition.create", json!({"name": "h", "type": "fixed", "target": {"set": "held"}})),
                ("model.load.create", json!({"name": "down", "type": "gravity", "acceleration": [0, 0, -9810.0]})),
                ("model.load.create", json!({"name": "side", "type": "gravity", "acceleration": [9810.0, 0, 0]})),
                ("model.step.create", json!({"name": "down", "procedure": {"type": "static"}, "boundary_conditions": ["h"], "loads": ["down"]})),
                ("model.step.create", json!({"name": "side", "procedure": {"type": "static"}, "boundary_conditions": ["h"], "loads": ["side"]})),
            ];
            let mut bad = None;
            for (cmd, p) in setup {
                if let Err(e) = s.execute(cmd, &p) {
                    bad = Some(format!("{cmd}: {e}"));
                    break;
                }
            }
            if let Some(e) = bad {
                rec["error"] = json!(e);
                writeln!(out, "{rec}").unwrap();
                continue;
            }
            for step in ["down", "side"] {
                if let Err(e) = s.execute("solve.static", &json!({"step": step})) {
                    rec[step] = json!({"error": e.to_string().chars().take(200).collect::<String>()});
                    continue;
                }
                let Some(res) = s.result(step).cloned() else { continue };
                let pick = crate::results::Pick::default();
                let labels = res.nodes().to_vec();
                let u = crate::results::displacements(&res, pick).map(|u| u.to_vec()).unwrap_or_default();
                let vm = crate::results::field_values(&s.model, &res, crate::results::Field::VonMises, pick).unwrap_or_default();
                let xyz: Vec<[f64; 3]> = labels.iter().map(|l| s.model.node(*l).map_or([f64::NAN; 3], |n| n.xyz)).collect();
                let near = |p: [f64; 3]| -> Option<usize> {
                    (0..xyz.len()).min_by(|&i, &j| {
                        let d = |k: usize| (0..3).map(|c| (xyz[k][c] - p[c]).powi(2)).sum::<f64>();
                        d(i).total_cmp(&d(j))
                    })
                };
                let top: Vec<Value> = tops
                    .iter()
                    .filter_map(|(name, p)| near(*p).map(|k| json!({"body": name, "u": u.get(k), "vm": vm.get(k), "off": (0..3).map(|c| (xyz[k][c] - p[c]).powi(2)).sum::<f64>().sqrt()})))
                    .collect();
                let umax = u.iter().map(|v| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()).fold(0.0, f64::max);
                let vmax = vm.iter().copied().fold(0.0, f64::max);
                let mut one = json!({"tops": top, "umax": umax, "vmax": vmax});
                if route != "join" {
                    one["labels"] = json!(labels);
                    one["u"] = json!(u);
                    one["vm"] = json!(vm);
                }
                rec[step] = one;
            }
            writeln!(out, "{rec}").unwrap();
        }
    }

    /// Random assemblies through every route: the mesh's mass against the bodies' (ρ V), the
    /// reactions under gravity against the weight, every body meshed, loose parts named.
    #[test]
    #[ignore = "fork-only study: random assemblies"]
    fn proto_assemblies() {
        let n: usize = env("FC_FUZZ_N", 20);
        let only_route: Option<String> = std::env::var("FC_FUZZ_ROUTE").ok();
        let mut out = out_file("proto_assemblies.jsonl");
        let mut r = Rng(0xBF58_476D_1CE4_E5B9 ^ env::<u64>("FC_FUZZ_SEED", 1));
        let mut tally: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
        let (rho, g) = (7.85e-9, 9810.0);
        for i in 0..n {
            let a = assembly(i, &mut r);
            if shard_skip(i) {
                continue;
            }
            let Ok((dir, base)) = open(&a.script) else {
                writeln!(out, "{}", json!({"asm": a.name, "verdict": "no-design"})).unwrap();
                continue;
            };
            let opened = body_names(&base);
            let size = ((a.volume.cbrt() / 8.0).max(4.0) * 100.0).round() / 100.0;
            for (route, steps) in assembly_routes(size) {
                if only_route.as_deref().is_some_and(|o| o != route) {
                    continue;
                }
                let mut s = base.clone();
                let mut rec = json!({"asm": a.name, "script": if std::env::var("FC_FUZZ_REPLY").is_ok() { json!(a.script) } else { Value::Null }, "route": route, "bodies": a.bodies.len(), "kinds": a.kinds, "gaps": a.gaps.len(), "overlaps": a.overlaps.len(), "size": size, "opened": opened.len()});
                let started = std::time::Instant::now();
                let mut said = Vec::new();
                let mut failed: Option<String> = None;
                let mut expected_volume = a.volume;
                for (cmd, prm) in steps {
                    let reply = if cmd == "JOIN" {
                        // Join every body that touches another into one: all of them.
                        let all = body_names(&s);
                        s.execute("geometry.bodies.join", &json!({"bodies": all}))
                    } else {
                        s.execute(cmd, &prm)
                    };
                    match reply {
                        Ok(v) => {
                            said.push(words(&v));
                            if cmd == "geometry.bodies.fit" {
                                rec["fit"] = json!({"said": words(&v), "refused": v["refused"]});
                            }
                            if cmd == "JOIN" {
                                rec["joined_volume"] = v["volume"].clone();
                                if let Some(after) = v["volume"]["after"].as_f64() {
                                    expected_volume = after;
                                }
                            }
                            if std::env::var("FC_FUZZ_REPLY").is_ok() {
                                rec[format!("reply_{cmd}")] = v.clone();
                            }
                            if cmd == "mesh.hex.auto" {
                                rec["joins"] = json!(v["joins"].as_array().map(|j| j.len()));
                                rec["routes"] = json!(v["bodies"].as_array().map(|b| b.iter().map(|x| x["route"].clone()).collect::<Vec<_>>()));
                            }
                        }
                        Err(e) => {
                            failed = Some(format!("{cmd}: {e}"));
                            break;
                        }
                    }
                }
                rec["said"] = json!(said.join(" | ").chars().take(600).collect::<String>());
                let verdict = if let Some(e) = failed {
                    rec["error"] = json!(e);
                    let low = e.to_lowercase();
                    if low.contains("touch") || low.contains("fit bodies") || low.contains("gap") || low.contains("loose") {
                        "refused"
                    } else {
                        "refused-unclear"
                    }
                } else {
                    let now = body_names(&s);
                    let lost: Vec<&String> = now.iter().filter(|b| s.model.body_elements(b).is_empty()).collect();
                    rec["lost"] = json!(lost);
                    rec["ties"] = json!(s.model.ties().len());
                    // The mass of the mesh, against the bodies' own.
                    let mut c = vec![
                        (
                            "model.material.create",
                            json!({"name": "Steel", "density": rho, "elastic": {"type": "isotropic", "young": 210000.0, "poisson": 0.3}}),
                        ),
                        ("model.set.create", json!({"name": "all", "geometry": now.iter().map(|b| json!({"body": b})).collect::<Vec<_>>()})),
                        ("model.section.create", json!({"name": "sec", "set": "all", "material": "Steel", "kind": {"type": "solid"}})),
                    ];
                    // The base's own underside (a tube or a bolt reaching below it is not held).
                    let held = base_bottom(&s);
                    c.push(("model.set.create", json!({"name": "held", "geometry": held})));
                    c.push(("model.boundary_condition.create", json!({"name": "h", "type": "fixed", "target": {"set": "held"}})));
                    c.push(("model.load.create", json!({"name": "g", "type": "gravity", "acceleration": [0, 0, -g]})));
                    c.push((
                        "model.step.create",
                        json!({"name": "s", "procedure": {"type": "static"}, "boundary_conditions": ["h"], "loads": ["g"]}),
                    ));
                    let mut setup = None;
                    for (cmd, prm) in c {
                        if let Err(e) = s.execute(cmd, &prm) {
                            setup = Some(format!("{cmd}: {e}"));
                            break;
                        }
                    }
                    let mass = s.execute("model.mass", &json!({})).ok();
                    let m = mass.as_ref().and_then(|m| m["mass"].as_f64()).unwrap_or(f64::NAN);
                    rec["mass_err"] = json!(rel(m, rho * expected_volume));
                    let solved = setup.map_or_else(|| s.execute("solve.static", &json!({"step": "s"})).map_err(|e| e.to_string()), Err);
                    match solved {
                        Err(e) => {
                            rec["solve_error"] = json!(e.chars().take(500).collect::<String>());
                            // The bodies no tie names (by the sets its two sides are).
                            let tied: std::collections::BTreeSet<String> = s
                                .model
                                .ties()
                                .values()
                                .filter_map(|t| serde_json::to_value(t).ok())
                                .flat_map(|t| [t["main"].as_str().map(str::to_string), t["secondary"].as_str().map(str::to_string)])
                                .flatten()
                                .flat_map(|set| {
                                    s.model
                                        .set(&set)
                                        .map(|x| {
                                            x.geometry
                                                .iter()
                                                .filter_map(|g| serde_json::to_value(g).ok())
                                                .filter_map(|g| g["body"].as_str().map(str::to_string))
                                                .collect::<Vec<_>>()
                                        })
                                        .unwrap_or_default()
                                })
                                .collect();
                            rec["untied"] = json!(now.iter().filter(|b| !tied.contains(*b)).collect::<Vec<_>>());
                            // The singular node: its body, and the ties whose sides reach it.
                            if let Some(node) =
                                e.split("singular at node ").nth(1).and_then(|t| t.split_whitespace().next()).and_then(|t| t.parse::<u32>().ok())
                            {
                                let body = now
                                    .iter()
                                    .find(|b| s.model.body_elements(b).iter().any(|el| s.model.element(*el).is_some_and(|x| x.nodes.contains(&node))))
                                    .cloned();
                                let nodes_of = |set: &str| -> std::collections::BTreeSet<u32> {
                                    s.model
                                        .resolve_set(set)
                                        .map(|r| r.nodes.into_iter().chain(r.faces.iter().filter_map(|f| s.model.face_nodes(*f)).flatten()).collect())
                                        .unwrap_or_default()
                                };
                                let reaching: Vec<String> = s
                                    .model
                                    .ties()
                                    .iter()
                                    .filter(|(_, t)| nodes_of(&t.main).contains(&node) || nodes_of(&t.secondary).contains(&node))
                                    .map(|(n, _)| n.clone())
                                    .collect();
                                let body_ties: Vec<String> = body
                                    .as_ref()
                                    .map(|b| {
                                        let mine: std::collections::BTreeSet<u32> = s
                                            .model
                                            .body_elements(b)
                                            .iter()
                                            .filter_map(|el| s.model.element(*el))
                                            .flat_map(|x| x.nodes.clone())
                                            .collect();
                                        s.model
                                            .ties()
                                            .iter()
                                            .filter(|(_, t)| nodes_of(&t.main).iter().chain(nodes_of(&t.secondary).iter()).any(|n| mine.contains(n)))
                                            .map(|(n, _)| n.clone())
                                            .collect()
                                    })
                                    .unwrap_or_default();
                                rec["singular"] = json!({"node": node, "body": body, "ties_at_node": reaching, "ties_of_body": body_ties});
                            }
                            let low = e.to_lowercase();
                            // A part left loose must be named: by the mesher, or by the solve (the
                            // solver's list of possible causes alone names no part).
                            let named = low.contains("loose") || said.iter().any(|w| w.to_lowercase().contains("not connected"));
                            if named {
                                "refused-loose-named"
                            } else if low.contains("a part not connected to the rest") {
                                "refused-generic-singular"
                            } else {
                                "WRONG-solve-unclear"
                            }
                        }
                        Ok(_) => {
                            let probe = s.execute("solve.probe", &json!({"step": "s", "set": "held"})).unwrap_or(Value::Null);
                            let rz: f64 = probe["nodes"].as_array().into_iter().flatten().filter_map(|n| n["reaction"][2].as_f64()).sum();
                            let weight = m * g;
                            rec["reaction_err"] = json!(rel(rz, weight));
                            rec["weight_err"] = json!(rel(rz, rho * expected_volume * g));
                            if !lost.is_empty() {
                                "WRONG-lost-body"
                            } else if !rel(m, rho * expected_volume).is_finite() || rel(m, rho * expected_volume).abs() > 0.02 {
                                "WRONG-mass"
                            } else if rel(rz, weight).abs() > 1e-4 {
                                "WRONG-reactions"
                            } else {
                                "right"
                            }
                        }
                    }
                };
                rec["secs"] = json!((started.elapsed().as_secs_f64() * 10.0).round() / 10.0);
                rec["verdict"] = json!(verdict);
                let _ = &dir;
                *tally.entry(format!("{route} {verdict}")).or_default() += 1;
                writeln!(out, "{rec}").unwrap();
                out.flush().unwrap();
            }
        }
        for (k, v) in &tally {
            eprintln!("TALLY {k}: {v}");
        }
    }

    /// A second random stream per part (so adding picks never moves the parts).
    fn rng_for(i: usize) -> Rng {
        Rng(0xD1B5_4A32_D192_ED03 ^ (i as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15))
    }

    fn auto_hex(p: &Part, base: &Session, dir: &std::path::Path, size: f64, tol: f64, bodies: &[String]) -> Value {
        let mut s = base.clone();
        let before = s.model.clone();
        let mut rec = json!({"part": p.name, "family": p.family, "tool": "auto-hex", "size": size, "volume_exact": p.volume});
        let started = std::time::Instant::now();
        let reply = s.execute("mesh.hex.auto", &json!({"size": size, "order": 1}));
        rec["secs"] = json!((started.elapsed().as_secs_f64() * 100.0).round() / 100.0);
        let verdict = match reply {
            Err(e) => {
                rec["error"] = json!(e.to_string());
                "refused"
            }
            Ok(v) => {
                rec["said"] = json!(words(&v));
                rec["routes"] = json!(v["bodies"].as_array().map(|a| a.iter().map(|b| b["route"].clone()).collect::<Vec<_>>()));
                rec["joins"] = v.get("joins").cloned().unwrap_or(Value::Null);
                let kinds: std::collections::BTreeSet<&str> = s.model.elements().values().map(|e| e.kind.name()).collect();
                rec["kinds"] = json!(kinds);
                let lost: Vec<&String> = bodies.iter().filter(|b| s.model.body_elements(b).is_empty()).collect();
                let (vol, invalid, cracks) = mesh_state(&s);
                let area = skin_area(&s.model);
                rec["volume"] = json!(vol);
                rec["volume_err"] = json!(rel(vol, p.volume));
                rec["area_err"] = json!(rel(area, p.area));
                rec["invalid"] = json!(invalid);
                rec["cracks"] = json!(cracks);
                rec["lost"] = json!(lost);
                let tied = v["joins"]
                    .as_array()
                    .is_some_and(|a| !a.is_empty() && a.iter().all(|j| j["tied"] == true || j["join"] == "tie" || j["tie"].is_string()));
                rec["tied"] = json!(tied);
                let low = words(&v).to_lowercase();
                let named = ["touch", "crack", "not connected", "loose", "overlap", "apart", "tie", "join"].iter().any(|w| low.contains(w));
                rec["undo"] = undo_check(&mut s, &before, bodies);
                rec["reopen"] = reopen_check(&mut s, dir, &format!("{}-auto", p.name));
                // The pull, against the hand value where the part has one.
                if matches!(p.family, "block" | "shaft" | "plate-holes") {
                    let mut t = s.clone();
                    let axis = if p.family == "shaft" { 2 } else { 0 };
                    match pull(&mut t, axis) {
                        Ok((u, length)) => {
                            rec["u"] = json!(u);
                            if let Some(h) = pull_hand(p, length) {
                                rec["hand"] = json!(h);
                                rec["u_err"] = json!(rel(u, h));
                            }
                        }
                        Err(e) => rec["pull_error"] = json!(e),
                    }
                }
                if !lost.is_empty() {
                    "WRONG-lost-body"
                } else if invalid > 0 {
                    "WRONG-invalid"
                } else if !rel(vol, p.volume).is_finite() || rel(vol, p.volume).abs() > tol {
                    "WRONG-volume"
                } else if p.meet != Meet::One && cracks > 0 && !tied && !named {
                    "WRONG-loose-unsaid"
                } else if rec["u_err"].as_f64().is_some_and(|e| e.abs() > 0.01) {
                    "WRONG-pull"
                } else if rec["undo"]["ok"] != true {
                    "WRONG-undo"
                } else if rec["reopen"]["ok"] != true {
                    "WRONG-reopen"
                } else {
                    "right"
                }
            }
        };
        rec["verdict"] = json!(verdict);
        rec
    }

    /// Join Bodies straight away, and after Fit Bodies: one body, its volume, a tet mesh with no
    /// crack, undo and reopen.
    fn join_bodies(p: &Part, base: &Session, dir: &std::path::Path, size: f64, bodies: &[String]) -> Vec<Value> {
        let mut recs = Vec::new();
        for fit in [false, true] {
            let mut s = base.clone();
            let mut rec = json!({"part": p.name, "family": p.family, "tool": if fit { "fit+join" } else { "join" }, "meet": format!("{:?}", p.meet)});
            if fit {
                let before = s.model.clone();
                match s.execute("geometry.bodies.fit", &json!({"all": true})) {
                    Err(e) => {
                        rec["fit_error"] = json!(e.to_string());
                    }
                    Ok(v) => {
                        rec["fit"] = json!({"applied": v["applied"], "volume": v["volume"], "gaps": v["gaps"], "overlap": v["overlap"], "said": words(&v), "refused": v["refused"]});
                        if s.model == before {
                            rec["fit_noop"] = json!(true);
                        } else {
                            rec["fit_undo"] = undo_check(&mut s, &before, bodies);
                        }
                    }
                }
            }
            let before = s.model.clone();
            let bodies_now = body_names(&s);
            let reply = s.execute("geometry.bodies.join", &json!({"bodies": bodies_now}));
            let verdict = match reply {
                Err(e) => {
                    let text = e.to_string();
                    rec["error"] = json!(text);
                    // A gap left open must be refused, with the way out named.
                    if p.meet == Meet::Gap && !fit {
                        if text.to_lowercase().contains("fit") || text.to_lowercase().contains("touch") { "refused-right" } else { "refused-unclear" }
                    } else {
                        "WRONG-refused"
                    }
                }
                Ok(v) => {
                    rec["said"] = json!(words(&v));
                    rec["volume_reply"] = v["volume"].clone();
                    let after = body_names(&s);
                    rec["bodies_after"] = json!(after);
                    // The exact volume of the union: an overlap counts once; a gap a fit closed adds its slab.
                    let contact = p.contact;
                    let expected = match (p.meet, fit) {
                        (Meet::Overlap, _) => p.volume - 0.05 * contact,
                        (Meet::Gap, true) => p.volume + 0.02 * contact,
                        _ => p.volume,
                    };
                    let joined_volume = v["volume"]["after"].as_f64().unwrap_or(f64::NAN);
                    rec["volume_expected"] = json!(expected);
                    rec["volume_err"] = json!(rel(joined_volume, expected));
                    let mut t = s.clone();
                    let meshed = t.execute("mesh.tet.generate", &json!({"size": size, "order": "linear"}));
                    let (vol, invalid, cracks) = match &meshed {
                        Ok(_) => mesh_state(&t),
                        Err(e) => {
                            rec["mesh_error"] = json!(e.to_string());
                            (f64::NAN, 0, 0)
                        }
                    };
                    rec["mesh_volume_err"] = json!(rel(vol, expected));
                    rec["invalid"] = json!(invalid);
                    rec["cracks"] = json!(cracks);
                    rec["undo"] = undo_check(&mut s, &before, &bodies_now);
                    rec["reopen"] = reopen_check(&mut s, dir, &format!("{}-join{}", p.name, u8::from(fit)));
                    if p.meet == Meet::Gap && !fit {
                        "WRONG-joined-a-gap"
                    } else if after.len() != 1 {
                        "WRONG-not-one-body"
                    } else if !rel(joined_volume, expected).is_finite() || rel(joined_volume, expected).abs() > 1e-4 {
                        "WRONG-volume"
                    } else if meshed.is_err() {
                        "WRONG-no-mesh"
                    } else if invalid > 0 || cracks > 0 || rel(vol, expected).abs() > 0.005 {
                        "WRONG-mesh"
                    } else if rec["undo"]["ok"] != true || rec.get("fit_undo").is_some_and(|u| u["ok"] != true) {
                        "WRONG-undo"
                    } else if rec["reopen"]["ok"] != true {
                        "WRONG-reopen"
                    } else {
                        "right"
                    }
                }
            };
            rec["verdict"] = json!(verdict);
            recs.push(rec);
        }
        recs
    }

    /// Select Similar Faces where the count is known: each hole of a plate (its n holes), each
    /// rib's top (its n ribs), each rounded edge (its 4 fillets), a block's top (1).
    fn similar(p: &Part, base: &Session, _r: &mut Rng) -> Option<Value> {
        use fieldcraft_geometry::FaceSurface;
        let s0 = base.clone();
        let body = s0.design.as_ref()?.body(body_names(&s0).first()?)?;
        let surfaces = body.face_surfaces().ok()?;
        let faces = body.faces();
        let top = faces.iter().zip(&surfaces).filter_map(|(f, x)| match x {
            Some(FaceSurface::Plane { normal, point }) if normal[2] > 0.9 => Some((f.name.clone(), point[2])),
            _ => None,
        });
        let (face, expected, kind): (String, Vec<u64>, &str) = match p.family {
            "plate-holes" | "rounded" | "shaft" => {
                let (f, radius) = faces.iter().zip(&surfaces).find_map(|(f, x)| match x {
                    Some(FaceSurface::Cylinder { radius, .. }) => Some((f.name.clone(), *radius)),
                    _ => None,
                })?;
                // How many cylinders of that radius the part has.
                let same = surfaces.iter().filter(|x| matches!(x, Some(FaceSurface::Cylinder { radius: r, .. }) if (r - radius).abs() < 1e-6)).count()
                    as u64;
                (f, vec![same], "cylinder")
            }
            "ribs" => {
                let (f, _) = top.fold(None::<(String, f64)>, |m, (f, z)| if m.as_ref().is_none_or(|m| z > m.1) { Some((f, z)) } else { m })?;
                let ribs = s0.design.as_ref()?.body("P")?.faces().len();
                let _ = ribs;
                // Every rib's top lies on one plane facing up.
                let n = p.script.len().saturating_sub(1) as u64;
                (f, vec![n], "rib tops")
            }
            "block" | "pocket" | "thin-box" => {
                let (f, _) = top.fold(None::<(String, f64)>, |m, (f, z)| if m.as_ref().is_none_or(|m| z > m.1) { Some((f, z)) } else { m })?;
                (f, vec![1], "top")
            }
            _ => return None,
        };
        let mut s = s0.clone();
        let mut rec = json!({"part": p.name, "family": p.family, "tool": "similar", "kind": kind, "face": face, "expected": expected});
        let verdict = match s.execute("geometry.faces.similar", &json!({"body": body_names(&s0).first()?, "face": face, "set": "sim"})) {
            Err(e) => {
                rec["error"] = json!(e.to_string());
                "WRONG-refused"
            }
            Ok(v) => {
                let count = v["count"].as_u64().unwrap_or(0);
                rec["count"] = json!(count);
                rec["said"] = json!(words(&v));
                let in_set = s.model.set("sim").map(|x| x.geometry.len() as u64).unwrap_or(0);
                rec["in_set"] = json!(in_set);
                if expected.contains(&count) && in_set == count { "right" } else { "WRONG-count" }
            }
        };
        rec["verdict"] = json!(verdict);
        Some(rec)
    }

    /// Refine Here on a pulled tet10 mesh: the mesh still the part's, the solve done, the pull
    /// unchanged within the mesh's error (exact for a block), one undo step back.
    fn refine(p: &Part, base: &Session, dir: &std::path::Path, size: f64, bodies: &[String]) -> Value {
        let mut s = base.clone();
        let mut rec = json!({"part": p.name, "family": p.family, "tool": "refine-here", "size": size});
        let axis = if p.family == "shaft" { 2 } else { 0 };
        let pulled = s
            .execute("mesh.tet.generate", &json!({"size": size, "order": "quadratic"}))
            .map_err(|e| e.to_string())
            .and_then(|_| pull_geometry(&mut s, axis));
        let Ok(u0) = pulled else {
            rec["verdict"] = json!("setup-failed");
            rec["error"] = json!(pulled.err());
            return rec;
        };
        rec["u_before"] = json!(u0);
        let before = s.model.clone();
        let elements = s.model.elements().len();
        let verdict = match s.execute("mesh.refine.here", &json!({})) {
            Err(e) => {
                rec["error"] = json!(e.to_string());
                "refused"
            }
            Ok(v) => {
                rec["reply"] = json!({"before": v["before"], "after": v["after"], "change": v["change"], "local_size": v["local_size"], "solve_refused": v["solve_refused"]});
                rec["said"] = json!(words(&v));
                rec["elements"] = json!([elements, s.model.elements().len()]);
                let (vol, invalid, cracks) = mesh_state(&s);
                rec["volume_err"] = json!(rel(vol, p.volume));
                rec["cracks"] = json!(cracks);
                rec["kinds"] = json!(s.model.elements().values().map(|e| e.kind.name()).collect::<std::collections::BTreeSet<_>>());
                let mut q = s.clone();
                rec["quality"] = q.execute("mesh.quality", &json!({})).map(|v| v["metrics"]["scaled_jacobian"].clone()).unwrap_or(Value::Null);
                rec["loads_after"] = json!(s.model.loads().len());
                rec["refine_reply"] = json!({"size": v["size"], "elements": v["elements"], "radius": v["radius"], "at": v["at"]});
                let u1 = tip_mean_area(&mut s, axis);
                rec["u_after"] = json!(u1.as_ref().ok());
                let hand: Option<f64> = None;
                rec["undo"] = undo_check(&mut s, &before, bodies);
                rec["reopen"] = reopen_check(&mut s, dir, &format!("{}-refine", p.name));
                let tol = if p.curved { 0.03 } else { 0.005 };
                match u1 {
                    Err(_) => "WRONG-no-solve",
                    Ok(_) if s.model.elements().len() <= elements => "WRONG-not-refined",
                    Ok(_) if invalid > 0 || rel(vol, p.volume).abs() > tol => "WRONG-mesh",
                    Ok(u) if hand.is_some_and(|h| rel(u, h).abs() > 0.01) => "WRONG-pull",
                    // A pull that moved: right when it moved towards a fine mesh's.
                    Ok(u) if rel(u, u0).abs() > 0.02 => {
                        let mut f = base.clone();
                        let fine = (p.small / 2.0).max(p.volume.cbrt() / 30.0);
                        match f
                            .execute("mesh.tet.generate", &json!({"size": fine, "order": "quadratic"}))
                            .map_err(|e| e.to_string())
                            .and_then(|_| pull_geometry(&mut f, axis))
                        {
                            Ok(uf) => {
                                rec["u_fine"] = json!(uf);
                                if (u - uf).abs() <= (u0 - uf).abs() { "right" } else { "WRONG-pull-moved-away" }
                            }
                            Err(e) => {
                                rec["fine_error"] = json!(e);
                                "unsure-pull-moved"
                            }
                        }
                    }
                    Ok(_) if rec["undo"]["ok"] != true => "WRONG-undo",
                    Ok(_) if rec["reopen"]["ok"] != true => "WRONG-reopen",
                    Ok(_) => "right",
                }
            }
        };
        rec["verdict"] = json!(verdict);
        rec
    }

    /// Beam Line with its supports, on random beams and frames, against the hand values:
    /// simply supported with a point load (pinned + roller, twist held), a cantilever with an end
    /// load, a two-span continuous beam (its middle reaction 11/8 of half… see below).
    #[test]
    #[ignore = "fork-only study: Beam Line and support presets against hand values"]
    fn proto_beams() {
        let n: usize = env("FC_FUZZ_N", 60);
        let mut out = out_file("proto_beams.jsonl");
        let mut r = Rng(0x2545_F491_4F6C_DD1D ^ env::<u64>("FC_FUZZ_SEED", 1));
        let mut tally: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
        let dir = crate::tests::TempDir::new();
        for i in 0..n {
            if shard_skip(i) {
                continue;
            }
            let kind = ["simple", "cantilever", "two-span", "inclined", "portal", "spin"][i % 6];
            // Spans in metres (SI model), rectangular profiles slender enough that shear adds under 0.5 %.
            let length = r.range(2.0, 12.0);
            let h = (length / r.range(20.0, 40.0) * 1000.0).round() / 1000.0;
            let w = (h * r.range(0.3, 1.0) * 1000.0).round().max(5.0) / 1000.0;
            let divisions = r.int(4, 24);
            let load = r.range(1.0, 50.0) * 1000.0;
            let (e_mod, nu) = (2.1e11, 0.3);
            let inertia = w * h * h * h / 12.0;
            let g = e_mod / (2.0 * (1.0 + nu));
            // Cowper's shear factor for a rectangle, as the beam element takes it.
            let shear_area = 10.0 * (1.0 + nu) / (12.0 + 11.0 * nu) * w * h;
            let mut s = Session::default();
            let mut rec = json!({"case": format!("{kind}-{i}"), "tool": "beam-line", "kind": kind, "length": length, "h": h, "w": w, "divisions": divisions, "load": load});
            // The points, the loaded point's index, and the direction along the line.
            let (points, loaded, dir_vec): (Vec<[f64; 3]>, usize, [f64; 3]) = match kind {
                "simple" | "cantilever" => {
                    let a = (length * r.range(0.2, 0.8) * 2.0).round() / 2.0;
                    let a = a.clamp(0.5, length - 0.5);
                    if kind == "simple" {
                        (vec![[0.0, 0.0, 0.0], [a, 0.0, 0.0], [length, 0.0, 0.0]], 1, [1.0, 0.0, 0.0])
                    } else {
                        (vec![[0.0, 0.0, 0.0], [length, 0.0, 0.0]], 1, [1.0, 0.0, 0.0])
                    }
                }
                // A portal frame on two pins: columns of height `length / 2`, the beam `length` long.
                "portal" => (vec![[0.0, 0.0, 0.0], [0.0, 0.0, length / 2.0], [length, 0.0, length / 2.0], [length, 0.0, 0.0]], 1, [1.0, 0.0, 0.0]),
                "spin" => (vec![[0.0, 0.0, 0.0], [length / 2.0, 0.0, 0.0], [length, 0.0, 0.0]], 1, [1.0, 0.0, 0.0]),
                "two-span" => (
                    vec![[0.0, 0.0, 0.0], [length / 2.0, 0.0, 0.0], [length, 0.0, 0.0], [1.5 * length, 0.0, 0.0], [2.0 * length, 0.0, 0.0]],
                    1,
                    [1.0, 0.0, 0.0],
                ),
                // A simply supported beam in plan at an angle, loaded at mid-span.
                _ => {
                    let t = r.range(10.0, 80.0).to_radians();
                    let d = [t.cos(), t.sin(), 0.0];
                    (vec![[0.0, 0.0, 0.0], [d[0] * length / 2.0, d[1] * length / 2.0, 0.0], [d[0] * length, d[1] * length, 0.0]], 1, d)
                }
            };
            let before_line = s.model.clone();
            let height = if kind == "portal" { json!("in_plane") } else { json!("up") };
            let line =
                s.execute("mesh.member.line", &json!({"points": points, "divisions": divisions, "kind": "beam2", "name": "L", "height": height}));
            if let Err(e) = line {
                rec["error"] = json!(e.to_string());
                rec["verdict"] = json!("WRONG-line-refused");
                *tally.entry("beam-line WRONG-line-refused".into()).or_default() += 1;
                writeln!(out, "{rec}").unwrap();
                continue;
            }
            rec["line_undo"] = undo_check(&mut s, &before_line, &[]);
            let roll_along = "x";
            let last = points.len();
            let mut supports: Vec<(String, Value)> = Vec::new();
            match kind {
                "cantilever" => supports.push(("c".into(), json!({"name": "c", "type": "fixed", "target": {"set": "L-p1"}}))),
                "portal" => {
                    supports.push(("p".into(), json!({"name": "p", "type": "pinned", "target": {"set": "L-p1"}, "twist": "x"})));
                    supports.push(("q".into(), json!({"name": "q", "type": "pinned", "target": {"set": "L-p4"}})));
                }
                // No twist held anywhere: the beam can spin about its own axis.
                "spin" => {
                    supports.push(("p".into(), json!({"name": "p", "type": "pinned", "target": {"set": "L-p1"}})));
                    supports.push(("r".into(), json!({"name": "r", "type": "roller", "target": {"set": "L-p3"}, "rolls_along": "x"})));
                }
                "two-span" => {
                    supports.push(("p".into(), json!({"name": "p", "type": "pinned", "target": {"set": "L-p1"}, "twist": "x"})));
                    supports.push(("r1".into(), json!({"name": "r1", "type": "roller", "target": {"set": "L-p3"}, "rolls_along": "x"})));
                    supports
                        .push(("r2".into(), json!({"name": "r2", "type": "roller", "target": {"set": format!("L-p{last}")}, "rolls_along": "x"})));
                }
                _ => {
                    let twist = "x";
                    supports.push(("p".into(), json!({"name": "p", "type": "pinned", "target": {"set": "L-p1"}, "twist": twist})));
                    // The inclined beam's far end: a roller along X would hold a beam at an angle
                    // partly along its axis, which still leaves it determinate in bending (it holds Y, Z).
                    supports.push((
                        "r".into(),
                        json!({"name": "r", "type": "roller", "target": {"set": format!("L-p{last}")}, "rolls_along": roll_along}),
                    ));
                }
            }
            let _ = dir_vec;
            let mut cmds = vec![
                ("model.material.create", json!({"name": "Steel", "elastic": {"type": "isotropic", "young": e_mod, "poisson": nu}})),
                (
                    "model.section.create",
                    json!({"name": "S", "set": "L", "material": "Steel", "kind": {"type": "beam", "profile": {"type": "rectangle", "width": w, "height": h}, "orientation": [0, 1, 0]}}),
                ),
            ];
            for (_, bc) in &supports {
                cmds.push(("model.boundary_condition.create", bc.clone()));
            }
            let loaded_set = format!("L-p{}", loaded + 1);
            let load_at = if kind == "cantilever" { "L-p2".to_string() } else { loaded_set };
            if kind == "portal" {
                // Sideways at both knees, half each (antisymmetric: each column takes half).
                cmds.push(("model.load.create", json!({"name": "P", "type": "force", "target": {"set": "L-p2"}, "vector": [load / 2.0, 0, 0]})));
                cmds.push(("model.load.create", json!({"name": "P2", "type": "force", "target": {"set": "L-p3"}, "vector": [load / 2.0, 0, 0]})));
            } else {
                cmds.push(("model.load.create", json!({"name": "P", "type": "force", "target": {"set": load_at}, "vector": [0, 0, -load]})));
            }
            let names: Vec<String> = supports.iter().map(|(n, _)| n.clone()).collect();
            let loads = if kind == "portal" { json!(["P", "P2"]) } else { json!(["P"]) };
            cmds.push(("model.step.create", json!({"name": "s", "procedure": {"type": "static"}, "boundary_conditions": names, "loads": loads})));
            let mut failed = None;
            for (c, prm) in cmds {
                if let Err(e) = s.execute(c, &prm) {
                    failed = Some(format!("{c}: {e}"));
                    break;
                }
            }
            let check = s.execute("model.check", &json!({})).unwrap_or(Value::Null);
            let spin = check["diagnostics"].as_array().is_some_and(|a| a.iter().any(|d| d["message"].as_str().is_some_and(|m| m.contains("spin"))));
            rec["spin_warned"] = json!(spin);
            let solved = failed.map_or_else(|| s.execute("solve.static", &json!({"step": "s"})).map(|_| ()).map_err(|e| e.to_string()), Err);
            let verdict = match solved {
                // A beam free to spin: named before the solve, and the solve's refusal says why.
                Err(e) if kind == "spin" => {
                    let said = e.contains("likely cause");
                    rec["error"] = json!(e);
                    if spin && said { "right" } else { "WRONG-spin-unsaid" }
                }
                Ok(()) if kind == "spin" => "WRONG-spin-solved",
                Err(e) => {
                    rec["error"] = json!(e);
                    "WRONG-refused"
                }
                Ok(()) => {
                    let probe = s.execute("solve.probe", &json!({"step": "s", "set": load_at_name(kind, loaded)})).unwrap_or(Value::Null);
                    let component = if kind == "portal" { 0 } else { 2 };
                    let uz = probe["nodes"][0]["displacement"][component].as_f64().unwrap_or(f64::NAN);
                    let uz = if kind == "portal" { -uz } else { uz };
                    // Hand values, bending plus shear (Timoshenko), at the loaded point.
                    let (hand, what) = match kind {
                        "cantilever" => (load * length.powi(3) / (3.0 * e_mod * inertia) + load * length / (g * shear_area), "P L³/3EI + P L/GAs"),
                        // Timoshenko & Young, Theory of Structures, ch. 9 (as the preset's own test).
                        "portal" => {
                            let (hc, l, a) = (length / 2.0, length, w * h);
                            (
                                load * hc * hc / 12.0 * (l / (e_mod * inertia) + 2.0 * hc / (e_mod * inertia))
                                    + load * hc / (2.0 * g * shear_area)
                                    + load * hc * hc / (l * g * shear_area)
                                    + 2.0 * load * hc.powi(3) / (l * l * e_mod * a),
                                "portal sway by virtual work",
                            )
                        }
                        "two-span" => {
                            // Two equal spans l, P at the middle of the first. Bending (three-moment
                            // equation, M_B = -3 P l / 32): 23 P l³ / (1536 E I). Shear (unit load at
                            // the same point): shears 13/32 and -19/32 over the half spans, -3/32 over
                            // the second span, so (169/2 + 361/2 + 9) / 1024 · P l / (G As).
                            let l = length;
                            (
                                23.0 * load * l.powi(3) / (1536.0 * e_mod * inertia) + 548.0 / 2048.0 * load * l / (g * shear_area),
                                "23 P l³/1536EI + 548/2048 P l/GAs",
                            )
                        }
                        _ => {
                            let a = if kind == "inclined" { length / 2.0 } else { points[1][0] };
                            let bb = length - a;
                            (
                                load * a * a * bb * bb / (3.0 * e_mod * inertia * length) + load * a * bb / (g * shear_area * length),
                                "P a² b²/3EIL + P a b/GAsL",
                            )
                        }
                    };
                    rec["uz"] = json!(uz);
                    rec["hand"] = json!(-hand);
                    rec["formula"] = json!(what);
                    rec["err"] = json!(rel(-uz, hand));
                    // Reactions balance the load.
                    rec["reopen"] = reopen_check(&mut s, dir.path(), &format!("beam-{i}"));
                    if !rel(-uz, hand).is_finite() || rel(-uz, hand).abs() > 0.005 {
                        "WRONG-deflection"
                    } else if spin {
                        "WRONG-spin-warning"
                    } else if rec["line_undo"]["ok"] != true {
                        "WRONG-undo"
                    } else if rec["reopen"]["ok"] != true {
                        "WRONG-reopen"
                    } else {
                        "right"
                    }
                }
            };
            rec["verdict"] = json!(verdict);
            *tally.entry(format!("beam-line {verdict}")).or_default() += 1;
            writeln!(out, "{rec}").unwrap();
            out.flush().unwrap();
        }
        for (k, v) in &tally {
            eprintln!("TALLY {k}: {v}");
        }
    }

    fn load_at_name(kind: &str, loaded: usize) -> String {
        if kind == "cantilever" || kind == "portal" { "L-p2".into() } else { format!("L-p{}", loaded + 1) }
    }

    /// A thin part for Midsurface: its script, the walls' thicknesses, the midsurface area (mm²)
    /// it should give, and whether it has holes.
    struct Thin {
        name: String,
        family: &'static str,
        script: Vec<Value>,
        thicknesses: Vec<f64>,
        mid_area: f64,
        holes: usize,
        /// The solid's volume (mm³), to check the solid mesh it is compared with.
        volume: f64,
    }

    fn cyl_x(base: [f64; 3], r: f64, h: f64, op: &str, target: &str) -> Value {
        json!({"command": "solid.cylinder", "params": {"base": base, "axis": "X", "radius": r, "height": h, "operation": op, "targets": [target]}})
    }
    fn cyl_z(base: [f64; 3], r: f64, h: f64, op: &str, target: &str) -> Value {
        json!({"command": "solid.cylinder", "params": {"base": base, "axis": "Z", "radius": r, "height": h, "operation": op, "targets": [target]}})
    }

    fn thin(i: usize, r: &mut Rng) -> Thin {
        let families = ["folded", "ribbed", "stepped", "curved", "holed"];
        let family = families[i % families.len()];
        let name = format!("{family}-{i}");
        let (l, w) = (r.range(80.0, 200.0), r.range(40.0, 100.0));
        let t = r.range(1.5, 5.0);
        match family {
            // A channel: a plate with a wall standing at each edge, both t thick (symmetric about
            // y = w/2, so a load down through the middle bends it without twisting it).
            "folded" => {
                let hgt = r.range(20.0, 60.0);
                let script =
                    vec![b([0.0, 0.0, 0.0], l, w, t, "P"), join_box([0.0, w - t, t], l, t, hgt, "P"), join_box([0.0, 0.0, t], l, t, hgt, "P")];
                // Midsurfaces meet at the walls' mid-lines: base (w - t) × l, walls (hgt + t/2) × l.
                let mid = l * (w - t) + 2.0 * l * (hgt + t / 2.0);
                Thin { name, family, script, thicknesses: vec![t], mid_area: mid, holes: 0, volume: l * w * t + 2.0 * l * t * hgt }
            }
            "ribbed" => {
                let n = r.int(1, 3);
                let (rt, rh) = (r.range(1.5, t), r.range(8.0, 25.0));
                let mut script = vec![b([0.0, 0.0, 0.0], l, w, t, "P")];
                let mut mid = l * w;
                for k in 0..n {
                    let y = w * (k as f64 + 1.0) / (n as f64 + 1.0) - rt / 2.0;
                    script.push(join_box([0.0, y, t], l, rt, rh, "P"));
                    mid += l * (rh + t / 2.0);
                }
                let mut th = vec![t, rt];
                th.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
                Thin { name, family, script, thicknesses: th, mid_area: mid, holes: 0, volume: l * w * t + n as f64 * l * rt * rh }
            }
            // A plate thicker over its second half, flush underneath.
            "stepped" => {
                let t2 = (t + r.range(1.0, 4.0)).min(9.0);
                let script = vec![b([0.0, 0.0, 0.0], l / 2.0, w, t, "P"), join_box([l / 2.0, 0.0, 0.0], l / 2.0, w, t2, "P")];
                Thin { name, family, script, thicknesses: vec![t, t2], mid_area: l * w, holes: 0, volume: l / 2.0 * w * (t + t2) }
            }
            // Half a tube, along X, with a round hole through its crown.
            "curved" => {
                let ro = r.range(20.0, 60.0);
                let ri = ro - t;
                let hole = r.range(3.0, (ro / 4.0).min(l / 8.0));
                let script = vec![
                    json!({"command": "solid.cylinder", "params": {"base": [0, 0, 0], "axis": "X", "radius": ro, "height": l, "body_name": "P", "operation": "new"}}),
                    cyl_x([-1.0, 0.0, 0.0], ri, l + 2.0, "cut", "P"),
                    cut_box([-1.0, -ro - 1.0, -ro - 1.0], l + 2.0, 2.0 * ro + 2.0, ro + 1.0, "P"),
                    cyl_z([l / 2.0, 0.0, 0.0], hole, ro + 5.0, "cut", "P"),
                ];
                let rm = (ro + ri) / 2.0;
                // The hole on the mid-surface: a cylinder's cut of the tube, about π hole² for a small hole.
                let mid = PI * rm * l - PI * hole * hole;
                Thin { name, family, script, thicknesses: vec![t], mid_area: mid, holes: 1, volume: PI / 2.0 * (ro * ro - ri * ri) * l - 0.0 }
            }
            // A channel with holes down the middle of its base.
            _ => {
                let n = r.int(1, 4);
                let rad = r.range(3.0, (w / 6.0).max(3.5)).min(l / (n as f64 + 1.0) / 2.0 - 2.0);
                let hgt = r.range(15.0, 40.0);
                let mut script =
                    vec![b([0.0, 0.0, 0.0], l, w, t, "P"), join_box([0.0, w - t, t], l, t, hgt, "P"), join_box([0.0, 0.0, t], l, t, hgt, "P")];
                for k in 0..n {
                    let x = l * (k as f64 + 1.0) / (n as f64 + 1.0);
                    script.push(cyl_z([x, w / 2.0, -1.0], rad, t + 2.0, "cut", "P"));
                }
                let holes = n as f64 * PI * rad * rad;
                let mid = l * (w - t) + 2.0 * l * (hgt + t / 2.0) - holes;
                Thin { name, family, script, thicknesses: vec![t], mid_area: mid, holes: n, volume: l * w * t + 2.0 * l * t * hgt - holes * t }
            }
        }
    }

    /// The area (mm²) of the shell elements of the model.
    fn shell_area(m: &fieldcraft_model::Model) -> f64 {
        m.elements()
            .values()
            .filter(|e| matches!(e.kind.name(), "tri3" | "quad4" | "tri6" | "quad8"))
            .filter_map(|e| {
                let x: Vec<[f64; 3]> = e.nodes.iter().filter_map(|n| m.node(*n).map(|p| p.xyz.map(|c| c * 1000.0))).collect();
                fieldcraft_fem::mortar::face_area_vector(&x).map(|a| (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt())
            })
            .sum()
    }

    /// Bend a meshed thin part as a cantilever under its own weight: held at x = min (every node
    /// there, every freedom it has). The mean movement of the nodes at x = max (mm).
    fn bend(s: &mut Session, shell: bool) -> Result<f64, String> {
        let pts: Vec<[f64; 3]> = s.model.nodes().values().map(|n| n.xyz.map(|v| v * 1000.0)).collect();
        let hi = pts.iter().map(|q| q[0]).fold(f64::MIN, f64::max);
        let lo = pts.iter().map(|q| q[0]).fold(f64::MAX, f64::min);
        let eps = 1e-3;
        let held = nodes_where(&s.model, |q| (q[0] - lo).abs() < eps);
        let tip = nodes_where(&s.model, |q| (q[0] - hi).abs() < eps);
        let mut c = vec![
            ("model.material.create", json!({"name": "S", "density": 7.85e-9, "elastic": {"type": "isotropic", "young": YOUNG, "poisson": 0.3}})),
            ("model.set.create", json!({"name": "held", "nodes": held})),
            ("model.set.create", json!({"name": "tip", "nodes": tip})),
            ("model.boundary_condition.create", json!({"name": "h", "type": "fixed", "target": {"set": "held"}})),
            // Self-weight, a thousand g: the same load on any mesh, spread as the material is.
            ("model.load.create", json!({"name": "P", "type": "gravity", "acceleration": [0, 0, -9.81e6]})),
            ("model.step.create", json!({"name": "s", "procedure": {"type": "static"}, "boundary_conditions": ["h"], "loads": ["P"]})),
        ];
        if !shell {
            let all: Vec<Value> = body_names(s).iter().map(|b| json!({"body": b})).collect();
            c.insert(1, ("model.set.create", json!({"name": "all", "geometry": all})));
            c.insert(2, ("model.section.create", json!({"name": "sec", "set": "all", "material": "S", "kind": {"type": "solid"}})));
        }
        let factor: u64 = env("FC_FACTOR", 0);
        c.push(("solve.static", if factor > 0 { json!({"step": "s", "max_factor_entries": factor}) } else { json!({"step": "s"}) }));
        for (cmd, prm) in c {
            // The shell's sections come from Midsurface Sections, which needs the material first.
            if shell && cmd == "model.set.create" && prm["name"] == "held" {
                s.execute("model.section.midsurface", &json!({})).map_err(|e| format!("model.section.midsurface: {e}"))?;
            }
            s.execute(cmd, &prm).map_err(|e| format!("{cmd}: {e}"))?;
        }
        tip_mean(s, 2)
    }

    /// Thin parts through Midsurface: every wall and hole kept, each thickness measured, and the
    /// shell as stiff as a fine solid mesh in bending.
    #[test]
    #[ignore = "fork-only study: Midsurface on random thin parts"]
    fn proto_midsurface() {
        let n: usize = env("FC_FUZZ_N", 25);
        let only: Option<String> = std::env::var("FC_FUZZ_ONLY").ok();
        let mut out = out_file("proto_midsurface.jsonl");
        let mut r = Rng(0x94D0_49BB_1331_11EB ^ env::<u64>("FC_FUZZ_SEED", 1));
        let mut tally: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
        for i in 0..n {
            let p = thin(i, &mut r);
            if only.as_deref().is_some_and(|o| !p.name.contains(o)) || shard_skip(i) {
                continue;
            }
            let mut rec = json!({"part": p.name, "family": p.family, "tool": "midsurface", "thicknesses": p.thicknesses, "mid_area_exact": p.mid_area, "holes": p.holes});
            let verdict = (|| -> Result<&'static str, String> {
                let (dir, base) = open(&p.script)?;
                let tmin = p.thicknesses.iter().copied().fold(f64::MAX, f64::min);
                let shell_factor: f64 = env("FC_SHELL_SIZE", 3.0);
                let solid_factor: f64 = env("FC_SOLID_SIZE", 1.2);
                let shell_kind: String = env("FC_SHELL_KIND", "quad4".to_string());
                let size = (tmin * shell_factor).max(2.0);
                rec["shell"] = json!({"kind": shell_kind, "size": size, "solid_size": (tmin * solid_factor).max(1.0)});
                // The solid, in tet10 at about the wall thickness, bent.
                let mut solid = base.clone();
                // FC_SOLID_MESH=hex: hex20 by Auto Hex, two layers through each wall, instead of tet10.
                let solid_mesh: String = env("FC_SOLID_MESH", "tet".to_string());
                if solid_mesh == "hex" {
                    solid
                        .execute("mesh.hex.auto", &json!({"size": (tmin * solid_factor).max(1.0), "order": 2, "layers": 2}))
                        .map_err(|e| format!("solid mesh: {e}"))?;
                } else {
                    solid
                        .execute("mesh.tet.generate", &json!({"size": (tmin * solid_factor).max(1.0), "order": "quadratic"}))
                        .map_err(|e| format!("solid mesh: {e}"))?;
                }
                rec["solid_kinds"] = json!(solid.model.elements().values().map(|e| e.kind.name()).collect::<std::collections::BTreeSet<_>>());
                let (vol, _, _) = mesh_state(&solid);
                rec["solid_volume_err"] = json!(rel(vol, p.volume));
                let u_solid = bend(&mut solid, false).map_err(|e| format!("solid: {e}"))?;
                rec["u_solid"] = json!(u_solid);
                // The midsurface, proposed and built.
                let mut s = base.clone();
                let propose = s.execute("geometry.midsurface.propose", &json!({"body": "P"})).map_err(|e| format!("propose: {e}"))?;
                rec["walls"] = json!(
                    propose["walls"]
                        .as_array()
                        .map(|a| a.iter().map(|w| json!({"t": w["thickness"], "clear": w["clear"], "notes": w["notes"]})).collect::<Vec<_>>())
                );
                rec["uncovered"] = json!(propose["uncovered"].as_array().map(|a| a.iter().map(|u| u["reason"].clone()).collect::<Vec<_>>()));
                let before = s.model.clone();
                let bodies = body_names(&s);
                let mid = s.execute("geometry.midsurface", &json!({"name": "Mid", "body": "P"}));
                let mid = match mid {
                    Err(e) => {
                        rec["error"] = json!(e.to_string());
                        return Ok("refused");
                    }
                    Ok(v) => v,
                };
                rec["said"] = json!(words(&mid));
                rec["undo"] = undo_check(&mut s, &before, &bodies);
                let meshed = s.execute("mesh.shell", &json!({"size": size, "kind": shell_kind}));
                if let Err(e) = meshed {
                    rec["error"] = json!(format!("shell mesh: {e}"));
                    return Ok("WRONG-no-shell-mesh");
                }
                let area = shell_area(&s.model);
                rec["mid_area"] = json!(area);
                rec["mid_area_err"] = json!(rel(area, p.mid_area));
                let u = bend(&mut s, true);
                let sections = s.model.sections().values().filter_map(|x| serde_json::to_value(x).ok()).collect::<Vec<_>>();
                let th: Vec<f64> = sections.iter().filter_map(|x| x["kind"]["thickness"].as_f64()).map(|t| t * 1000.0).collect();
                rec["section_thicknesses"] = json!(th);
                rec["reopen"] = reopen_check(&mut s, dir.path(), &format!("{}-mid", p.name));
                let u = match u {
                    Err(e) => {
                        rec["error"] = json!(format!("shell solve: {e}"));
                        return Ok("WRONG-shell-solve");
                    }
                    Ok(u) => u,
                };
                rec["u_shell"] = json!(u);
                rec["stiffness_err"] = json!(rel(u, u_solid));
                let thick_ok = p.thicknesses.iter().all(|t| th.iter().any(|x| (x - t).abs() < 0.01 * t + 1e-6));
                Ok(if rel(area, p.mid_area).abs() > 0.03 {
                    "WRONG-area"
                } else if !thick_ok {
                    "WRONG-thickness"
                } else if rel(u, u_solid).abs() > 0.05 {
                    "WRONG-stiffness"
                } else if rec["undo"]["ok"] != true {
                    "WRONG-undo"
                } else if rec["reopen"]["ok"] != true {
                    "WRONG-reopen"
                } else {
                    "right"
                })
            })();
            let verdict = verdict.unwrap_or_else(|e| {
                rec["setup_error"] = json!(e);
                "setup-failed"
            });
            rec["verdict"] = json!(verdict);
            *tally.entry(format!("midsurface {verdict}")).or_default() += 1;
            writeln!(out, "{rec}").unwrap();
            out.flush().unwrap();
        }
        for (k, v) in &tally {
            eprintln!("TALLY {k}: {v}");
        }
        let _ = box_area(1.0, 1.0, 1.0);
    }
}

#[cfg(test)]
mod rack_probe {
    use serde_json::json;

    /// The rack (`FC_RACK`) through Remove, Fit and Auto Hex as the looks walk does: each body's
    /// element count, worst scaled Jacobian and invalid count, and the signed volume of its
    /// elements (negative: turned inside out).
    #[test]
    #[ignore = "fork-only probe"]
    fn rack_bodies_after_auto_hex() {
        let Ok(path) = std::env::var("FC_RACK") else { return };
        let mut s = crate::Session::default();
        s.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).unwrap();
        s.execute("geometry.open", &json!({"path": path})).unwrap();
        if std::env::var("FC_PROBE_RAW").is_err() {
            s.execute("geometry.body.remove", &json!({"bodies": ["Washer1 copy", "Speck"]})).unwrap();
            let f = s.execute("geometry.bodies.fit", &json!({"all": true})).unwrap();
            eprintln!("FIT {}", f.to_string().chars().take(3000).collect::<String>());
        }
        // FC_PROBE_CELLS: develop's Partitioned Mesh over every body instead of Auto Hex.
        let r = if std::env::var("FC_PROBE_CELLS").is_ok() {
            let r = s.execute("mesh.cells", &json!({"default": "auto", "size": 8, "order": 1})).unwrap();
            json!({"bodies": r["cells"].as_array().unwrap().iter().map(|c| json!({"body": c["body"], "route": c["method"]})).collect::<Vec<_>>()})
        } else {
            s.execute("mesh.hex.auto", &json!({"size": 8, "order": 1})).unwrap()
        };
        for b in r["bodies"].as_array().unwrap() {
            let name = b["body"].as_str().unwrap();
            if !(name.starts_with("Beam") || name == "Column0" || name == "Column1") {
                continue;
            }
            let _ = s.execute("model.set.create", &json!({"name": format!("q-{name}"), "geometry": [{"body": name}]}));
            let q = s.execute("mesh.verify", &json!({"set": format!("q-{name}")})).unwrap_or_default();
            let els = s.model.body_elements(name);
            let mut neg = 0;
            for e in &els {
                let el = s.model.element(*e).unwrap();
                let x: Vec<[f64; 3]> = el.nodes.iter().map(|n| s.model.node(*n).unwrap().xyz).collect();
                if let Ok(v) = fieldcraft_mesh::quality::element_validity(el.kind, &x) {
                    if v.validity != fieldcraft_mesh::quality::Validity::Valid {
                        neg += 1;
                    }
                }
            }
            eprintln!(
                "BODY {name}: route {} elements {} not valid {} verify {}",
                b["route"],
                els.len(),
                neg,
                q.to_string().chars().take(300).collect::<String>()
            );
        }
    }
}

#[cfg(test)]
mod bolt_probe {
    use serde_json::{Value, json};

    fn cyl(base: [f64; 3], r: f64, h: f64, op: &str, target: &str) -> Value {
        if op == "new" {
            json!({"command": "solid.cylinder", "params": {"base": base, "axis": "Z", "radius": r, "height": h, "body_name": target, "operation": "new"}})
        } else {
            json!({"command": "solid.cylinder", "params": {"base": base, "axis": "Z", "radius": r, "height": h, "operation": op, "targets": [target]}})
        }
    }

    /// A base plate, a cover plate on it and a bolt through both (shank touching both holes, head
    /// on the cover), as in the random assemblies; `parts` picks which are there. Partitioned
    /// Mesh, the base's underside held, gravity: the solve's reply or error.
    /// The random assembly's own script (`FC_SCRIPT`), without the bodies named in `drop`.
    fn from_file(drop: &[&str]) -> Vec<Value> {
        let Ok(path) = std::env::var("FC_SCRIPT") else { return Vec::new() };
        let all: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        all.into_iter()
            .filter(|c| {
                let p = &c["params"];
                let name = p["body_name"].as_str().or_else(|| p["targets"][0].as_str()).unwrap_or("");
                // A cut in the base for a dropped bolt stays: the hole is the base's.
                !drop.contains(&name)
            })
            .collect()
    }

    fn run(parts: &str, size: f64, route: &str) -> String {
        let (c, r) = ([47.75, 25.625], 6.0);
        let mut script =
            vec![json!({"command": "solid.box", "params": {"body_name": "Base", "corner": [0, 0, 0], "length": 95, "width": 51, "height": 9.5}})];
        if let Some(drop) = parts.strip_prefix("file-") {
            script = from_file(&drop.split('/').filter(|x| !x.is_empty()).collect::<Vec<_>>());
        }
        if parts.contains("bolt") {
            script.push(cyl([c[0], c[1], -1.0], r, 11.5, "cut", "Base"));
        }
        if parts.contains("cover") {
            let tc: f64 = std::env::var("FC_TC").ok().and_then(|v| v.parse().ok()).unwrap_or(4.0);
            script.push(json!({"command": "solid.box", "params": {"body_name": "Cover", "corner": [27.25, 5.125, 9.5], "length": 41, "width": 41, "height": tc}}));
            if parts.contains("bolt") {
                script.push(cyl([c[0], c[1], 8.5], r, tc + 2.0, "cut", "Cover"));
            }
        }
        if parts.contains("bolt") {
            let tc: f64 = std::env::var("FC_TC").ok().and_then(|v| v.parse().ok()).unwrap_or(4.0);
            let top = if parts.contains("cover") { 9.5 + tc } else { 9.5 };
            script.push(cyl([c[0], c[1], 0.0], r, top, "new", "Bolt"));
            if !parts.contains("nohead") {
                script.push(cyl([c[0], c[1], top], 1.8 * r, 7.5, "join", "Bolt"));
            }
        }
        let (_d, mut s) = super::super::datum::tests::scripted(Value::Array(script));
        s.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).unwrap();
        let meshed = match route {
            "tet" => s.execute("mesh.tet.generate", &json!({"size": size, "order": "linear"})),
            "hex" => s.execute("mesh.hex.auto", &json!({"size": size, "order": 1})),
            _ => s.execute("mesh.cells", &json!({"default": "auto", "size": size, "order": 1})),
        };
        let m = match meshed {
            Ok(m) => m,
            Err(e) => return format!("mesh: {e}"),
        };
        let bodies: Vec<String> = s.design.as_ref().unwrap().bodies.iter().map(|b| b.name.clone()).collect();
        let under: Vec<Value> = {
            let b = s.design.as_ref().unwrap().body("Base").unwrap();
            let surf = b.face_surfaces().unwrap();
            b.faces().iter().zip(surf).filter(|(_, x)| matches!(x, Some(fieldcraft_geometry::FaceSurface::Plane { normal, point }) if normal[2] < -0.9 && point[2].abs() < 1e-6)).map(|(f, _)| json!({"body": "Base", "face": f.name})).collect()
        };
        for (cmd, p) in [
            ("model.material.create", json!({"name": "S", "density": 7.85e-9, "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}})),
            ("model.set.create", json!({"name": "all", "geometry": bodies.iter().map(|b| json!({"body": b})).collect::<Vec<_>>()})),
            ("model.section.create", json!({"name": "sec", "set": "all", "material": "S", "kind": {"type": "solid"}})),
            ("model.set.create", json!({"name": "held", "geometry": under})),
            ("model.boundary_condition.create", json!({"name": "h", "type": "fixed", "target": {"set": "held"}})),
            ("model.load.create", json!({"name": "g", "type": "gravity", "acceleration": [0, 0, -9810]})),
            ("model.step.create", json!({"name": "s", "procedure": {"type": "static"}, "boundary_conditions": ["h"], "loads": ["g"]})),
        ] {
            s.execute(cmd, &p).unwrap();
        }
        // FC_TIES=split|swap|nochain: the Partitioned Mesh's ties replaced by ones made here,
        // one per pair of touching faces (by their geometry), to see which make it singular.
        if let Ok(mode) = std::env::var("FC_TIES") {
            let names: Vec<String> = s.model.ties().keys().cloned().collect();
            for n in names {
                s.execute("interaction.tie.delete", &json!({"name": n})).unwrap();
            }
            let face = |body: &str, want: &dyn Fn(&fieldcraft_geometry::FaceSurface) -> bool| -> Vec<Value> {
                let b = s.design.as_ref().unwrap().body(body).unwrap();
                let surf = b.face_surfaces().unwrap();
                b.faces().iter().zip(surf).filter(|(_, x)| x.as_ref().is_some_and(want)).map(|(f, _)| json!({"body": body, "face": f.name})).collect()
            };
            let (bolt, cover) = if s.design.as_ref().unwrap().body("I2").is_some() { ("I2", "I2c") } else { ("Bolt", "Cover") };
            let plane = |up: bool, z: f64| move |x: &fieldcraft_geometry::FaceSurface| matches!(x, fieldcraft_geometry::FaceSurface::Plane { normal, point } if (if up { normal[2] > 0.9 } else { normal[2] < -0.9 }) && (point[2] - z).abs() < 1e-6);
            let cylinder = |x: &fieldcraft_geometry::FaceSurface| matches!(x, fieldcraft_geometry::FaceSurface::Cylinder { .. });
            let top_of_cover = s.design.as_ref().unwrap().body(cover).unwrap().measure().unwrap().bbox_max[2];
            let sets = [
                ("base_top", face("Base", &plane(true, 9.5))),
                ("base_hole", face("Base", &cylinder)),
                ("cover_bottom", face(cover, &plane(false, 9.5))),
                ("cover_top", face(cover, &plane(true, top_of_cover))),
                ("cover_hole", face(cover, &cylinder)),
                (
                    "shank",
                    face(
                        bolt,
                        &|x: &fieldcraft_geometry::FaceSurface| matches!(x, fieldcraft_geometry::FaceSurface::Cylinder { radius, .. } if *radius < 7.0),
                    ),
                ),
                ("head_bottom", face(bolt, &plane(false, top_of_cover))),
            ];
            for (n, g) in &sets {
                s.execute("model.set.create", &json!({"name": n, "geometry": g})).unwrap();
            }
            let pairs: Vec<(&str, &str)> = match mode.as_str() {
                // As Partitioned Mesh has them: the cover follows the base and the bolt.
                "split" => vec![("cover_bottom", "base_top"), ("shank", "base_hole"), ("cover_top", "head_bottom"), ("cover_hole", "shank")],
                // The bolt follows both plates.
                "swap" => vec![("cover_bottom", "base_top"), ("shank", "base_hole"), ("head_bottom", "cover_top"), ("shank", "cover_hole")],
                // The bolt tied to the cover only.
                _ => vec![("cover_bottom", "base_top"), ("head_bottom", "cover_top"), ("shank", "cover_hole")],
            };
            for (k, (sec, main)) in pairs.iter().enumerate() {
                s.execute("interaction.tie", &json!({"name": format!("t{k}_{sec}_to_{main}"), "main": main, "secondary": sec})).unwrap();
            }
        }
        let ties: Vec<String> = s.model.ties().iter().map(|(n, t)| format!("{n}: {} -> {}", t.secondary, t.main)).collect();
        let joins = m.get("interfaces").or_else(|| m.get("joins")).map(|i| i.to_string().chars().take(900).collect::<String>()).unwrap_or_default();
        match s.execute("solve.static", &json!({"step": "s"})) {
            Ok(_) => format!("SOLVED | ties {ties:?}"),
            Err(e) => {
                let text = e.to_string();
                let node = text.split("singular at node ").nth(1).and_then(|t| t.split_whitespace().next()).and_then(|t| t.parse::<u32>().ok());
                let mut where_ = String::new();
                if let Some(n) = node {
                    let xyz = s.model.node(n).map(|x| x.xyz.map(|v| (v * 1e4).round() / 10.0));
                    let owners: Vec<String> = bodies
                        .iter()
                        .filter(|b| s.model.body_elements(b).iter().any(|el| s.model.element(*el).is_some_and(|x| x.nodes.contains(&n))))
                        .cloned()
                        .collect();
                    let nodes_of = |set: &str| -> std::collections::BTreeSet<u32> {
                        s.model
                            .resolve_set(set)
                            .map(|r| r.nodes.into_iter().chain(r.faces.iter().filter_map(|f| s.model.face_nodes(*f)).flatten()).collect())
                            .unwrap_or_default()
                    };
                    let roles: Vec<String> = s
                        .model
                        .ties()
                        .iter()
                        .flat_map(|(name, t)| {
                            let mut r = Vec::new();
                            if nodes_of(&t.main).contains(&n) {
                                r.push(format!("{name}:main"));
                            }
                            if nodes_of(&t.secondary).contains(&n) {
                                r.push(format!("{name}:secondary"));
                            }
                            r
                        })
                        .collect();
                    let sizes: Vec<String> = s
                        .model
                        .ties()
                        .iter()
                        .map(|(name, t)| format!("{name} main {} secondary {}", nodes_of(&t.main).len(), nodes_of(&t.secondary).len()))
                        .collect();
                    where_ = format!("node {n} at {xyz:?} mm in {owners:?}, roles {roles:?}; {sizes:?}");
                }
                format!("REFUSED {} | {where_} | {joins}", text.chars().take(120).collect::<String>())
            }
        }
    }

    #[test]
    #[ignore = "fork-only probe"]
    fn bolted_plates() {
        let sizes: Vec<f64> = std::env::var("FC_SIZES").ok().map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or(vec![4.38]);
        let route = std::env::var("FC_ROUTE").unwrap_or_else(|_| "cells".into());
        let cases: Vec<String> = match std::env::var("FC_CASES") {
            Ok(v) => v.split(',').map(str::to_string).collect(),
            Err(_) => ["base+bolt", "base+bolt+nohead", "base+cover", "base+cover+bolt", "base+cover+bolt+nohead"].map(str::to_string).to_vec(),
        };
        for parts in cases.iter().map(String::as_str) {
            for size in &sizes {
                println!("PROBE {route} {parts} size {size}: {}", run(parts, *size, &route));
            }
        }
    }
}
