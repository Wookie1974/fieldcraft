//! Through-the-wall sweep study (fork only, round 31): thin-walled parts (pipe, elbow, tee,
//! nozzle) made in SolidCraft, opened from STEP, meshed with quads on the inner surface swept
//! to the outer one.

use serde_json::{Value, json};

use crate::Session;

fn cyl(base: [f64; 3], r: f64, h: f64, axis: &str, op: Option<&str>) -> Value {
    let mut p = json!({"base": base, "radius": r, "height": h, "axis": axis});
    match op {
        Some(op) => {
            p["operation"] = json!(op);
            p["targets"] = json!(["Part"]);
        }
        None => p["body_name"] = json!("Part"),
    }
    json!({"command": "solid.cylinder", "params": p})
}

fn bx(corner: [f64; 3], size: [f64; 3], op: &str) -> Value {
    json!({"command": "solid.box", "params": {"corner": corner, "length": size[0], "width": size[1], "height": size[2], "operation": op, "targets": ["Part"]}})
}

/// The study parts: (name, SolidCraft script, element size in mm).
pub(super) fn parts() -> Vec<(&'static str, Vec<Value>, f64)> {
    vec![
        // A quarter of a pipe, R 20 / 16, 120 long (symmetry planes x = 0, y = 0).
        (
            "pipe-quarter",
            vec![
                cyl([0.0, 0.0, 0.0], 20.0, 120.0, "Z", None),
                cyl([0.0, 0.0, -1.0], 16.0, 122.0, "Z", Some("cut")),
                bx([-30.0, -30.0, -1.0], [30.0, 60.0, 122.0], "cut"),
                bx([-30.0, -30.0, -1.0], [60.0, 30.0, 122.0], "cut"),
            ],
            4.0,
        ),
        // A 90° elbow: bend radius 60, tube R 20 / 16 (torus quadrant x > 0, y > 0).
        (
            "elbow",
            vec![
                json!({"command": "solid.torus", "params": {"major": 60.0, "minor": 20.0, "body_name": "Part"}}),
                json!({"command": "solid.torus", "params": {"major": 60.0, "minor": 16.0, "operation": "cut", "targets": ["Part"]}}),
                bx([-100.0, -100.0, -30.0], [100.0, 200.0, 60.0], "cut"),
                bx([-100.0, -100.0, -30.0], [200.0, 100.0, 60.0], "cut"),
            ],
            4.0,
        ),
        // The census pipe tee: run along x R 20 / 16, 120 long; branch along z from x = 0.
        (
            "pipe-tee",
            vec![
                cyl([-60.0, 0.0, 0.0], 20.0, 120.0, "X", None),
                cyl([0.0, 0.0, 0.0], 20.0, 60.0, "Z", Some("join")),
                cyl([-61.0, 0.0, 0.0], 16.0, 122.0, "X", Some("cut")),
                cyl([0.0, 0.0, 0.0], 16.0, 61.0, "Z", Some("cut")),
            ],
            4.0,
        ),
        // The tee with a long run (300) for a far field 100 mm from the branch.
        (
            "tee-long",
            vec![
                cyl([-150.0, 0.0, 0.0], 20.0, 300.0, "X", None),
                cyl([0.0, 0.0, 0.0], 20.0, 60.0, "Z", Some("join")),
                cyl([-151.0, 0.0, 0.0], 16.0, 302.0, "X", Some("cut")),
                cyl([0.0, 0.0, 0.0], 16.0, 61.0, "Z", Some("cut")),
            ],
            4.0,
        ),
        // A nozzle on a vessel: shell R 60 / 54, 240 long along x; nozzle R 15 / 12 along z.
        (
            "nozzle",
            vec![
                cyl([-120.0, 0.0, 0.0], 60.0, 240.0, "X", None),
                cyl([0.0, 0.0, 0.0], 15.0, 100.0, "Z", Some("join")),
                cyl([-121.0, 0.0, 0.0], 54.0, 242.0, "X", Some("cut")),
                cyl([0.0, 0.0, 0.0], 12.0, 101.0, "Z", Some("cut")),
            ],
            6.0,
        ),
    ]
}

/// A session with the study part `name` opened from STEP, and its element size.
pub(super) fn open_part(name: &str) -> Option<(crate::tests::TempDir, Session, f64)> {
    let (_, script, size) = parts().into_iter().find(|p| p.0 == name)?;
    let (_d, mut native) = super::datum::tests::scripted(Value::Array(script));
    let dir = crate::tests::TempDir::new();
    let path = dir.path().join("part.step");
    native.execute("geometry.export.step", &json!({"path": path.to_str().unwrap_or_default()})).ok()?;
    let mut s = Session::default();
    s.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).ok()?;
    s.execute("geometry.open", &json!({"path": path.to_str().unwrap_or_default()})).ok()?;
    Some((dir, s, size))
}

/// The part's faces: (name, surface).
fn faces(s: &Session) -> Vec<(String, Option<fieldcraft_geometry::FaceSurface>)> {
    let Some(b) = s.design.as_ref().and_then(|d| d.bodies.first()) else { return Vec::new() };
    b.faces().iter().zip(b.face_surfaces().unwrap_or_default()).map(|(f, x)| (f.name.clone(), x)).collect()
}

#[test]
#[ignore = "fork-only wall study"]
fn wall_faces() {
    for (name, _, _) in parts() {
        let Some((_d, s, _)) = open_part(name) else {
            println!("WALL {name}: could not build");
            continue;
        };
        let m = s.design.as_ref().and_then(|d| d.bodies.first()).and_then(|b| b.measure().ok());
        println!("WALL {name}: volume {:?}", m.map(|m| m.volume));
        for (f, x) in faces(&s) {
            println!("   {f}: {x:?}");
        }
    }
}

/// Inner, outer and side faces by surface (analytic study parts): the round faces of the
/// smaller radius (per axis) are inner, of the larger outer, the planes sides.
fn classify(s: &Session) -> (Vec<Value>, Vec<Value>, Vec<Value>) {
    let body = s.design.as_ref().and_then(|d| d.bodies.first()).map(|b| b.name.clone()).unwrap_or_default();
    let (mut inner, mut outer, mut sides) = (Vec::new(), Vec::new(), Vec::new());
    for (f, x) in faces(s) {
        let r = json!({"body": body, "face": f});
        match x {
            Some(fieldcraft_geometry::FaceSurface::Cylinder { radius, .. }) if [16.0, 54.0, 12.0].iter().any(|v| (radius - v).abs() < 1e-6) => {
                inner.push(r)
            }
            Some(fieldcraft_geometry::FaceSurface::Torus { minor, .. }) if (minor - 16.0).abs() < 1e-6 => inner.push(r),
            Some(fieldcraft_geometry::FaceSurface::Plane { .. }) => sides.push(r),
            _ => outer.push(r),
        }
    }
    (inner, outer, sides)
}

#[test]
#[ignore = "fork-only wall study"]
fn wall_manual() {
    let only = std::env::var("FC_WALL").unwrap_or_default();
    for (name, _, _) in parts() {
        if !only.is_empty() && only != name {
            continue;
        }
        let Some((_d, mut s, size)) = open_part(name) else { continue };
        let volume = s.design.as_ref().and_then(|d| d.bodies.first()).and_then(|b| b.measure().ok()).map_or(f64::NAN, |m| m.volume);
        let body = s.design.as_ref().and_then(|d| d.bodies.first()).map(|b| b.name.clone()).unwrap_or_default();
        let (inner, outer, sides) = classify(&s);
        let shell = s.execute("mesh.shell", &json!({"size": size, "kind": "quad4", "body": body}));
        let mut out = json!({"part": name, "shell": shell.as_ref().map(|r| r["elements"].clone()).map_err(|e| e.to_string())});
        let (src, dst) = if std::env::var("FC_OUTWARD").is_ok() { (inner, outer) } else { (outer, inner) };
        let r = s.execute("mesh.hex.extrude", &json!({"source": src, "to_surface": dst, "sides": sides, "normal": true, "layers": 2, "body": body}));
        match r {
            Err(e) => out["error"] = json!(e.to_string().chars().take(800).collect::<String>()),
            Ok(v) => {
                out["reply"] = json!(v.to_string().chars().take(600).collect::<String>());
                if let Ok(q) = s.execute("mesh.quality", &json!({})) {
                    out["sj_min"] = q["metrics"]["scaled_jacobian"]["min"].clone();
                    out["mesh_volume"] = q["volume"].clone();
                }
                out["part_volume"] = json!(volume);
            }
        }
        println!("WALL {out}");
    }
}

/// `mesh.hex.wall` on every study part, order 1 and 2: faces found, thickness, quality, volume.
#[test]
#[ignore = "fork-only wall study"]
fn wall_command() {
    let only = std::env::var("FC_WALL").unwrap_or_default();
    for (name, _, _) in parts() {
        if !only.is_empty() && only != name {
            continue;
        }
        for order in [1, 2] {
            let Some((_d, mut s, size)) = open_part(name) else { continue };
            let volume = s.design.as_ref().and_then(|d| d.bodies.first()).and_then(|b| b.measure().ok()).map_or(f64::NAN, |m| m.volume);
            let t = std::time::Instant::now();
            let r = s.execute("mesh.hex.wall", &json!({"size": size, "layers": 2, "order": order}));
            let mut out = json!({"part": name, "order": order, "seconds": (t.elapsed().as_secs_f64() * 10.0).round() / 10.0});
            match r {
                Err(e) => out["error"] = json!(e.to_string().chars().take(900).collect::<String>()),
                Ok(mut v) => {
                    if let Some(o) = v.as_object_mut() {
                        o.remove("extrusion");
                    }
                    out["reply"] = v;
                    if let Ok(q) = s.execute("mesh.quality", &json!({})) {
                        out["volume_error"] = json!(q["volume"].as_f64().map(|m| (m - volume) / volume));
                    }
                }
            }
            println!("WALLCMD {out}");
        }
    }
}

/// Planar faces of the body on `x[axis] = at` and the faces of the given round radius, as set
/// members.
fn face_refs(s: &Session, pick: &dyn Fn(&Option<fieldcraft_geometry::FaceSurface>) -> bool) -> Vec<Value> {
    let body = s.design.as_ref().and_then(|d| d.bodies.first()).map(|b| b.name.clone()).unwrap_or_default();
    faces(s).into_iter().filter(|(_, x)| pick(x)).map(|(f, _)| json!({"body": body, "face": f})).collect()
}

fn plane_at(axis: usize, at: f64) -> impl Fn(&Option<fieldcraft_geometry::FaceSurface>) -> bool {
    move |x| matches!(x, Some(fieldcraft_geometry::FaceSurface::Plane { normal, point }) if normal[axis].abs() > 1.0 - 1e-9 && (point[axis] - at).abs() < 1e-6)
}

fn run(s: &mut Session, cmds: &[Value]) {
    for c in cmds {
        s.execute(c[0].as_str().unwrap_or_default(), &c[1]).unwrap_or_else(|e| panic!("{c}: {e}"));
    }
}

/// Steel, a solid section on the body, and internal pressure `p` on the inner skin.
fn setup(s: &mut Session, inner: &[Value], p: f64) {
    let body = s.design.as_ref().and_then(|d| d.bodies.first()).map(|b| b.name.clone()).unwrap_or_default();
    run(
        s,
        &[
            json!(["model.set.create", {"name": "all", "geometry": [{"body": body}]}]),
            json!(["model.set.create", {"name": "inner", "geometry": inner}]),
            json!(["model.material.create", {"name": "Steel", "elastic": {"type": "isotropic", "young": 200000, "poisson": 0.3}}]),
            json!(["model.section.create", {"name": "Solid", "set": "all", "material": "Steel", "kind": {"type": "solid"}}]),
            json!(["model.load.create", {"name": "P", "type": "pressure", "set": "inner", "magnitude": p}]),
        ],
    );
}

/// `field` interpolated in its elements along the line `a`–`b` (results.path, `n` + 1 even
/// stations): the values, for Simpson's rule.
fn along(s: &mut Session, field: &str, a: [f64; 3], b: [f64; 3], n: usize) -> Vec<f64> {
    let r = s
        .execute("results.path", &json!({"step": "Load", "field": field, "points": [a, b], "samples": n + 1}))
        .unwrap_or_else(|e| panic!("path: {e}"));
    r["values"].as_array().cloned().unwrap_or_default().iter().map(|v| v.as_f64().unwrap_or(f64::NAN)).collect()
}

/// Simpson's rule of `f(i) w(i)` over `n` (even) equal steps of `h`.
fn simpson(values: &[f64], weight: &dyn Fn(usize) -> f64, h: f64) -> f64 {
    let n = values.len().saturating_sub(1);
    values
        .iter()
        .enumerate()
        .map(|(i, v)| {
            (if i == 0 || i == n {
                1.0
            } else if i % 2 == 1 {
                4.0
            } else {
                2.0
            }) * v
                * weight(i)
        })
        .sum::<f64>()
        * h
        / 3.0
}

/// A quarter pipe (a 16, b 20) under 10 MPa inside, open ended, against Lamé:
/// σθ = p a²/(b² − a²) (1 + b²/r²), σr = p a²/(b² − a²) (1 − b²/r²) (Timoshenko and Goodier,
/// Theory of Elasticity, §28), at mid length on y = 0 (σθ = σyy, σr = σxx) through the wall.
#[test]
#[ignore = "fork-only wall study"]
fn wall_pipe_lame() {
    let (a, b, p) = (16.0, 20.0, 10.0);
    for (order, layers) in [(2, 1), (2, 2), (2, 4), (1, 4)] {
        let Some((_d, mut s, size)) = open_part("pipe-quarter") else { return };
        let m = s.execute("mesh.hex.wall", &json!({"size": size, "layers": layers, "order": order})).unwrap();
        let inner = face_refs(&s, &|x| matches!(x, Some(fieldcraft_geometry::FaceSurface::Cylinder { radius, .. }) if (radius - a).abs() < 1e-6));
        setup(&mut s, &inner, p);
        let sym = |s: &Session, axis: usize| face_refs(s, &plane_at(axis, 0.0));
        let (x0, y0, z0) = (sym(&s, 0), sym(&s, 1), sym(&s, 2));
        run(
            &mut s,
            &[
                json!(["model.set.create", {"name": "x0", "geometry": x0}]),
                json!(["model.set.create", {"name": "y0", "geometry": y0}]),
                json!(["model.set.create", {"name": "z0", "geometry": z0}]),
                json!(["model.boundary_condition.create", {"name": "Sx", "type": "symmetry", "target": {"set": "x0"}, "plane": "x"}]),
                json!(["model.boundary_condition.create", {"name": "Sy", "type": "symmetry", "target": {"set": "y0"}, "plane": "y"}]),
                json!(["model.boundary_condition.create", {"name": "Sz", "type": "symmetry", "target": {"set": "z0"}, "plane": "z"}]),
                json!(["model.step.create", {"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": ["Sx", "Sy", "Sz"], "loads": ["P"]}]),
                json!(["solve.static", {}]),
            ],
        );
        let rs = [16.0, 17.0, 18.0, 19.0, 20.0];
        let th = along(&mut s, "stress_yy", [a, 0.0, 60.0], [b, 0.0, 60.0], 40);
        let rr = along(&mut s, "stress_xx", [a, 0.0, 60.0], [b, 0.0, 60.0], 40);
        let k = p * a * a / (b * b - a * a);
        let line: Vec<String> = rs
            .iter()
            .map(|&r| {
                let i = ((r - a) / (b - a) * 40.0).round() as usize;
                let (et, er) = (k * (1.0 + b * b / (r * r)), k * (1.0 - b * b / (r * r)));
                format!("r {r}: σθ {:.3} ({:+.2} %), σr {:.3} (exact {er:.3})", th[i], 100.0 * (th[i] / et - 1.0), rr[i])
            })
            .collect();
        // The hoop force across the wall, ∫ σθ dr = p a exactly (equilibrium of half the ring).
        let hoop = simpson(&th, &|_| 1.0, (b - a) / 40.0);
        let line = format!("{}; hoop force {hoop:.3} vs {:.3} ({:+.3} %)", line.join("; "), p * a, 100.0 * (hoop / (p * a) - 1.0));
        // Radial displacement, open ends (σz = 0): u = k/E ((1 − ν) r + (1 + ν) b²/r).
        let ux = along(&mut s, "displacement_x", [a, 0.0, 60.0], [b, 0.0, 60.0], 40);
        let (e, nu) = (200000.0, 0.3);
        let ue = |r: f64| k / e * ((1.0 - nu) * r + (1.0 + nu) * b * b / r);
        let line = format!(
            "{line}; u(a) {:.6e} vs {:.6e} ({:+.3} %), u(b) {:.6e} vs {:.6e} ({:+.3} %)",
            ux[0],
            ue(a),
            100.0 * (ux[0] / ue(a) - 1.0),
            ux[40],
            ue(b),
            100.0 * (ux[40] / ue(b) - 1.0)
        );
        println!("LAME order {order} layers {layers} ({} elements): {line}", m["elements"]);
    }
}

/// The elbow (bend R 60, tube a 16 / b 20) under 10 MPa inside, its two cut planes symmetry
/// planes, so it stands for a whole torus. Vertical equilibrium of the tube's upper half, per
/// radian of bend, is exact: the hoop forces where the wall crosses z = 0 at the intrados and the
/// extrados together carry p ((R + a)² − (R − a)²) / 2 = 2 p R a; each alone carries
/// p ((R ± a)² − R²) / 2 when the crown carries no transverse shear (the membrane result of a
/// toroidal shell, N = p r (2R + r sin φ) / (2 (R + r sin φ)), Timoshenko and Woinowsky-Krieger,
/// Theory of Plates and Shells, §?). The forces are ∫ σzz ρ dρ across the wall, by Simpson's
/// rule on probes at 45° of bend.
#[test]
#[ignore = "fork-only wall study"]
fn wall_elbow_equilibrium() {
    let (rb, a, b, p) = (60.0, 16.0, 20.0, 10.0);
    for (order, layers, size) in [(2, 2, 4.0), (2, 4, 2.0)] {
        let Some((_d, mut s, _)) = open_part("elbow") else { return };
        let m = s.execute("mesh.hex.wall", &json!({"size": size, "layers": layers, "order": order})).unwrap();
        let inner = face_refs(&s, &|x| matches!(x, Some(fieldcraft_geometry::FaceSurface::Torus { minor, .. }) if (minor - a).abs() < 1e-6));
        setup(&mut s, &inner, p);
        let (x0, y0) = (face_refs(&s, &plane_at(0, 0.0)), face_refs(&s, &plane_at(1, 0.0)));
        // uz = 0 where the end cut y = 0 crosses z = 0 (the torus's mirror plane).
        // (one node of that cut nearest the plane: only the rigid motion along z is held)
        let pin: Vec<u32> = s
            .model
            .nodes()
            .iter()
            .filter(|(_, n)| n.xyz[1].abs() < 1e-9)
            .min_by(|a, b| a.1.xyz[2].abs().total_cmp(&b.1.xyz[2].abs()))
            .map(|(l, _)| *l)
            .into_iter()
            .collect();
        run(
            &mut s,
            &[
                json!(["model.set.create", {"name": "x0", "geometry": x0}]),
                json!(["model.set.create", {"name": "y0", "geometry": y0}]),
                json!(["model.set.create", {"name": "pin", "nodes": pin}]),
                json!(["model.boundary_condition.create", {"name": "Sx", "type": "symmetry", "target": {"set": "x0"}, "plane": "x"}]),
                json!(["model.boundary_condition.create", {"name": "Sy", "type": "symmetry", "target": {"set": "y0"}, "plane": "y"}]),
                json!(["model.boundary_condition.create", {"name": "Pz", "type": "displacement", "target": {"set": "pin"}, "values": [null, null, 0.0, null, null, null]}]),
                json!(["model.step.create", {"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": ["Sx", "Sy", "Pz"], "loads": ["P"]}]),
                json!(["solve.static", {}]),
            ],
        );
        let c = std::f64::consts::FRAC_PI_4.cos();
        let force = |lo: f64, hi: f64, s: &mut Session| {
            // A micrometre inside each skin: the hex20 faces approximate the torus, so a station
            // on the exact skin can fall just outside the mesh.
            let (lo, hi) = (lo + 1e-3, hi - 1e-3);
            let n = 40;
            let h = (hi - lo) / n as f64;
            let v = along(s, "stress_zz", [lo * c, lo * c, 0.0], [hi * c, hi * c, 0.0], n);
            (simpson(&v, &|i| lo + h * i as f64, h), v.first().copied().unwrap_or(f64::NAN), v.last().copied().unwrap_or(f64::NAN))
        };
        let (fi, si_in, si_out) = force(rb - b, rb - a, &mut s);
        let (fe, se_in, se_out) = force(rb + a, rb + b, &mut s);
        let (wi, we) = (p * (rb * rb - (rb - a) * (rb - a)) / 2.0, p * ((rb + a) * (rb + a) - rb * rb) / 2.0);
        let total = 2.0 * p * rb * a;
        println!(
            "ELBOW order {order} layers {layers} size {size} ({} elements): total {:.2} vs {total:.2} ({:+.3} %); intrados {fi:.2} vs {wi:.2} ({:+.2} %), extrados {fe:.2} vs {we:.2} ({:+.2} %); σzz intrados inner/outer {si_out:.2}/{si_in:.2}, extrados inner/outer {se_in:.2}/{se_out:.2}",
            m["elements"],
            fi + fe,
            100.0 * ((fi + fe) / total - 1.0),
            100.0 * (fi / wi - 1.0),
            100.0 * (fe / we - 1.0)
        );
    }
}

/// The tee and the nozzle under 10 MPa inside with each end's closed-end thrust as a traction
/// (p a² / (b² − a²) on the wall), held statically determinately at three nodes: far from the
/// junction the run (vessel) is a closed thick cylinder, σθ = k (1 + b²/r²), σaxial = k
/// (Timoshenko and Goodier, §28), checked through the wall at the bottom, 15 mm from the run's
/// end (tee) or 30 mm from the vessel's end (nozzle).
#[test]
#[ignore = "fork-only wall study"]
fn wall_junctions_far_field() {
    let p = 10.0;
    // (part, run a, run b, half length, branch a, branch b, branch top, line x)
    let only = std::env::var("FC_WALL").unwrap_or_default();
    for (name, a, b, half, ba, bb, top, x) in [
        ("pipe-tee", 16.0, 20.0, 60.0, 16.0, 20.0, 60.0, -45.0),
        ("tee-long", 16.0, 20.0, 150.0, 16.0, 20.0, 60.0, -120.0),
        ("nozzle", 54.0, 60.0, 120.0, 12.0, 15.0, 100.0, -90.0),
    ] {
        if !only.is_empty() && only != name {
            continue;
        }
        let Some((_d, mut s, size)) = open_part(name) else { continue };
        let m = s.execute("mesh.hex.wall", &json!({"size": size, "layers": 2, "order": 2})).unwrap();
        let inner = face_refs(
            &s,
            &|f| matches!(f, Some(fieldcraft_geometry::FaceSurface::Cylinder { radius, .. }) if (radius - a).abs() < 1e-6 || (radius - ba).abs() < 1e-6),
        );
        setup(&mut s, &inner, p);
        let (k, kb) = (p * a * a / (b * b - a * a), p * ba * ba / (bb * bb - ba * ba));
        let (xp, xm, zt) = (face_refs(&s, &plane_at(0, half)), face_refs(&s, &plane_at(0, -half)), face_refs(&s, &plane_at(2, top)));
        let si = |mm: f64| crate::units::geometry().to_si(fieldcraft_model::units::Quantity::Length, mm).unwrap_or(f64::NAN);
        let nearest = |s: &Session, at: [f64; 3]| -> u32 {
            let at = at.map(si);
            s.model
                .nodes()
                .iter()
                .min_by(|x, y| {
                    let d = |n: &fieldcraft_model::Node| (0..3).map(|i| (n.xyz[i] - at[i]).powi(2)).sum::<f64>();
                    d(x.1).total_cmp(&d(y.1))
                })
                .map(|(l, _)| *l)
                .unwrap_or(0)
        };
        let (na, nb, nc) = (nearest(&s, [0.0, 0.0, -b]), nearest(&s, [half, 0.0, -b]), nearest(&s, [0.0, b, 0.0]));
        run(
            &mut s,
            &[
                json!(["model.set.create", {"name": "xp", "geometry": xp}]),
                json!(["model.set.create", {"name": "xm", "geometry": xm}]),
                json!(["model.set.create", {"name": "zt", "geometry": zt}]),
                json!(["model.load.create", {"name": "Tp", "type": "traction", "set": "xp", "vector": [k, 0.0, 0.0]}]),
                json!(["model.load.create", {"name": "Tm", "type": "traction", "set": "xm", "vector": [-k, 0.0, 0.0]}]),
                json!(["model.load.create", {"name": "Tt", "type": "traction", "set": "zt", "vector": [0.0, 0.0, kb]}]),
                json!(["model.set.create", {"name": "A", "nodes": [na]}]),
                json!(["model.set.create", {"name": "B", "nodes": [nb]}]),
                json!(["model.set.create", {"name": "C", "nodes": [nc]}]),
                json!(["model.boundary_condition.create", {"name": "HA", "type": "displacement", "target": {"set": "A"}, "values": [0.0, 0.0, 0.0, null, null, null]}]),
                json!(["model.boundary_condition.create", {"name": "HB", "type": "displacement", "target": {"set": "B"}, "values": [null, 0.0, 0.0, null, null, null]}]),
                json!(["model.boundary_condition.create", {"name": "HC", "type": "displacement", "target": {"set": "C"}, "values": [null, null, 0.0, null, null, null]}]),
                json!(["model.step.create", {"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": ["HA", "HB", "HC"], "loads": ["P", "Tp", "Tm", "Tt"]}]),
                json!(["solve.static", {}]),
            ],
        );
        let (lo, hi) = (a + 1e-3, b - 1e-3);
        let th = along(&mut s, "stress_yy", [x, 0.0, -lo], [x, 0.0, -hi], 40);
        let ax = along(&mut s, "stress_xx", [x, 0.0, -lo], [x, 0.0, -hi], 40);
        let et = |r: f64| k * (1.0 + b * b / (r * r));
        let hoop = simpson(&th, &|_| 1.0, (hi - lo) / 40.0);
        let mean_axial = simpson(&ax, &|_| 1.0, (hi - lo) / 40.0) / (hi - lo);
        let r = s.execute("solve.probe", &json!({"step": "Load", "set": "A"})).ok();
        println!(
            "FAR {name} ({} elements, worst {:.3}): σθ inner {:.3} vs {:.3} ({:+.2} %), outer {:.3} vs {:.3} ({:+.2} %); hoop force {hoop:.2} vs {:.2} ({:+.2} %); mean axial {mean_axial:.3} vs {k:.3} ({:+.2} %); support A reaction {}",
            m["elements"],
            m["quality"]["min_scaled_jacobian"].as_f64().unwrap_or(f64::NAN),
            th[0],
            et(a),
            100.0 * (th[0] / et(a) - 1.0),
            th[40],
            et(b),
            100.0 * (th[40] / et(b) - 1.0),
            p * a,
            100.0 * (hoop / (p * a) - 1.0),
            100.0 * (mean_axial / k - 1.0),
            r.map(|v| v["nodes"][0]["reaction"].to_string()).unwrap_or_default()
        );
    }
}

/// Pictures (FC_PICS = folder): each part meshed through its wall (hex20), whole and cut.
#[test]
#[ignore = "fork-only wall study"]
fn wall_pictures() {
    let Ok(dir) = std::env::var("FC_PICS") else { return };
    for (name, plane, view) in [
        ("elbow", json!({"plane": "z", "at": 0.0}), json!({"yaw": 0, "pitch": 89, "fit": true})),
        ("pipe-tee", json!({"plane": "y", "at": 0.0}), json!({"yaw": 180, "pitch": 0, "fit": true})),
        ("nozzle", json!({"plane": "y", "at": 0.0}), json!({"yaw": 180, "pitch": 0, "fit": true})),
    ] {
        let Some((_d, mut s, size)) = open_part(name) else { continue };
        s.execute("mesh.hex.wall", &json!({"size": size, "layers": 2, "order": 2})).unwrap();
        let cam = json!({"yaw": -40, "pitch": 30, "fit": true});
        s.execute("view.image.save", &json!({"path": format!("{dir}/{name}-wall.png"), "size": [1600, 1000], "camera": cam})).unwrap();
        s.execute("view.section", &plane).unwrap();
        s.execute("view.image.save", &json!({"path": format!("{dir}/{name}-wall-cut.png"), "size": [1600, 1000], "camera": view})).unwrap();
    }
}

/// The tee's pressure force on its inner skin against the exact one, as the mesh is refined:
/// the inner skin is closed by its three open ends, so the pressure on it pushes with
/// p π a² out of each end (−x, +x, +z); the residual is what the elements' chords at the crotch
/// leave out.
#[test]
#[ignore = "fork-only wall study"]
fn wall_crotch_force() {
    let (a, p) = (16.0, 10.0);
    let sizes: Vec<f64> =
        std::env::var("FC_SIZES").ok().map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or(vec![4.0, 2.8, 2.0]);
    for size in sizes {
        let Some((_d, mut s, _)) = open_part("pipe-tee") else { return };
        let m = s.execute("mesh.hex.wall", &json!({"size": size, "layers": 2, "order": 2})).unwrap();
        let inner = face_refs(&s, &|f| matches!(f, Some(fieldcraft_geometry::FaceSurface::Cylinder { radius, .. }) if (radius - a).abs() < 1e-6));
        setup(&mut s, &inner, p);
        let end = face_refs(&s, &plane_at(0, -60.0));
        run(
            &mut s,
            &[
                json!(["model.set.create", {"name": "one", "geometry": end}]),
                json!(["model.boundary_condition.create", {"name": "H", "type": "fixed", "target": {"set": "one"}}]),
                json!(["model.step.create", {"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": ["H"], "loads": ["P"]}]),
            ],
        );
        let r = s.execute("solve.static", &json!({}));
        let applied = match &r {
            Ok(v) => v
                .get("applied_total")
                .cloned()
                .or_else(|| v.get("load_total").cloned())
                .unwrap_or(json!(v.as_object().map(|o| o.keys().cloned().collect::<Vec<_>>()))),
            Err(e) => json!(e.to_string()),
        };
        let exact = p * std::f64::consts::PI * a * a;
        println!(
            "CROTCH size {size} ({} elements): applied {applied} (each open end exact {exact:.1} N; the sum should be (0, 0, {exact:.1}))",
            m["elements"]
        );
    }
}
