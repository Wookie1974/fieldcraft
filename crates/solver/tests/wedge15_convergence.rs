//! Quadratic wedges (wedge15) against exact solutions: a manufactured cubic harmonic
//! displacement (div u = 0 and Δu = 0, so Navier's homogeneous elastic equation holds exactly)
//! converges at the third order of a quadratic element, and a cantilever's tip deflection
//! matches Timoshenko beam theory (Timoshenko and Goodier, Theory of Elasticity, 3rd ed., §21).
mod common;

use common::{full, grid, iso, near};
use fieldcraft_model::{BoundaryCondition, ElementKind, Load, Procedure, Set, Target};
use fieldcraft_solver::{Limits, solve_static};

fn field([x, y, _]: [f64; 3]) -> [f64; 3] {
    [x * x * x - 3.0 * x * y * y, y * y * y - 3.0 * x * x * y, 0.0]
}

/// The RMS nodal displacement error of the cubic harmonic on `n` cells per direction (two
/// wedges per cell), the boundary held at the exact field, the interior distorted.
fn harmonic_error(n: usize) -> f64 {
    let mut g = grid([n, n, n], ElementKind::Wedge15, |p| {
        let b = (std::f64::consts::PI * p[0]).sin() * (std::f64::consts::PI * p[1]).sin() * (std::f64::consts::PI * p[2]).sin();
        [p[0] + 0.05 * b, p[1] - 0.04 * b, p[2] + 0.03 * b]
    });
    g.define(iso(1000.0, 0.25), None, full(), Procedure::Static {});
    for label in g.nodes_where(|p| p.iter().any(|v| near(*v, 0.0) || near(*v, 1.0))) {
        let name = format!("boundary_{label}");
        let u = field(g.model.node(label).unwrap().xyz);
        g.model.add_set(&name, Set { nodes: vec![label], ..Default::default() }).unwrap();
        g.bc(
            &name,
            BoundaryCondition::Displacement { target: Target::Set(name.clone()), values: [Some(u[0]), Some(u[1]), Some(u[2]), None, None, None] },
        );
    }
    let result = solve_static(&g.model, Some("Step"), &Limits::default()).unwrap();
    let sum: f64 = result
        .nodes
        .iter()
        .zip(&result.displacement)
        .map(|(&label, u)| {
            let exact = field(g.model.node(label).unwrap().xyz);
            (0..3).map(|k| (u[k] - exact[k]).powi(2)).sum::<f64>()
        })
        .sum();
    (sum / result.nodes.len() as f64).sqrt()
}

/// Halving h approaches the eightfold error reduction of a quadratic element on the smooth
/// cubic field (the coarsest step, with the distortion still unresolved, a little less).
#[test]
fn quadratic_wedges_converge_at_the_third_order() {
    let errors: Vec<f64> = [2, 4, 8].map(harmonic_error).to_vec();
    let ratios: Vec<f64> = errors.windows(2).map(|e| e[0] / e[1]).collect();
    eprintln!("wedge15 RMS displacement errors {errors:?}, ratios {ratios:?}");
    assert!(ratios[0] > 5.0 && ratios[1] > 7.0, "{errors:?}");
}

/// A 10 × 1 × 1 cantilever under an end shear: the tip deflection within 1 % of Timoshenko's
/// P L³ / 3EI + P L / κGA (κ = 5/6) on 20 × 2 × 2 cells, as hex20 is.
#[test]
fn a_wedge15_cantilever_matches_timoshenko() {
    let (l, b, h, young, p) = (10.0f64, 1.0f64, 1.0f64, 1000.0, 1.0);
    let exact = p * l.powi(3) / (3.0 * young * b * h.powi(3) / 12.0) + p * l / (5.0 / 6.0 * young / 2.0 * b * h);
    let mut g = grid([20, 2, 2], ElementKind::Wedge15, |q| [l * q[0], b * q[1], h * q[2]]);
    g.define(iso(young, 0.0), None, full(), Procedure::Static {});
    g.fixed("root", |q| near(q[0], 0.0));
    g.face_set("end", |q| near(q[0], 1.0));
    g.load("shear", Load::Traction { set: "end".into(), vector: [0.0, 0.0, -p / (b * h)] });
    let r = solve_static(&g.model, Some("Step"), &Limits::default()).unwrap();
    let end = g.nodes_where(|q| near(q[0], 1.0));
    let tip = -end.iter().map(|n| r.displacement[r.nodes.iter().position(|x| x == n).unwrap()][2]).sum::<f64>() / end.len() as f64;
    eprintln!("wedge15 cantilever tip {tip:.5} vs Timoshenko {exact:.5}");
    assert!((tip - exact).abs() / exact < 0.01, "{tip} vs {exact}");
    // The end shear is held at the root.
    assert!((r.reaction_total[2] - p).abs() < 1e-9, "{:?}", r.reaction_total);
}
