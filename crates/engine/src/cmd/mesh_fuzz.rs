//! Fork-only study (round 64): random parts and small assemblies meshed by every route develop
//! offers, at several sizes. Each result must be right (volume and surface area against the
//! part's own, every body meshed, every element valid, touching bodies joined or named as loose)
//! or refused with a reason. Run it with
//! `FC_FUZZ_N=300 FC_FUZZ_SEED=1 FC_FUZZ_OUT=out.jsonl cargo test -p fieldcraft-engine --lib mesh_fuzz -- --ignored --nocapture`.

#[cfg(test)]
pub(crate) mod tests {
    use std::f64::consts::PI;
    use std::io::Write;

    use serde_json::{Value, json};

    /// A small, fixed random source (xorshift), so a seed gives the same parts everywhere.
    pub(crate) struct Rng(pub(crate) u64);
    impl Rng {
        pub(crate) fn next(&mut self) -> f64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }
        /// A value in [a, b], rounded to 0.5 mm.
        pub(crate) fn range(&mut self, a: f64, b: f64) -> f64 {
            ((a + (b - a) * self.next()) * 2.0).round() / 2.0
        }
        pub(crate) fn int(&mut self, a: usize, b: usize) -> usize {
            a + ((b - a + 1) as f64 * self.next()) as usize % (b - a + 1)
        }
    }

    /// What is expected of an assembly's bodies where they meet.
    #[derive(Clone, Copy, PartialEq, Debug)]
    pub(crate) enum Meet {
        One,
        Touch,
        Overlap,
        Gap,
    }

    pub(crate) struct Part {
        pub(crate) name: String,
        pub(crate) family: &'static str,
        pub(crate) script: Vec<Value>,
        /// Exact volume (mm³) and surface area (mm²) of all bodies, each counted on its own.
        pub(crate) volume: f64,
        pub(crate) area: f64,
        pub(crate) bodies: Vec<String>,
        pub(crate) curved: bool,
        pub(crate) meet: Meet,
        /// The part's smallest feature (a wall, a hole's diameter), mm.
        pub(crate) small: f64,
        /// Where two bodies meet, the area of their touching faces (mm²): a mesh that joins them
        /// has that much less skin on each side.
        pub(crate) contact: f64,
    }

    pub(crate) fn b(corner: [f64; 3], l: f64, w: f64, h: f64, name: &str) -> Value {
        json!({"command": "solid.box", "params": {"corner": corner, "length": l, "width": w, "height": h, "body_name": name, "operation": "new"}})
    }
    pub(crate) fn cut_box(corner: [f64; 3], l: f64, w: f64, h: f64, target: &str) -> Value {
        json!({"command": "solid.box", "params": {"corner": corner, "length": l, "width": w, "height": h, "operation": "cut", "targets": [target]}})
    }
    pub(crate) fn join_box(corner: [f64; 3], l: f64, w: f64, h: f64, target: &str) -> Value {
        json!({"command": "solid.box", "params": {"corner": corner, "length": l, "width": w, "height": h, "operation": "join", "targets": [target]}})
    }
    pub(crate) fn cyl(base: [f64; 3], r: f64, h: f64, op: &str, target: &str) -> Value {
        if op == "new" {
            json!({"command": "solid.cylinder", "params": {"base": base, "axis": "Z", "radius": r, "height": h, "body_name": target, "operation": "new"}})
        } else {
            json!({"command": "solid.cylinder", "params": {"base": base, "axis": "Z", "radius": r, "height": h, "operation": op, "targets": [target]}})
        }
    }
    pub(crate) fn box_area(l: f64, w: f64, h: f64) -> f64 {
        2.0 * (l * w + l * h + w * h)
    }

    /// The `i`-th part: families in turn, sizes at random.
    pub(crate) fn part(i: usize, r: &mut Rng) -> Part {
        let families = ["plate-holes", "pocket", "shaft", "ribs", "rounded", "thin-box", "touch", "overlap", "gap", "block"];
        let family = families[i % families.len()];
        let name = format!("{family}-{i}");
        let one = |script, volume, area, curved, small| Part {
            name: name.clone(),
            family,
            script,
            volume,
            area,
            bodies: vec!["P".into()],
            curved,
            meet: Meet::One,
            small,
            contact: 0.0,
        };
        match family {
            "plate-holes" => {
                let (l, w, t) = (r.range(40.0, 120.0), r.range(30.0, 80.0), r.range(2.0, 12.0));
                let n = r.int(1, 4);
                // Holes at least a millimetre apart (drawn first, so the random stream stays the same).
                let rad = r.range(2.0, (w / 8.0).max(2.5)).min(l / (n as f64 + 1.0) / 2.0 - 0.5);
                let mut script = vec![b([0.0, 0.0, 0.0], l, w, t, "P")];
                for k in 0..n {
                    let x = l * (k as f64 + 1.0) / (n as f64 + 1.0);
                    script.push(cyl([x, w / 2.0, -1.0], rad, t + 2.0, "cut", "P"));
                }
                let hole = PI * rad * rad;
                let nf = n as f64;
                one(script, l * w * t - nf * hole * t, box_area(l, w, t) - 2.0 * nf * hole + nf * 2.0 * PI * rad * t, true, (2.0 * rad).min(t))
            }
            "pocket" => {
                let (l, w, h) = (r.range(30.0, 90.0), r.range(30.0, 90.0), r.range(10.0, 40.0));
                let (a, c) = (r.range(8.0, l - 10.0), r.range(8.0, w - 10.0));
                let d = r.range(2.0, h - 3.0);
                let script = vec![b([0.0, 0.0, 0.0], l, w, h, "P"), cut_box([(l - a) / 2.0, (w - c) / 2.0, h - d], a, c, d + 1.0, "P")];
                one(script, l * w * h - a * c * d, box_area(l, w, h) + 2.0 * (a + c) * d, false, ((l - a) / 2.0).min((w - c) / 2.0).min(h - d))
            }
            "shaft" => {
                let (r1, h1) = (r.range(8.0, 25.0), r.range(10.0, 60.0));
                let (r2, h2) = (r.range(4.0, r1 - 2.0), r.range(10.0, 60.0));
                let script = vec![cyl([0.0, 0.0, 0.0], r1, h1, "new", "P"), cyl([0.0, 0.0, h1], r2, h2, "join", "P")];
                let area = 2.0 * PI * r1 * r1 + 2.0 * PI * r1 * h1 + 2.0 * PI * r2 * h2;
                one(script, PI * (r1 * r1 * h1 + r2 * r2 * h2), area, true, r1 - r2)
            }
            "ribs" => {
                let (l, w, t) = (r.range(50.0, 120.0), r.range(40.0, 90.0), r.range(3.0, 8.0));
                let n = r.int(1, 4);
                let (rt, rh) = (r.range(1.5, 5.0), r.range(5.0, 25.0));
                let mut script = vec![b([0.0, 0.0, 0.0], l, w, t, "P")];
                for k in 0..n {
                    let y = w * (k as f64 + 1.0) / (n as f64 + 1.0) - rt / 2.0;
                    script.push(join_box([0.0, y, t], l, rt, rh, "P"));
                }
                let nf = n as f64;
                one(script, l * w * t + nf * l * rt * rh, box_area(l, w, t) + nf * (2.0 * l * rh + 2.0 * rt * rh), false, rt.min(t))
            }
            "rounded" => {
                let (a, bb, c) = (r.range(30.0, 80.0), r.range(30.0, 80.0), r.range(10.0, 40.0));
                let rad = r.range(2.0, a.min(bb) / 4.0);
                let edges: Vec<[f64; 3]> = vec![[0.0, 0.0, c / 2.0], [a, 0.0, c / 2.0], [a, bb, c / 2.0], [0.0, bb, c / 2.0]];
                let script = vec![b([0.0, 0.0, 0.0], a, bb, c, "P"), json!({"command": "solid.fillet", "params": {"edges": edges, "radius": rad}})];
                let corner = rad * rad - PI * rad * rad / 4.0;
                let area = box_area(a, bb, c) - 8.0 * rad * c + 2.0 * PI * rad * c - 8.0 * corner;
                one(script, a * bb * c - 4.0 * corner * c, area, true, rad)
            }
            "thin-box" => {
                let (a, bb, c) = (r.range(30.0, 90.0), r.range(30.0, 90.0), r.range(15.0, 50.0));
                let t = r.range(1.0, 4.0);
                let script = vec![b([0.0, 0.0, 0.0], a, bb, c, "P"), cut_box([t, t, t], a - 2.0 * t, bb - 2.0 * t, c, "P")];
                let (ia, ib, ic) = (a - 2.0 * t, bb - 2.0 * t, c - t);
                let outer = a * bb + 2.0 * a * c + 2.0 * bb * c;
                let inner = ia * ib + 2.0 * ia * ic + 2.0 * ib * ic;
                one(script, a * bb * c - ia * ib * ic, outer + inner + (a * bb - ia * ib), false, t)
            }
            "block" => {
                let (l, w, h) = (r.range(5.0, 100.0), r.range(5.0, 100.0), r.range(5.0, 100.0));
                one(vec![b([0.0, 0.0, 0.0], l, w, h, "P")], l * w * h, box_area(l, w, h), false, l.min(w).min(h))
            }
            // Two blocks, the second standing on the first: touching, pressed in a little, or a
            // hair apart.
            _ => {
                let (l, w, h) = (r.range(30.0, 80.0), r.range(30.0, 80.0), r.range(5.0, 30.0));
                let (l2, w2, h2) = (r.range(8.0, l - 4.0), r.range(8.0, w - 4.0), r.range(5.0, 40.0));
                let (x, y) = (r.range(0.0, l - l2), r.range(0.0, w - w2));
                let (meet, z) = match family {
                    "touch" => (Meet::Touch, h),
                    "overlap" => (Meet::Overlap, h - 0.05),
                    _ => (Meet::Gap, h + 0.02),
                };
                let script = vec![b([0.0, 0.0, 0.0], l, w, h, "A"), b([x, y, z], l2, w2, h2, "B")];
                Part {
                    name: name.clone(),
                    family,
                    script,
                    volume: l * w * h + l2 * w2 * h2,
                    area: box_area(l, w, h) + box_area(l2, w2, h2),
                    bodies: vec!["A".into(), "B".into()],
                    curved: false,
                    meet,
                    small: h.min(h2),
                    contact: l2 * w2,
                }
            }
        }
    }

    /// The routes develop offers, each with its parameters at element size `size` (mm).
    fn routes(size: f64) -> Vec<(&'static str, &'static str, Value)> {
        vec![
            ("tet4", "mesh.tet.generate", json!({"size": size, "order": "linear"})),
            ("tet10", "mesh.tet.generate", json!({"size": size, "order": "quadratic"})),
            ("hex", "mesh.hex.generate", json!({"size": size})),
            ("cells", "mesh.cells", json!({"default": "auto", "size": size, "order": 1})),
            ("octree", "mesh.hex.octree", json!({"size": size})),
        ]
    }

    /// The area (mm²) of the skin of the solid mesh: the element faces no other element shares,
    /// quadratic faces over their facets.
    pub(crate) fn skin_area(m: &fieldcraft_model::Model) -> f64 {
        let mut faces: std::collections::HashMap<Vec<u32>, (usize, Vec<u32>)> = std::collections::HashMap::new();
        for e in m.elements().values() {
            let corners = e.kind.corner_count();
            for local in e.kind.faces() {
                let nodes: Vec<u32> = local.iter().filter_map(|&k| e.nodes.get(k).copied()).collect();
                let mut key: Vec<u32> = nodes.iter().take(local.iter().filter(|&&k| k < corners).count()).copied().collect();
                key.sort_unstable();
                faces.entry(key).or_insert((0, nodes)).0 += 1;
            }
        }
        let mut area = 0.0;
        for (count, nodes) in faces.values() {
            if *count != 1 {
                continue;
            }
            let x: Vec<[f64; 3]> = nodes.iter().filter_map(|n| m.node(*n).map(|p| p.xyz.map(|c| c * 1000.0))).collect();
            if let Some(a) = fieldcraft_fem::mortar::face_area_vector(&x) {
                area += (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
            }
        }
        area
    }

    pub(crate) fn words(v: &Value) -> String {
        let mut out = Vec::new();
        for k in ["warnings", "notes"] {
            if let Some(a) = v.get(k).and_then(Value::as_array) {
                out.extend(a.iter().map(|w| w.as_str().map(str::to_string).unwrap_or_else(|| w.to_string())));
            }
        }
        out.join(" | ")
    }

    #[test]
    #[ignore = "fork-only study: random meshing jobs"]
    fn mesh_fuzz() {
        let n: usize = std::env::var("FC_FUZZ_N").ok().and_then(|v| v.parse().ok()).unwrap_or(20);
        let seed: u64 = std::env::var("FC_FUZZ_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
        let only: Option<String> = std::env::var("FC_FUZZ_ONLY").ok();
        // FC_FUZZ_SHARD=k/m runs the parts i with i % m == k (several processes side by side).
        let shard: Option<(usize, usize)> = std::env::var("FC_FUZZ_SHARD").ok().and_then(|v| {
            let (k, m) = v.split_once('/')?;
            Some((k.parse().ok()?, m.parse().ok()?))
        });
        let out_path = std::env::var("FC_FUZZ_OUT").unwrap_or_else(|_| "mesh_fuzz.jsonl".into());
        let mut out = std::fs::File::create(&out_path).unwrap();
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15 ^ seed.wrapping_mul(0x2545_F491_4F6C_DD1D));
        let mut tally: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
        for i in 0..n {
            let p = part(i, &mut rng);
            if only.as_deref().is_some_and(|o| !p.name.contains(o)) || shard.is_some_and(|(k, m)| m > 0 && i % m != k) {
                continue;
            }
            let Ok(bytes) = fieldcraft_geometry::script_design(&json!({"commands": p.script}).to_string()) else {
                writeln!(out, "{}", json!({"part": p.name, "verdict": "no-design"})).unwrap();
                continue;
            };
            let (_dir, path) = crate::tests::design_file(&bytes);
            let mut base = crate::Session::default();
            base.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).unwrap();
            if let Err(e) = base.execute("geometry.open", &json!({"path": path})) {
                writeln!(out, "{}", json!({"part": p.name, "verdict": "no-open", "error": e.to_string()})).unwrap();
                continue;
            }
            // Two sizes: a coarse one and one that resolves the smallest feature twice.
            let extent = p.volume.cbrt();
            let mut sizes = vec![(extent / 4.0).max(p.small * 0.8), (p.small / 2.0).max(extent / 40.0)];
            // FC_FUZZ_SIZES=a,b,… meshes at these sizes instead, every route at each (to look at one part).
            let given: Vec<f64> =
                std::env::var("FC_FUZZ_SIZES").ok().map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect()).unwrap_or_default();
            if !given.is_empty() {
                sizes = given;
            }
            let every = std::env::var("FC_FUZZ_SIZES").is_ok();
            for (k, size) in sizes.into_iter().enumerate() {
                let k = if every { 0 } else { k };
                let size = (size * 100.0).round() / 100.0;
                for (route, command, params) in routes(size) {
                    // The octree takes half a minute a part: the coarse size of every second part.
                    if route == "octree" && (k > 0 || (i % 2 == 1 && !every)) {
                        continue;
                    }
                    // Tetrahedra take seconds each (their quality passes): the fine size on every fifth part.
                    if route.starts_with("tet") && k > 0 && i % 5 != 0 && !every {
                        continue;
                    }
                    let mut s = base.clone();
                    let started = std::time::Instant::now();
                    let reply = s.execute(command, &params);
                    let secs = started.elapsed().as_secs_f64();
                    let mut rec = json!({"part": p.name, "family": p.family, "route": route, "size": size, "secs": (secs * 1000.0).round() / 1000.0,
                        "volume_exact": p.volume, "area_exact": p.area});
                    let verdict = match reply {
                        Err(e) => {
                            let text = e.to_string();
                            rec["error"] = json!(text);
                            if text.trim().len() < 12 || text.contains("panick") || text.contains("internal") { "refused-unclear" } else { "refused" }
                        }
                        Ok(v) => {
                            let said = words(&v);
                            rec["said"] = json!(said);
                            // What a mesher says about the bodies it joined, as it says it.
                            for k in ["shared", "interfaces", "joins", "refused"] {
                                if let Some(x) = v.get(k) {
                                    rec[k] = x.clone();
                                }
                            }
                            let lost: Vec<&String> = p.bodies.iter().filter(|b| s.model.body_elements(b).is_empty()).collect();
                            let geometry: Vec<Value> = p.bodies.iter().map(|b| json!({"body": b})).collect();
                            let _ = s.execute("model.set.create", &json!({"name": "fuzz-all", "geometry": geometry}));
                            let q = s.execute("mesh.verify", &json!({"set": "fuzz-all"})).unwrap_or(Value::Null);
                            let (vol, area) = (q["volume"].as_f64().unwrap_or(f64::NAN), skin_area(&s.model));
                            let invalid = q["invalid"].as_u64().unwrap_or(0);
                            let dup = s.execute("mesh.check.duplicates", &json!({})).unwrap_or(Value::Null);
                            let cracks = dup["counts"]["cracks"].as_u64().unwrap_or(0);
                            let (ev, ea) = ((vol - p.volume) / p.volume, (area - p.area) / p.area);
                            rec["volume"] = json!(vol);
                            rec["area"] = json!(area);
                            rec["volume_err"] = json!(ev);
                            rec["area_err"] = json!(ea);
                            rec["invalid"] = json!(invalid);
                            rec["cracks"] = json!(cracks);
                            if cracks > 0 {
                                let at = |c: &Value| -> Option<Value> {
                                    let e = s.model.element(u32::try_from(c["element"].as_u64()?).ok()?)?;
                                    let local = e.kind.faces().get(usize::try_from(c["face"].as_u64()?).ok()?.checked_sub(1)?)?;
                                    let pts: Vec<[f64; 3]> =
                                        local.iter().filter_map(|&k| s.model.node(*e.nodes.get(k)?).map(|n| n.xyz.map(|v| v * 1000.0))).collect();
                                    let n = pts.len().max(1) as f64;
                                    Some(json!([0, 1, 2].map(|k| (pts.iter().map(|p| p[k]).sum::<f64>() / n * 100.0).round() / 100.0)))
                                };
                                rec["crack_sample"] = json!(dup["cracks"].as_array().map(|a| a.iter().take(6).filter_map(at).collect::<Vec<_>>()));
                            }
                            rec["lost"] = json!(lost);
                            rec["elements"] = json!(s.model.elements().len());
                            // The mesh's box (mm), against the part's.
                            let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
                            for n in s.model.nodes().values() {
                                for k in 0..3 {
                                    lo[k] = lo[k].min(n.xyz[k] * 1000.0);
                                    hi[k] = hi[k].max(n.xyz[k] * 1000.0);
                                }
                            }
                            rec["box"] = json!([lo, hi]);
                            if std::env::var("FC_FUZZ_REPLY").is_ok() {
                                rec["reply"] = v.clone();
                            }
                            let tol = if p.curved { 0.03 } else { 0.005 };
                            let low = said.to_lowercase();
                            let named =
                                ["touch", "crack", "not connected", "loose", "overlap", "apart", "tie", "join"].iter().any(|w| low.contains(w));
                            if !lost.is_empty() {
                                "WRONG-lost-body"
                            } else if invalid > 0 {
                                "WRONG-invalid"
                            } else if !ev.is_finite() || ev.abs() > tol {
                                "WRONG-volume"
                            } else if !ea.is_finite()
                                || (ea.abs() > tol.max(0.01) && ((area - (p.area - 2.0 * p.contact)) / p.area).abs() > tol.max(0.01))
                            {
                                "WRONG-area"
                            } else if p.meet != Meet::One
                                && cracks > 0
                                && v["shared"]["refused"].as_array().is_some_and(Vec::is_empty)
                                && v["shared"]["faces"].as_u64().unwrap_or(0) > 0
                            {
                                "WRONG-shared-but-cracked"
                            } else if p.meet == Meet::Touch && cracks > 0 && !named {
                                "WRONG-loose-unsaid"
                            } else if p.meet == Meet::Overlap && !named {
                                "WRONG-overlap-unsaid"
                            } else {
                                "right"
                            }
                        }
                    };
                    rec["verdict"] = json!(verdict);
                    *tally.entry(format!("{route} {verdict}")).or_default() += 1;
                    writeln!(out, "{rec}").unwrap();
                    out.flush().unwrap();
                }
            }
        }
        for (k, v) in &tally {
            eprintln!("TALLY {k}: {v}");
        }
    }

    /// The nodes of `m` (mm) where `keep` holds.
    pub(crate) fn nodes_where(m: &fieldcraft_model::Model, keep: impl Fn([f64; 3]) -> bool) -> Vec<u32> {
        m.nodes().iter().filter(|(_, n)| keep(n.xyz.map(|v| v * 1000.0))).map(|(l, _)| *l).collect()
    }

    /// The skin faces of `m` whose corners all satisfy `keep` (mm).
    pub(crate) fn faces_where(m: &fieldcraft_model::Model, keep: impl Fn([f64; 3]) -> bool) -> Vec<Value> {
        let mut seen: std::collections::HashMap<Vec<u32>, (usize, u32, usize)> = std::collections::HashMap::new();
        for (label, e) in m.elements() {
            let corners = e.kind.corner_count();
            for (k, local) in e.kind.faces().iter().enumerate() {
                let mut key: Vec<u32> = local.iter().filter(|&&j| j < corners).filter_map(|&j| e.nodes.get(j).copied()).collect();
                key.sort_unstable();
                seen.entry(key).or_insert((0, *label, k + 1)).0 += 1;
            }
        }
        let mut out: Vec<(u32, usize)> = seen
            .iter()
            .filter(|(key, (count, _, _))| *count == 1 && key.iter().all(|n| m.node(*n).is_some_and(|p| keep(p.xyz.map(|v| v * 1000.0)))))
            .map(|(_, (_, e, f))| (*e, *f))
            .collect();
        out.sort_unstable();
        out.into_iter().map(|(e, f)| json!({"element": e, "face": f})).collect()
    }

    /// A pull of 1,000 N on a block, a stepped shaft and a plate with holes, meshed by each route:
    /// the mean end movement against the block's P L / (E A) and against tet10 at the fine size.
    #[test]
    #[ignore = "fork-only study: random meshing jobs, solved"]
    fn mesh_fuzz_solve() {
        let n: usize = std::env::var("FC_FUZZ_N").ok().and_then(|v| v.parse().ok()).unwrap_or(30);
        let seed: u64 = std::env::var("FC_FUZZ_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
        let out_path = std::env::var("FC_FUZZ_OUT").unwrap_or_else(|_| "mesh_fuzz_solve.jsonl".into());
        let mut out = std::fs::File::create(&out_path).unwrap();
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15 ^ seed.wrapping_mul(0x2545_F491_4F6C_DD1D));
        let (young, force) = (210_000.0, 1000.0);
        for i in 0..n {
            let p = part(i, &mut rng);
            if !matches!(p.family, "block" | "shaft" | "plate-holes") {
                continue;
            }
            let Ok(bytes) = fieldcraft_geometry::script_design(&json!({"commands": p.script}).to_string()) else { continue };
            let (_dir, path) = crate::tests::design_file(&bytes);
            let mut base = crate::Session::default();
            base.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).unwrap();
            if base.execute("geometry.open", &json!({"path": path})).is_err() {
                continue;
            }
            let extent = p.volume.cbrt();
            let coarse = ((extent / 4.0).max(p.small * 0.8) * 100.0).round() / 100.0;
            let fine = ((p.small / 2.0).max(extent / 30.0) * 100.0).round() / 100.0;
            let mut runs: Vec<(String, f64, Option<f64>, String)> = Vec::new();
            let mut hand: Option<f64> = None;
            let mut jobs: Vec<(&str, &str, Value, f64)> = routes(coarse).into_iter().map(|(r, c, v)| (r, c, v, coarse)).collect();
            jobs.push(("tet10-fine", "mesh.tet.generate", json!({"size": fine, "order": "quadratic"}), fine));
            for (route, command, params, size) in jobs {
                let mut s = base.clone();
                let meshed = s.execute(command, &params);
                let moved = meshed.as_ref().map_err(|e| e.to_string()).and_then(|_| {
                    // Along the part's long axis: z for the shaft, x for the others.
                    let axis = if p.family == "shaft" { 2 } else { 0 };
                    let pts: Vec<[f64; 3]> = s.model.nodes().values().map(|n| n.xyz.map(|v| v * 1000.0)).collect();
                    let top = pts.iter().map(|q| q[axis]).fold(f64::MIN, f64::max);
                    let low = pts.iter().map(|q| q[axis]).fold(f64::MAX, f64::min);
                    let eps = 1e-3;
                    let end = faces_where(&s.model, |q| (q[axis] - top).abs() < eps);
                    let held: Vec<u32> = nodes_where(&s.model, |q| (q[axis] - low).abs() < eps);
                    let tip: Vec<u32> = nodes_where(&s.model, |q| (q[axis] - top).abs() < eps);
                    let all: Vec<Value> = p.bodies.iter().map(|b| json!({"body": b})).collect();
                    let mut vals = [None::<f64>; 6];
                    vals[axis] = Some(0.0);
                    let mut c = vec![
                        ("model.material.create", json!({"name": "S", "elastic": {"type": "isotropic", "young": young, "poisson": 0.3}})),
                        ("model.set.create", json!({"name": "all", "geometry": all})),
                        ("model.section.create", json!({"name": "s", "set": "all", "material": "S", "kind": {"type": "solid"}})),
                        ("model.set.create", json!({"name": "held", "nodes": held})),
                        ("model.set.create", json!({"name": "end", "faces": end})),
                        ("model.set.create", json!({"name": "tip", "nodes": tip})),
                        ("model.boundary_condition.create", json!({"name": "h", "type": "displacement", "target": {"set": "held"}, "values": vals})),
                    ];
                    // Rigid motion across the held face: one node held fully, one more in the third direction.
                    let held_sorted = nodes_where(&s.model, |q| (q[axis] - low).abs() < eps);
                    let first = *held_sorted.first().ok_or("no held node")?;
                    let second = *held_sorted.last().ok_or("no held node")?;
                    c.push(("model.set.create", json!({"name": "p1", "nodes": [first]})));
                    c.push(("model.set.create", json!({"name": "p2", "nodes": [second]})));
                    c.push(("model.boundary_condition.create", json!({"name": "a", "type": "displacement", "target": {"set": "p1"}, "values": [0, 0, 0, null, null, null]})));
                    let third = if axis == 2 { [None, Some(0.0), None] } else { [None, None, Some(0.0)] };
                    c.push(("model.boundary_condition.create", json!({"name": "b", "type": "displacement", "target": {"set": "p2"}, "values": [third[0], third[1], third[2], null, null, null]})));
                    let mut v = [0.0; 3];
                    v[axis] = force;
                    c.push(("model.load.create", json!({"name": "pull", "type": "force", "distribution": "total", "target": {"set": "end"}, "vector": v})));
                    c.push(("model.step.create", json!({"name": "s", "procedure": {"type": "static"}, "boundary_conditions": ["h", "a", "b"], "loads": ["pull"]})));
                    c.push(("solve.static", json!({"step": "s"})));
                    for (cmd, prm) in c {
                        s.execute(cmd, &prm).map_err(|e| format!("{cmd}: {e}"))?;
                    }
                    let probe = s.execute("solve.probe", &json!({"step": "s", "set": "tip"})).map_err(|e| e.to_string())?;
                    let us: Vec<f64> = probe["nodes"].as_array().into_iter().flatten().filter_map(|n| n["displacement"][axis].as_f64()).collect();
                    Ok((us.iter().sum::<f64>() / us.len().max(1) as f64, top - low))
                });
                let (u, err) = match moved {
                    Ok((u, length)) => {
                        // The block's exact uniaxial stretch, P L / (E A) with A = V / L.
                        if p.family == "block" {
                            hand = Some(force * length * length / (young * p.volume));
                        }
                        (Some(u), String::new())
                    }
                    Err(e) => (None, e),
                };
                runs.push((route.to_string(), size, u, err));
            }
            let reference = runs.iter().find(|r| r.0 == "tet10-fine").and_then(|r| r.2);
            for (route, size, u, err) in runs {
                let rec = json!({"part": p.name, "family": p.family, "route": route, "size": size, "u": u, "reference": reference,
                    "rel": u.zip(reference).map(|(a, b)| (a - b) / b), "hand": hand, "rel_hand": u.zip(hand).map(|(a, b)| (a - b) / b), "error": err, "volume": p.volume});
                writeln!(out, "{rec}").unwrap();
                out.flush().unwrap();
            }
        }
    }
}
