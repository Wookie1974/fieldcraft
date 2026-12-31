//! Solids where no other test of this crate checks them under a stress that varies: quadratic
//! tetrahedra (and hexahedra beside them) in linear buckling, under an uneven temperature, in
//! large bending and in a bending that yields the whole section.
//!
//! - Buckling: a pinned column by Euler's load with Engesser's shear correction (S. P. Timoshenko,
//!   J. M. Gere, *Theory of Elastic Stability*, 2nd ed., McGraw-Hill 1961, §2.1, §2.17) and a simply
//!   supported square plate by Bryan's load (the same, §9.2).
//! - Thermal stress: NAFEMS LE11, a solid cylinder/taper/sphere under T = r + z, as a quarter of the
//!   solid; target σ_zz = −105 MPa at A (*The Standard NAFEMS Benchmarks*, TNSB Rev. 3, 1990).
//! - Large bending: a cantilever under a dead end load by the elastica (K. E. Bisshopp, D. C. Drucker,
//!   *Large deflection of cantilever beams*, Quarterly of Applied Mathematics 3(3):272–275, 1945;
//!   the values as in `tests/oracle/nl-elastica-cantilever`).
//! - Yielding in bending: the plastic hinge of a cantilever, M_p = σ_y b h² / 4 (B. G. Neal, *The Plastic
//!   Methods of Structural Analysis*, 3rd ed., 1977, ch. 1–2), as `tests/oracle/plastic-hinge-cantilever`.

mod common;

use common::*;
use fieldcraft_model::*;
use fieldcraft_solver::{Limits, solve_buckle, solve_nonlinear, solve_static};
use std::f64::consts::PI;

/// The lowest load factor of a square column pinned at both ends, 1 × 1 × 20, E 1000, ν 0 (half of
/// it, with midspan a symmetry plane), over Engesser's.
fn column(kind: ElementKind, f: Formulation, n: [usize; 3]) -> f64 {
    let (e, l) = (1000.0, 20.0);
    let mut g = grid(n, kind, |x| [x[0], x[1], l / 2.0 * x[2]]);
    g.define(iso(e, 0.0), None, f, Procedure::Buckle { modes: 2, shift: None });
    g.face_set("end", |x| near(x[2], 0.0));
    g.load("press", Load::Pressure { set: "end".into(), magnitude: 1.0 });
    g.node_set("pin", |x| near(x[2], 0.0));
    g.bc("pin", BoundaryCondition::Displacement { target: Target::Set("pin".into()), values: [Some(0.0), Some(0.0), None, None, None, None] });
    g.symmetry("mid", Symmetry::Z, |x| near(x[2], 1.0));
    let r = solve_buckle(&g.model, Some("Step"), &Limits::default()).unwrap();
    let pe = PI * PI * e / 12.0 / (l * l);
    r.modes[0].eigenvalue / (pe / (1.0 + pe / (5.0 / 6.0 * e / 2.0)))
}

/// The lowest load factor of a simply supported square plate, side 100, thickness 1, ν 0.3, pressed
/// in one direction (a quarter of it by symmetry), over Bryan's 4 π² D / (b² t).
fn plate(kind: ElementKind, f: Formulation, n: [usize; 3]) -> f64 {
    let (e, nu, b, t) = (210e3, 0.3, 100.0, 1.0);
    let mut g = grid(n, kind, |x| [b / 2.0 * x[0], b / 2.0 * x[1], t * (x[2] - 0.5)]);
    g.define(iso(e, nu), None, f, Procedure::Buckle { modes: 1, shift: None });
    g.face_set("edge", |x| near(x[0], 0.0));
    g.load("press", Load::Pressure { set: "edge".into(), magnitude: 1.0 });
    // Held across the plate along its middle surface's edges, which leaves the edges free to turn.
    g.node_set("rest", |x| (near(x[0], 0.0) || near(x[1], 0.0)) && near(x[2], 0.5));
    g.bc("rest", BoundaryCondition::Displacement { target: Target::Set("rest".into()), values: [None, None, Some(0.0), None, None, None] });
    g.symmetry("x", Symmetry::X, |x| near(x[0], 1.0));
    g.symmetry("y", Symmetry::Y, |x| near(x[1], 1.0));
    let r = solve_buckle(&g.model, Some("Step"), &Limits::default()).unwrap();
    let d = e * t.powi(3) / (12.0 * (1.0 - nu * nu));
    r.modes[0].eigenvalue / (4.0 * PI * PI * d / (b * b * t))
}

#[test]
fn solids_buckle_at_eulers_and_bryans_loads() {
    // The load factor over the exact one, and the error allowed: beam theory leaves out the held end.
    for (name, kind, f, n, tolerance) in [
        ("tet10", ElementKind::Tet10, full(), [1, 1, 10], 0.005),
        ("tet10", ElementKind::Tet10, full(), [2, 2, 20], 0.005),
        ("hex20 reduced", ElementKind::Hex20, reduced(), [2, 2, 10], 0.005),
        ("hex8 incompatible", ElementKind::Hex8, incompatible(), [2, 2, 20], 0.005),
    ] {
        let over = column(kind, f, n);
        eprintln!("column {name} {n:?}: {over:.4} of Engesser's load");
        assert!((over - 1.0).abs() < tolerance, "{name} {n:?}: {over}");
    }
    for (name, kind, f, n, tolerance) in [
        ("tet10", ElementKind::Tet10, full(), [12, 12, 1], 0.01),
        ("hex20", ElementKind::Hex20, full(), [6, 6, 1], 0.005),
        ("hex8 incompatible", ElementKind::Hex8, incompatible(), [12, 12, 2], 0.01),
    ] {
        let over = plate(kind, f, n);
        eprintln!("plate {name} {n:?}: {over:.4} of Bryan's load");
        assert!((over - 1.0).abs() < tolerance, "{name} {n:?}: {over}");
    }
}

/// σ_zz at A of NAFEMS LE11, in MPa: `n` elements through the wall, along the meridian in each of
/// its four zones, and round the quarter.
fn le11(kind: ElementKind, f: Formulation, wall: usize, zones: [usize; 4], round: usize) -> f64 {
    let total: usize = zones.iter().sum();
    let on = |r: f64, a: f64| [r * a.cos(), r * a.sin()];
    let line = |a: [f64; 2], b: [f64; 2], t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    let (bore, d) = (0.5f64.sqrt(), PI / 180.0);
    let cone = [on(1.4, 30.0 * d), [1.0, 1.39]];
    let meridian = |u: f64, v: f64| {
        // The zone of v and the place in it; its borders are lines of the mesh.
        let (mut cell, mut zone) = (v * total as f64, 0);
        while zone < 3 && cell > zones[zone] as f64 + 1e-9 {
            cell -= zones[zone] as f64;
            zone += 1;
        }
        let t = cell / zones[zone] as f64;
        let (inner, outer) = match zone {
            0 => (on(1.0, 30.0 * d * t), on(1.4, 30.0 * d * t)),
            1 => (on(1.0, (30.0 + 15.0 * t) * d), line(cone[0], cone[1], 0.5 * t)),
            2 => (line([bore, bore], [bore, 1.39], t), line(cone[0], cone[1], 0.5 + 0.5 * t)),
            _ => (line([bore, 1.39], [bore, 1.79], t), line(cone[1], [1.0, 1.79], t)),
        };
        line(inner, outer, u)
    };
    let mut g = grid([wall, round, total], kind, |x| {
        let ([r, z], a) = (meridian(x[0], x[2]), PI / 2.0 * x[1]);
        [r * a.cos(), r * a.sin(), z]
    });
    g.define(iso(210e9, 0.3), None, f, Procedure::Static {});
    let steel = Material {
        elastic: Some(iso(210e9, 0.3)),
        thermal: Some(Thermal { expansion: Some(Directional::Isotropic(2.3e-4)), ..Thermal::default() }),
        ..Material::default()
    };
    g.model.replace_material("Mat", steel).unwrap();
    g.symmetry("y", Symmetry::Y, |x| near(x[1], 0.0));
    g.symmetry("x", Symmetry::X, |x| near(x[1], 1.0));
    g.symmetry("ends", Symmetry::Z, |x| near(x[2], 0.0) || near(x[2], 1.0));
    g.node_set("everything", |_| true);
    let expression = "sqrt(x^2 + y^2) + z".to_string();
    g.load(
        "T",
        Load::TemperatureField { target: Target::Set("everything".into()), expression, length_unit: "m".into(), temperature_unit: "°C".into() },
    );
    let r = solve_static(&g.model, None, &Limits::default()).unwrap();
    let at: Vec<f64> = g
        .nodes_where(|x| near(x[0], 0.0) && near(x[2], 0.0))
        .iter()
        .filter_map(|n| r.nodes.binary_search(n).ok())
        .map(|i| r.stress[i][2] / 1e6)
        .collect();
    let (low, high) = at.iter().fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
    let mean = at.iter().sum::<f64>() / at.len() as f64;
    eprintln!("LE11 {kind:?} wall {wall} zones {zones:?} round {round}: {mean:.2} MPa ({low:.2} to {high:.2}), {} nodes", r.nodes.len());
    mean
}

/// A lies where the inner sphere meets a held plane, and its nodal stress converges at first order: the
/// axisymmetric case has −100.6, −102.9 and −104.4 MPa with 2, 4 and 8 elements through the wall and
/// −105.7 in the limit.
#[test]
fn nafems_le11_as_a_solid() {
    for (kind, f, within) in [(ElementKind::Hex20, full(), 0.025), (ElementKind::Tet10, full(), 0.04), (ElementKind::Hex8, incompatible(), 0.035)] {
        let coarse = le11(kind, f, 2, [3, 2, 2, 2], 4);
        let fine = le11(kind, f, 4, [6, 4, 4, 3], 6);
        assert!((fine / -105.0 - 1.0).abs() < within && fine < coarse, "{kind:?}: {coarse}, {fine}");
    }
}

/// Tip deflection and shortening over the length of a cantilever 10 × 0.5 × 0.5, E 10,000, ν 0, under a
/// dead end load of `k` E I / L².
fn cantilever(kind: ElementKind, f: Formulation, n: [usize; 3], k: f64) -> (f64, f64) {
    let (e, l, h) = (1e4, 10.0, 0.5);
    let mut g = grid(n, kind, |x| [l * x[0], h * x[1], h * x[2]]);
    g.define(iso(e, 0.0), None, f, Procedure::NonlinearStatic(NonlinearStatic::default()));
    g.fixed("root", |x| near(x[0], 0.0));
    g.face_set("tip", |x| near(x[0], 1.0));
    let p = k * e * h.powi(4) / 12.0 / (l * l);
    g.load("push", Load::Traction { set: "tip".into(), vector: [0.0, 0.0, -p / (h * h)] });
    let r = solve_nonlinear(&g.model, Some("Step"), &Limits::default()).unwrap();
    let tip = g.nodes_where(|x| near(x[0], 1.0) && near(x[1], 0.0) && near(x[2], 0.5))[0];
    let u = r.displacement[r.nodes.binary_search(&tip).unwrap()];
    (-u[2] / l, -u[0] / l)
}

/// The bending strain reaches 15 % at the largest load, which the elastica leaves out, as it does shear.
#[test]
fn solids_bend_far_as_the_elastica() {
    for (name, kind, f, n) in [("tet10", ElementKind::Tet10, full(), [20, 1, 1]), ("hex20", ElementKind::Hex20, full(), [20, 1, 1])] {
        for (k, v, h) in [(1.0, 0.301721, 0.056433), (5.0, 0.713792, 0.387628), (10.0, 0.810609, 0.554996)] {
            let (down, along) = cantilever(kind, f, n, k);
            eprintln!(
                "elastica {name} k {k}: down {down:.5} ({:+.2} %), along {along:.5} ({:+.2} %)",
                100.0 * (down / v - 1.0),
                100.0 * (along / h - 1.0)
            );
            assert!((down / v - 1.0).abs() < 0.01 && (along / h - 1.0).abs() < 0.01, "{name} k {k}: {down}, {along}");
        }
    }
}

/// The tip force of a cantilever 200 × 10 × 10 of a perfectly plastic steel (yield stress 250) at 4.5 times
/// its first yield's deflection, over M_p / L = 312.5. The root is a plane of symmetry held on average.
fn plastic_hinge(kind: ElementKind, f: Formulation, n: [usize; 3]) -> f64 {
    let mut g = grid(n, kind, |x| [200.0 * x[0], 10.0 * x[1], 10.0 * x[2] - 5.0]);
    let step = NonlinearStatic { nonlinear_geometry: false, ..NonlinearStatic::default() };
    g.define(iso(2e5, 0.3), None, f, Procedure::NonlinearStatic(step));
    let steel = Material {
        elastic: Some(iso(2e5, 0.3)),
        plastic: Some(Plastic::Bilinear { yield_stress: 250.0, hardening_modulus: 0.0, hardening: Hardening::Isotropic }),
        ..Material::default()
    };
    g.model.replace_material("Mat", steel).unwrap();
    g.symmetry("root", Symmetry::X, |x| near(x[0], 0.0));
    let hold = |g: &mut Grid, name: &str, values| {
        g.bc(&format!("{name}_bc"), BoundaryCondition::Displacement { target: Target::ReferencePoint(name.into()), values });
    };
    g.couple_faces("Root", [0.0, 5.0, 0.0], CouplingKind::Distributing, &[1, 2, 3, 4, 5, 6], |x| near(x[0], 0.0));
    hold(&mut g, "Root", [None, Some(0.0), Some(0.0), Some(0.0), None, None]);
    g.couple_faces("Tip", [200.0, 5.0, 0.0], CouplingKind::Distributing, &[1, 2, 3, 4, 5, 6], |x| near(x[0], 1.0));
    hold(&mut g, "Tip", [None, None, Some(-15.0), None, None, None]);
    let r = solve_nonlinear(&g.model, Some("Step"), &Limits::default()).unwrap();
    let tip = r.reference_points.iter().find(|p| p.name == "Tip").unwrap();
    tip.reaction[2] / -312.5
}

/// A solid's collapse load lies above the beam's hinge: refined, it settles 3.1 % above.
#[test]
fn solids_yield_through_a_bent_section_at_its_plastic_moment() {
    for (name, kind, f) in [("tet10", ElementKind::Tet10, full()), ("hex8 incompatible", ElementKind::Hex8, incompatible())] {
        let over = plastic_hinge(kind, f, [40, 2, 4]);
        eprintln!("plastic hinge {name}: {over:.4} of M_p / L");
        assert!((over - 1.031).abs() < 0.015, "{name}: {over}");
    }
}
