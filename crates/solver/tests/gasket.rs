//! A gasket material in nonlinear static steps (`Material::gasket`): one pressed piece against its own two curves, by
//! hand, in every solid element and on a ring, pushed by a pressure and moved by a distance.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use common::*;
use fieldcraft_model::*;
use fieldcraft_solver::{Limits, solve_nonlinear};

/// Pressure at the closures 0.02, 0.06, 0.1; E_G 1000 from 10 and 5000 from 50.
fn gasket() -> Material {
    Material {
        elastic: Some(Elastic::Isotropic { young: 300.0, poisson: 0.25 }),
        gasket: Some(Gasket {
            normal: [0.0, 0.0, 1.0],
            loading: vec![
                GasketPoint { strain: 0.02, stress: 4.0 },
                GasketPoint { strain: 0.06, stress: 20.0 },
                GasketPoint { strain: 0.1, stress: 50.0 },
            ],
            unloading: vec![GasketUnloading { stress: 10.0, modulus: 1000.0 }, GasketUnloading { stress: 50.0, modulus: 5000.0 }],
        }),
        ..Material::default()
    }
}

/// Closure over thickness when the pressures of `path` act one after the other, by hand from the two curves.
fn closures(path: &[f64]) -> Vec<f64> {
    let first = |p: f64| {
        if p <= 4.0 {
            p / 200.0
        } else if p <= 20.0 {
            0.02 + (p - 4.0) / 400.0
        } else {
            0.06 + (p - 20.0) / 750.0
        }
    };
    let stiff = |p: f64| 1000.0 + 100.0 * (p.clamp(10.0, 50.0) - 10.0);
    let mut top = 0.0f64;
    path.iter()
        .map(|p| {
            top = top.max(*p);
            first(top) - (top - p) / stiff(top)
        })
        .collect()
}

/// A piece 10 × 10 × 2 on a fixed face: pressed, let go and pressed further, three times. Each closure and pressure is
/// that of the curves, in bricks, tetrahedra and wedges.
#[test]
fn a_pressed_piece_follows_its_two_curves() {
    let path = [12.0, 6.0, 12.0, 35.0, 17.5, 65.0, 30.0];
    let want = closures(&path);
    for (k, v) in [0.04, 0.035, 0.04, 0.08, 0.075, 0.12, 0.113].into_iter().enumerate() {
        assert!((want[k] - v).abs() < 1e-12);
    }
    for kind in [ElementKind::Hex8, ElementKind::Hex20, ElementKind::Tet4, ElementKind::Tet10, ElementKind::Wedge6] {
        let n = path.len() as f64;
        let most = 65.0;
        let steps = NonlinearStatic {
            nonlinear_geometry: false,
            load_path: Some(std::iter::once([0.0, 0.0]).chain((1u32..).zip(path).map(|(k, p)| [f64::from(k) / n, p / most])).collect()),
            initial_increment: 0.5 / n,
            max_increment: 0.5 / n,
            ..NonlinearStatic::default()
        };
        let mut g = grid([2, 2, 1], kind, |[x, y, z]| [10.0 * x, 10.0 * y, 2.0 * z]);
        g.define(iso(300.0, 0.25), None, full(), Procedure::NonlinearStatic(steps));
        g.model.replace_material("Mat", gasket()).unwrap();
        g.fixed("down", |x| near(x[2], 0.0));
        g.face_set("up", |x| near(x[2], 1.0));
        g.load("press", Load::Pressure { set: "up".into(), magnitude: most });
        let r = solve_nonlinear(&g.model, Some("Step"), &Limits::default()).unwrap();
        let top = r.nodes.iter().position(|l| g.model.node(*l).unwrap().xyz == [10.0, 10.0, 2.0]).unwrap();
        let mut k = 0;
        for f in r.nonlinear.as_ref().unwrap().frames.iter().skip(1) {
            if k < path.len() && (f.load_factor * most - path[k]).abs() < 1e-9 {
                let closed = -f.displacement[top][2] / 2.0;
                assert!((closed - want[k]).abs() < 1e-10, "{kind:?} at {}: {closed}, not {}", path[k], want[k]);
                k += 1;
            }
        }
        assert_eq!(k, path.len(), "{kind:?}");
        assert!(r.stress.iter().all(|s| (s[2] + 30.0).abs() < 1e-6), "{kind:?}");
    }
}

/// Where the law does not act it is refused or named, never left out in silence.
#[test]
fn a_gasket_is_refused_or_named_where_its_law_does_not_act() {
    let piece = |procedure: Procedure, formulation: Formulation| {
        let mut g = grid([1, 1, 1], ElementKind::Hex8, |x| x);
        g.define(iso(300.0, 0.25), None, formulation, procedure);
        g.model.replace_material("Mat", gasket()).unwrap();
        g.fixed("down", |x| near(x[2], 0.0));
        g.face_set("up", |x| near(x[2], 1.0));
        g.load("press", Load::Pressure { set: "up".into(), magnitude: 1.0 });
        g.model
    };
    let small = NonlinearStatic { nonlinear_geometry: false, ..NonlinearStatic::default() };
    let hybrid = Formulation { hybrid: true, ..full() };
    for (model, what) in [
        (piece(Procedure::NonlinearStatic(NonlinearStatic::default()), full()), "switch nonlinear geometry off"),
        (piece(Procedure::NonlinearStatic(small), hybrid), "gasket"),
    ] {
        let e = solve_nonlinear(&model, Some("Step"), &Limits::default()).unwrap_err().to_string();
        assert!(e.contains(what), "{e}");
    }
    let r = fieldcraft_solver::solve_static(&piece(Procedure::Static {}, full()), Some("Step"), &Limits::default()).unwrap();
    assert!(r.warnings.iter().any(|w| w.contains("gasket")), "{:?}", r.warnings);
}
