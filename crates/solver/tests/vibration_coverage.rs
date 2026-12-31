//! A slender cantilever that is shaken, struck and rattled, in every element that can bend: the forced
//! vibration of solids, shells and beams against the closed forms of the Euler–Bernoulli beam.
//!
//! - **Harmonic** end force F cos ωt: the end moves by F / (E I k³) · (sin λ cosh λ − cos λ sinh λ) /
//!   (1 + cos λ cosh λ), λ = k L, k⁴ = ρ A ω² / (E I) (K. F. Graff, *Wave Motion in Elastic Solids*, Dover
//!   1991, §3.2: the general solution with v = v′ = 0 at the root, M = 0 and V = F at the end).
//! - **Sudden** end force F: Σ 4 F / (ρ A L ωₙ²) (1 − cos ωₙ t), since a mode's end value is 2 / √(ρ A L)
//!   (R. R. Craig, A. J. Kurdila, *Fundamentals of Structural Dynamics*, 2nd ed., 2006, §11, §13).
//! - **Random** shaking of the root by a white acceleration spectrum S with damping ζ: each mode moves as an
//!   oscillator of the same frequency by Miles' equation, σ² = π f S / (4 ζ) / (2 π f)⁴, times its end value
//!   and participation 4 σₙ / λₙ; the modes lie far apart, so their squares add.

mod common;

use common::*;
use fieldcraft_model::*;
use fieldcraft_solver::{
    FrequencyOptions, HarmonicOptions, ImplicitDynamicOptions, Limits, MassKind, PsdDamping, PsdInput, PsdInterpolation, solve_frequency,
    solve_harmonic, solve_implicit_dynamic, solve_psd,
};
use std::f64::consts::PI;

const E: f64 = 1000.0;
const L: f64 = 50.0;
/// λₙ and σₙ of a clamped–free beam.
const BEAM: [(f64, f64); 5] = [
    (1.875_104_068_7, 0.734_095_514),
    (4.694_091_133_0, 1.018_467_319),
    (7.854_757_438_2, 0.999_224_497),
    (10.995_540_734_9, 1.000_033_553),
    (14.137_168_391_0, 0.999_998_550),
];

/// ωₙ = λ² / L² √(E I / (ρ A)) of the section 1 × 1 with ρ = 1.
fn omega(lambda: f64) -> f64 {
    lambda * lambda / (L * L) * (E / 12.0).sqrt()
}

/// The cantilever along X, 50 × 1 × 1 (of shells 1 thick), clamped by the set `root`, with a total force F = 1
/// along Z on its end as the load `push`; and the nodes of its end.
fn cantilever(kind: ElementKind, formulation: Formulation, n: [usize; 3]) -> (Model, Vec<u32>) {
    let mut m = match kind {
        ElementKind::Quad4 => {
            let mut m = Model::default();
            for i in 0..=n[0] {
                for j in 0..2 {
                    m.set_node((1 + 2 * i + j) as u32, [L * i as f64 / n[0] as f64, j as f64, 0.0]).unwrap();
                }
            }
            for i in 0..n[0] as u32 {
                m.set_element(i + 1, kind, vec![2 * i + 1, 2 * i + 3, 2 * i + 4, 2 * i + 2]).unwrap();
            }
            m
        }
        ElementKind::Beam2 | ElementKind::Beam3 => {
            let per = if kind == ElementKind::Beam3 { 2 } else { 1 };
            let mut m = Model::default();
            for i in 0..=per * n[0] {
                m.set_node(1 + i as u32, [L * i as f64 / (per * n[0]) as f64, 0.0, 0.0]).unwrap();
            }
            for i in 0..n[0] as u32 {
                let first = 1 + per as u32 * i;
                m.set_element(i + 1, kind, if per == 2 { vec![first, first + 2, first + 1] } else { vec![first, first + 1] }).unwrap();
            }
            m
        }
        _ => grid(n, kind, |x| [L * x[0], x[1], x[2]]).model,
    };
    let section = match kind {
        ElementKind::Quad4 => SectionKind::Shell { thickness: 1.0, offset: 0.0, points: 5 },
        ElementKind::Beam2 | ElementKind::Beam3 => {
            SectionKind::Beam { profile: BeamProfile::Rectangle { width: 1.0, height: 1.0 }, orientation: [0.0, 1.0, 0.0] }
        }
        _ => SectionKind::Solid {},
    };
    m.add_set("all", Set { elements: m.elements().keys().copied().collect(), ..Set::default() }).unwrap();
    m.add_material("Mat", Material { elastic: Some(iso(E, 0.0)), density: Some(1.0), ..Material::default() }).unwrap();
    m.add_section("beam", Section { set: "all".into(), material: "Mat".into(), kind: section, formulation, reference_point: None }).unwrap();
    let at = |x: f64| m.nodes().iter().filter(|(_, p)| (p.xyz[0] - x).abs() < 1e-9).map(|(l, _)| *l).collect::<Vec<u32>>();
    let (root, tip) = (at(0.0), at(L));
    m.add_set("root", Set { nodes: root, ..Set::default() }).unwrap();
    m.add_set("tip", Set { nodes: tip.clone(), ..Set::default() }).unwrap();
    m.add_boundary_condition("clamp", BoundaryCondition::Fixed { target: Target::Set("root".into()) }).unwrap();
    let target = Target::Set("tip".into());
    m.add_load("push", Load::Force { target, vector: [0.0, 0.0, 1.0], distribution: Distribution::Total }).unwrap();
    (m, tip)
}

fn step(m: &mut Model, name: &str, procedure: Procedure, loaded: bool) {
    let mut s = Step::new(name, procedure);
    s.boundary_conditions.insert("clamp".into());
    if loaded {
        s.loads.insert("push".into());
    }
    m.add_step(s, None).unwrap();
}

fn mean(values: &[[f64; 3]], nodes: &[u32], of: &[u32]) -> f64 {
    of.iter().map(|n| values[nodes.binary_search(n).unwrap()][2]).sum::<f64>() / of.len() as f64
}

fn cases() -> Vec<(&'static str, ElementKind, Formulation, [usize; 3])> {
    vec![
        ("tet10", ElementKind::Tet10, full(), [25, 1, 1]),
        ("hex20", ElementKind::Hex20, full(), [25, 1, 1]),
        ("hex20 reduced", ElementKind::Hex20, reduced(), [25, 2, 2]),
        ("hex8 incompatible", ElementKind::Hex8, incompatible(), [50, 1, 1]),
        ("quad4 shell", ElementKind::Quad4, full(), [50, 1, 1]),
        ("beam2", ElementKind::Beam2, full(), [25, 1, 1]),
        ("beam3", ElementKind::Beam3, full(), [12, 1, 1]),
    ]
}

/// Below the first mode, between the first and the second, and between the second and the third.
#[test]
fn a_shaken_cantilever_follows_the_beams_closed_form() {
    for (name, kind, formulation, n) in cases() {
        for lambda in [1.2f64, 3.0, 6.0] {
            let (mut m, tip) = cantilever(kind, formulation, n);
            let f = omega(lambda) / (2.0 * PI);
            step(&mut m, "Shake", Procedure::Harmonic(Harmonic::new(f, f, 1)), true);
            let r = solve_harmonic(&m, Some("Shake"), &HarmonicOptions { mass: MassKind::Consistent }, &Limits::default()).unwrap();
            let got = mean(&r.frames[0].displacement, &r.nodes, &tip);
            let k = lambda / L;
            let exact = (lambda.sin() * lambda.cosh() - lambda.cos() * lambda.sinh()) / (1.0 + lambda.cos() * lambda.cosh()) / (E / 12.0 * k.powi(3));
            eprintln!("shaken {name} λ {lambda}: {got:.4} against {exact:.4} ({:+.2} %)", 100.0 * (got / exact - 1.0));
            // Shear and the depth's own inertia, which the beam leaves out, grow with the frequency.
            assert!((got / exact - 1.0).abs() < 0.01, "{name} λ {lambda}: {got} against {exact}");
        }
    }
}

#[test]
fn a_struck_cantilever_swings_as_the_beams_modes_add_up() {
    let period = 2.0 * PI / omega(BEAM[0].0);
    for (name, kind, formulation, n) in cases() {
        let (mut m, _) = cantilever(kind, formulation, n);
        let h = period / 200.0;
        let run = ImplicitDynamic { history_interval: Some(h), history_nodes: Some("tip".into()), ..ImplicitDynamic::new(period, h) };
        step(&mut m, "Strike", Procedure::ImplicitDynamic(run), true);
        let r = solve_implicit_dynamic(&m, Some("Strike"), &ImplicitDynamicOptions::default(), &Limits::default()).unwrap();
        let exact = |t: f64| BEAM.iter().map(|(l, _)| 4.0 / (L * omega(*l).powi(2)) * (1.0 - (omega(*l) * t).cos())).sum::<f64>();
        let worst = r.history.time.iter().zip(&r.history.displacement).map(|(t, d)| {
            let z = d.iter().map(|x| x[2]).sum::<f64>() / d.len() as f64;
            (z - exact(*t)).abs() / exact(period / 2.0)
        });
        let worst = worst.fold(0.0, f64::max);
        eprintln!("struck {name}: at most {:.2} % of the largest movement {:.3} off, at any time", 100.0 * worst, exact(period / 2.0));
        assert!(worst < 0.01, "{name}: {worst}");
    }
}

#[test]
fn a_rattled_cantilever_moves_as_miles_equation_says_mode_by_mode() {
    let (zeta, s0) = (0.02, 1e-6);
    let squares = BEAM.iter().map(|(l, s)| {
        let f = omega(*l) / (2.0 * PI);
        (4.0 * s / l).powi(2) * PI * f * s0 / (4.0 * zeta) / (2.0 * PI * f).powi(4)
    });
    let exact = squares.sum::<f64>().sqrt();
    for (name, kind, formulation, n) in cases() {
        let (mut m, tip) = cantilever(kind, formulation, n);
        step(&mut m, "Modes", Procedure::Frequency { modes: 8, min_hz: None, max_hz: None }, false);
        let modes = solve_frequency(&m, Some("Modes"), &FrequencyOptions { mass: MassKind::Consistent, shift: None }, &Limits::default()).unwrap();
        let input = PsdInput {
            direction: [0.0, 0.0, 1.0],
            damping: PsdDamping::Uniform(zeta),
            table: vec![[1e-4, s0], [100.0, s0]],
            interpolation: PsdInterpolation::LogLog,
            max_modes: None,
        };
        let r = solve_psd(&m, &modes, &input, &Limits::default()).unwrap();
        let got = mean(&r.displacement_1sigma, &r.nodes, &tip);
        eprintln!("rattled {name}: {got:.6e} against {exact:.6e} ({:+.2} %)", 100.0 * (got / exact - 1.0));
        assert!((got / exact - 1.0).abs() < 0.005, "{name}: {got} against {exact}");
    }
}
