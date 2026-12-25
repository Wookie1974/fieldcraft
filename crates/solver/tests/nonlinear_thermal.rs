//! Thermal strain in nonlinear static steps against closed forms: free expansion and a fully
//! constrained heated block at finite strain (the multiplicative split F = F_m F_θ), a heated
//! bar held at its ends past yield at small strain (the additive split), the linear limit
//! against the linear solver, and a step's own heat conduction feeding its temperatures.

mod common;

use common::*;
use fieldcraft_model::*;
use fieldcraft_solver::{Limits, StaticResult, solve_nonlinear, solve_static};

fn expanding(g: &mut Grid, e: f64, nu: f64, alpha: f64, hyperelastic: Option<Hyperelastic>, plastic: Option<Plastic>) {
    let thermal = Thermal {
        expansion: Some(Directional::Isotropic(alpha)),
        reference_temperature: 20.0,
        conductivity: Some(Directional::Isotropic(45.0)),
        ..Thermal::default()
    };
    let m = Material { elastic: Some(iso(e, nu)), hyperelastic, plastic, thermal: Some(thermal), ..Material::default() };
    g.model.replace_material("Mat", m).unwrap();
}

fn heat_all(g: &mut Grid, value: f64) {
    g.node_set("everything", |_| true);
    g.load("heat", Load::Temperature { target: Target::Set("everything".into()), value });
}

fn solve(g: &Grid) -> StaticResult {
    solve_nonlinear(&g.model, Some("Step"), &Limits::default()).unwrap()
}

fn symmetric(g: &mut Grid) {
    g.symmetry("x0", Symmetry::X, |x| near(x[0], 0.0));
    g.symmetry("y0", Symmetry::Y, |x| near(x[1], 0.0));
    g.symmetry("z0", Symmetry::Z, |x| near(x[2], 0.0));
}

/// A free neo-Hookean cube heated by 200 with α = 10⁻³ grows by the thermal stretch 1.2 along
/// every edge, stress-free; held on all six faces it takes the pressure of the mechanical
/// volume ratio ϑ⁻³: σ = κ (ϑ⁻³ − 1), full and hybrid elements.
#[test]
fn finite_strain_free_and_constrained_expansion() {
    let (e, nu, alpha) = (10.0, 0.3, 1e-3);
    let kappa = e / (3.0 * (1.0 - 2.0 * nu));
    let theta: f64 = 1.0 + alpha * 200.0;
    for formulation in [Formulation::default(), Formulation { hybrid: true, ..Formulation::default() }] {
        let mut g = grid([2, 2, 2], ElementKind::Hex20, |x| x);
        g.define(iso(e, nu), None, formulation, Procedure::NonlinearStatic(NonlinearStatic::default()));
        expanding(&mut g, e, nu, alpha, Some(Hyperelastic::NeoHookean {}), None);
        symmetric(&mut g);
        heat_all(&mut g, 220.0);
        let r = solve(&g);
        for (label, u) in r.nodes.iter().zip(&r.displacement) {
            let x = g.model.node(*label).unwrap().xyz;
            assert!((0..3).all(|k| (u[k] - (theta - 1.0) * x[k]).abs() < 1e-9), "{formulation:?} node {label}: {u:?}");
        }
        assert!(r.stress.iter().flatten().all(|s| s.abs() < 1e-9 * kappa), "{formulation:?}: {:?}", r.stress[0]);
        assert!((r.elements[0].points[0].strain[0] - theta.ln()).abs() < 1e-9, "the total logarithmic strain");

        g.symmetry("x1", Symmetry::X, |x| near(x[0], 1.0));
        g.symmetry("y1", Symmetry::Y, |x| near(x[1], 1.0));
        g.symmetry("z1", Symmetry::Z, |x| near(x[2], 1.0));
        let r = solve(&g);
        let want = kappa * (theta.powi(-3) - 1.0);
        for s in &r.stress {
            assert!((0..3).all(|k| (s[k] - want).abs() < 1e-9 * kappa) && s[3].abs() < 1e-9 * kappa, "{formulation:?}: {s:?} vs {want}");
        }
        eprintln!("{formulation:?}: constrained σ = {:.9} (closed form {want:.9})", r.stress[0][0]);
    }
}

/// A steel bar held axially at both ends (lateral faces free) and heated at small strain: the
/// mechanical strain is −αΔT, so the stress is −EαΔT until it yields, then
/// −(σ_y + E_t (αΔT − σ_y/E)) with linear hardening.
#[test]
fn small_strain_heated_bar_held_at_its_ends_yields() {
    let (e, nu, alpha, y0, h) = (200_000.0, 0.3, 1.2e-5, 250.0, 2000.0);
    let small = NonlinearStatic { nonlinear_geometry: false, ..NonlinearStatic::default() };
    let plastic = Plastic::Bilinear { yield_stress: y0, hardening_modulus: h, hardening: Hardening::Isotropic };
    let et = e * h / (e + h);
    for (dt, want) in [(80.0, -e * alpha * 80.0), (300.0, -(y0 + et * (alpha * 300.0 - y0 / e)))] {
        let mut g = grid([4, 1, 1], ElementKind::Hex8, |x| [4.0 * x[0], x[1], x[2]]);
        g.define(iso(e, nu), None, Formulation::default(), Procedure::NonlinearStatic(small.clone()));
        expanding(&mut g, e, nu, alpha, None, Some(plastic.clone()));
        symmetric(&mut g);
        g.symmetry("x1", Symmetry::X, |x| near(x[0], 1.0));
        heat_all(&mut g, 20.0 + dt);
        let r = solve(&g);
        for s in &r.stress {
            assert!((s[0] - want).abs() < 1e-8 * want.abs() && s[1].abs() < 1e-8 * want.abs(), "ΔT = {dt}: {s:?} vs {want}");
        }
        eprintln!("ΔT = {dt}: σ = {:.6} (closed form {want:.6})", r.stress[0][0]);
    }
}

/// Without nonlinear geometry an elastic model is the linear solution, thermal strain
/// included; a step's own temperature boundary conditions give its temperatures by conduction,
/// as in the linear coupled step.
#[test]
fn thermal_linear_limit_and_conducted_temperatures() {
    let (e, nu, alpha) = (200_000.0, 0.3, 1.2e-5);
    let build = |procedure: Procedure, plastic: Option<Plastic>, conducted: bool| {
        let mut g = grid([6, 1, 2], ElementKind::Hex20, |q| [6.0 * q[0], q[1], q[2]]);
        g.define(iso(e, nu), None, Formulation::default(), procedure);
        expanding(&mut g, e, nu, alpha, None, plastic);
        g.fixed("root", |q| near(q[0], 0.0));
        if conducted {
            g.node_set("cold", |q| near(q[0], 0.0));
            g.bc("cold_t", BoundaryCondition::Temperature { target: Target::Set("cold".into()), value: 20.0 });
            g.node_set("hot", |q| near(q[0], 1.0));
            g.bc("hot_t", BoundaryCondition::Temperature { target: Target::Set("hot".into()), value: 320.0 });
        } else {
            // Hot on top, cold below: the bar bends.
            g.node_set("top", |q| near(q[2], 1.0));
            g.load("hot", Load::Temperature { target: Target::Set("top".into()), value: 120.0 });
        }
        g
    };
    let small = Procedure::NonlinearStatic(NonlinearStatic { nonlinear_geometry: false, ..NonlinearStatic::default() });
    let linear = solve_static(&build(Procedure::Static {}, None, false).model, None, &Limits::default()).unwrap();
    let r = solve(&build(small.clone(), None, false));
    let scale = linear.displacement.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
    for (a, b) in r.displacement.iter().zip(&linear.displacement) {
        assert!((0..3).all(|k| (a[k] - b[k]).abs() < 1e-9 * scale), "{a:?} vs {b:?}");
    }
    for (a, b) in r.stress.iter().zip(&linear.stress) {
        assert!((0..6).all(|k| (a[k] - b[k]).abs() < 1e-6 * e * alpha * 100.0), "{a:?} vs {b:?}");
    }
    // Conducted: T linear in x from 20 to 320 over a bar fixed at its cold end; the step's
    // temperature conditions are solved first, as the coupled linear step does, and a plastic
    // material that stays below yield gives that step's solution.
    let plastic = Plastic::Bilinear { yield_stress: 250.0, hardening_modulus: 0.0, hardening: Hardening::Isotropic };
    let r = solve(&build(small, Some(plastic), true));
    let coupled = solve_static(&build(Procedure::CoupledTemperatureDisplacement {}, None, true).model, None, &Limits::default()).unwrap();
    let largest = coupled.von_mises.iter().fold(0.0f64, |m, v| m.max(*v));
    assert!(largest < 250.0 && largest > 1.0, "{largest}");
    let scale = coupled.displacement.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
    for (a, b) in r.displacement.iter().zip(&coupled.displacement) {
        assert!((0..3).all(|k| (a[k] - b[k]).abs() < 1e-8 * scale), "{a:?} vs {b:?}");
    }
    assert!(r.elements.iter().flat_map(|e| &e.plastic_strain).all(|p| *p == 0.0));
    // Both ways of giving temperatures at once is refused.
    let mut both = build(Procedure::NonlinearStatic(NonlinearStatic::default()), None, true);
    heat_all(&mut both, 50.0);
    let err = solve_nonlinear(&both.model, None, &Limits::default()).unwrap_err().to_string();
    assert!(err.contains("both by temperature loads and by heat conditions"), "{err}");
}

const COLD: f64 = 300.0;
const HOT: f64 = 700.0;

/// The hardening curves at 300 K and 700 K (MPa), with points at different plastic strains.
fn curves() -> [Vec<HardeningPoint>; 2] {
    let curve = |p: &[(f64, f64)]| p.iter().map(|&(strain, stress)| HardeningPoint { strain, stress }).collect();
    [curve(&[(0.0, 250.0), (0.02, 330.0), (0.1, 410.0)]), curve(&[(0.0, 130.0), (0.05, 180.0), (0.1, 200.0)])]
}

/// A material of E = 200 GPa (in MPa) without expansion, whose hardening is `table` or, with
/// temperatures, `over`; stress-free at 300 K.
fn hardening(table: Vec<HardeningPoint>, over: Vec<HardeningCurve>) -> Material {
    let tables = TemperatureDependent { hardening: over, ..TemperatureDependent::default() };
    Material {
        elastic: Some(iso(200_000.0, 0.3)),
        plastic: Some(Plastic::Table { points: table }),
        thermal: Some(Thermal { conductivity: Some(Directional::Isotropic(45.0)), reference_temperature: COLD, ..Thermal::default() }),
        temperature_dependent: (!tables.is_empty()).then_some(tables),
        ..Material::default()
    }
}

fn both() -> Vec<HardeningCurve> {
    let [cold, hot] = curves();
    vec![HardeningCurve { temperature: COLD, points: cold }, HardeningCurve { temperature: HOT, points: hot }]
}

/// A cube on three symmetry planes pulled to the strain `strain` along X, at `temperature`.
fn pulled(kind: ElementKind, formulation: Formulation, step: NonlinearStatic, m: Material, strain: f64, temperature: Option<f64>) -> Grid {
    let mut g = grid([1, 1, 1], kind, |x| x);
    g.define(iso(1.0, 0.3), None, formulation, Procedure::NonlinearStatic(step));
    g.model.replace_material("Mat", m).unwrap();
    symmetric(&mut g);
    g.node_set("x1", |x| near(x[0], 1.0));
    g.bc("pull", BoundaryCondition::Displacement { target: Target::Set("x1".into()), values: [Some(strain), None, None, None, None, None] });
    if let Some(t) = temperature {
        heat_all(&mut g, t);
    }
    g
}

/// The uniaxial stress at total strain `strain` on the curve `y`, linear between the plastic strains
/// `knots`: σ = y(ε_p) with ε = σ/E + ε_p, solved on each segment.
fn uniaxial_stress(strain: f64, knots: &[f64], y: impl Fn(f64) -> f64) -> f64 {
    let e = 200_000.0;
    for w in knots.windows(2) {
        let (a, b) = (w[0], w[1]);
        let h = (y(b) - y(a)) / (b - a);
        let ep = (e * strain - y(a) + h * a) / (e + h);
        if ep <= b {
            return y(a) + h * (ep - a);
        }
    }
    y(knots[knots.len() - 1])
}

fn on(curve: &[HardeningPoint], ep: f64) -> f64 {
    let w = curve.windows(2).find(|w| ep <= w[1].strain).unwrap();
    w[0].stress + (w[1].stress - w[0].stress) * (ep - w[0].strain) / (w[1].strain - w[0].strain)
}

/// Issue #1787's check: a plastic bar follows the two input curves at their temperatures, their
/// average half-way, and an end curve beyond them, whatever the element; heated as it is pulled, its
/// yield stress falls while it flows, so one increment and ten end on the same curve.
#[test]
fn hardening_follows_the_curves_at_their_temperatures_and_between_them() {
    let [cold, hot] = curves();
    let knots = [0.0, 0.02, 0.05, 0.1];
    let hybrid = Formulation { hybrid: true, ..Formulation::default() };
    let mut elements = variants();
    elements.push((ElementKind::Hex8, hybrid, "hex8 hybrid"));
    for (kind, formulation, name) in elements {
        for increments in [1.0, 0.1] {
            let small =
                NonlinearStatic { nonlinear_geometry: false, initial_increment: increments, max_increment: increments, ..NonlinearStatic::default() };
            for (temperature, share) in [(COLD, 0.0), (HOT, 1.0), (500.0, 0.5), (900.0, 1.0)] {
                for strain in [0.0005, 0.01, 0.04, 0.08] {
                    let m = hardening(cold.clone(), both());
                    let r = solve(&pulled(kind, formulation, small.clone(), m, strain, Some(temperature)));
                    let want = uniaxial_stress(strain, &knots, |ep| (1.0 - share) * on(&cold, ep) + share * on(&hot, ep)).min(200_000.0 * strain);
                    for s in &r.stress {
                        assert!(
                            (s[0] - want).abs() < 1e-6 * want && s[1].abs() < 1e-6 * want,
                            "{name} {temperature} K ε = {strain}: {s:?} vs {want}"
                        );
                    }
                    assert_eq!(r.table_ranges.len(), usize::from(temperature > HOT), "{name}: {:?}", r.table_ranges);
                }
            }
        }
    }
}

/// Pulled cold into plastic flow and then heated at a held length: the stress falls to the hot curve,
/// by plastic flow alone (the next step continues from the first).
#[test]
fn heating_a_held_bar_relaxes_it_onto_the_hot_curve() {
    let [_, hot] = curves();
    let small = NonlinearStatic { nonlinear_geometry: false, ..NonlinearStatic::default() };
    let strain = 0.01;
    let mut g = pulled(ElementKind::Hex8, Formulation::default(), small.clone(), hardening(curves()[0].clone(), both()), strain, Some(COLD));
    let first = solve(&g);
    g.model.add_load("hotter", Load::Temperature { target: Target::Set("everything".into()), value: HOT }).unwrap();
    let mut next = g.model.step("Step").unwrap().clone();
    next.name = "Heat".into();
    next.procedure = Procedure::NonlinearStatic(NonlinearStatic { continues_from: Some("Step".into()), ..small });
    next.loads = ["hotter".to_string()].into_iter().collect();
    g.model.add_step(next, None).unwrap();
    let r = solve_nonlinear(&g.model, Some("Heat"), &Limits::default()).unwrap();
    let want = uniaxial_stress(strain, &[0.0, 0.05, 0.1], |ep| on(&hot, ep));
    assert!(first.stress[0][0] > 1.5 * want, "{:?}", first.stress[0]);
    for s in &r.stress {
        assert!((s[0] - want).abs() < 1e-6 * want, "{s:?} vs {want}");
    }
}

/// Equal curves give the plain table's result bit for bit, at finite strain in a varying
/// temperature; a step without temperatures takes the table beside the curves and says so.
#[test]
fn equal_curves_and_a_step_without_temperatures_give_the_plain_table() {
    let [cold, hot] = curves();
    let equal = [COLD, 500.0, HOT].map(|temperature| HardeningCurve { temperature, points: cold.clone() }).to_vec();
    for formulation in [Formulation::default(), Formulation { hybrid: true, ..Formulation::default() }] {
        let run = |over: Vec<HardeningCurve>| {
            let mut g = pulled(ElementKind::Hex8, formulation, NonlinearStatic::default(), hardening(cold.clone(), over), 0.08, None);
            g.node_set("everything", |_| true);
            let target = Target::Set("everything".into());
            let expression = "310 + 380 * x * y".into();
            g.load("heat", Load::TemperatureField { target, expression, length_unit: "m".into(), temperature_unit: "K".into() });
            solve(&g)
        };
        let (plain, tabled) = (run(Vec::new()), run(equal.clone()));
        assert_eq!((&plain.displacement, &plain.stress), (&tabled.displacement, &tabled.stress));
        assert!(tabled.table_ranges.is_empty());
    }
    let without =
        |over| solve(&pulled(ElementKind::Hex8, Formulation::default(), NonlinearStatic::default(), hardening(hot.clone(), over), 0.05, None));
    let (plain, tabled) = (without(Vec::new()), without(both()));
    assert_eq!(plain.stress, tabled.stress);
    assert!(tabled.warnings.iter().any(|w| w.contains("`Mat` keeps the hardening curve")), "{:?}", tabled.warnings);
}

/// The elastic tables used with the curves: E, ν and the mean expansion from 300 K to 700 K.
fn elastic(d: TemperatureDependent) -> TemperatureDependent {
    let table = |a: f64, b: f64| TemperatureTable(vec![[COLD, a], [HOT, b]]);
    let expansion = Some(MeanExpansion { table: table(1.1e-5, 1.5e-5), reference_temperature: COLD });
    TemperatureDependent { young: Some(table(200_000.0, 140_000.0)), poisson: Some(table(0.28, 0.34)), expansion, ..d }
}

fn expanding_hardening() -> Material {
    let m = hardening(curves()[0].clone(), both());
    let thermal = m.thermal.map(|t| Thermal { expansion: Some(Directional::Isotropic(1.1e-5)), ..t });
    Material { thermal, temperature_dependent: m.temperature_dependent.map(elastic), ..m }
}

/// All the tables together: a bar pulled to a fixed length at 500 K, half-way between the curves, has
/// ε = ε_th + σ/E + ε_p with E = 170 GPa, ε_th = 1.3e-5 · 200 and σ on the average curve; at finite
/// strain the same in the logarithmic strain of the mechanical stretch, for the Kirchhoff stress.
#[test]
fn elastic_and_expansion_tables_combine_with_the_hardening_curves() {
    let [cold, hot] = curves();
    let (e, thermal) = (170_000.0, 1.3e-5 * 200.0);
    let average = |ep: f64| 0.5 * (on(&cold, ep) + on(&hot, ep));
    let stress = |mechanical: f64| {
        let knots = [0.0, 0.02, 0.05, 0.1];
        knots
            .windows(2)
            .find_map(|w| {
                let h = (average(w[1]) - average(w[0])) / (w[1] - w[0]);
                let ep = (e * mechanical - average(w[0]) + h * w[0]) / (e + h);
                (ep <= w[1]).then(|| average(w[0]) + h * (ep - w[0]))
            })
            .unwrap()
    };
    let hybrid = Formulation { hybrid: true, ..Formulation::default() };
    let mut elements = variants();
    elements.extend([(ElementKind::Hex8, hybrid, "hex8 hybrid"), (ElementKind::Hex20, hybrid, "hex20 hybrid")]);
    for (kind, formulation, name) in elements {
        for strain in [0.01, 0.045] {
            let small = NonlinearStatic { nonlinear_geometry: false, ..NonlinearStatic::default() };
            let r = solve(&pulled(kind, formulation, small, expanding_hardening(), strain, Some(500.0)));
            let want = stress(strain - thermal);
            for s in &r.stress {
                assert!((s[0] - want).abs() < 1e-6 * want && s[1].abs() < 1e-6 * want, "{name} ε = {strain}: {s:?} vs {want}");
            }
            let r = solve(&pulled(kind, formulation, NonlinearStatic::default(), expanding_hardening(), strain, Some(500.0)));
            // τ = J σ with J = det F_m = exp(tr εₑ) = exp((1 − 2ν) τ/E), ν = 0.31.
            let tau = stress(((1.0 + strain) / (1.0 + thermal)).ln());
            let want = tau * (-(1.0 - 2.0 * 0.31) * tau / e).exp();
            for s in &r.stress {
                assert!((s[0] - want).abs() < 1e-6 * want && s[1].abs() < 1e-6 * want, "{name} finite ε = {strain}: {s:?} vs {want}");
            }
        }
    }
}

/// A neo-Hookean cube free to grow is stress-free at the stretch 1 + ε_th(T), and held on all faces
/// takes σ = κ(T) (ϑ⁻³ − 1), as with constants, full and hybrid.
#[test]
fn a_hyperelastic_block_follows_its_bulk_modulus_and_mean_expansion() {
    let table = |a: f64, b: f64| TemperatureTable(vec![[COLD, a], [HOT, b]]);
    let d = TemperatureDependent {
        young: Some(table(10.0, 6.0)),
        poisson: Some(table(0.3, 0.4)),
        expansion: Some(MeanExpansion { table: table(1e-4, 3e-4), reference_temperature: COLD - 100.0 }),
        ..TemperatureDependent::default()
    };
    // At 600 K: E = 7, ν = 0.375, and α(600) (600 − 200) − α(300) (300 − 200) = 2.5e-4 · 400 − 1e-4 · 100.
    let (kappa, theta) = (7.0 / (3.0 * 0.25), 1.0f64 + 0.09);
    for formulation in [Formulation::default(), Formulation { hybrid: true, ..Formulation::default() }] {
        let mut g = grid([2, 2, 2], ElementKind::Hex20, |x| x);
        g.define(iso(10.0, 0.3), None, formulation, Procedure::NonlinearStatic(NonlinearStatic::default()));
        let thermal = Thermal { expansion: Some(Directional::Isotropic(1e-4)), reference_temperature: COLD, ..Thermal::default() };
        let m = Material {
            elastic: Some(iso(10.0, 0.3)),
            hyperelastic: Some(Hyperelastic::NeoHookean {}),
            thermal: Some(thermal),
            temperature_dependent: Some(d.clone()),
            ..Material::default()
        };
        g.model.replace_material("Mat", m).unwrap();
        symmetric(&mut g);
        heat_all(&mut g, 600.0);
        let r = solve(&g);
        for (label, u) in r.nodes.iter().zip(&r.displacement) {
            let x = g.model.node(*label).unwrap().xyz;
            assert!((0..3).all(|k| (u[k] - (theta - 1.0) * x[k]).abs() < 1e-9), "{formulation:?} node {label}: {u:?}");
        }
        assert!(r.stress.iter().flatten().all(|s| s.abs() < 1e-9 * kappa), "{formulation:?}: {:?}", r.stress[0]);
        g.symmetry("x1", Symmetry::X, |x| near(x[0], 1.0));
        g.symmetry("y1", Symmetry::Y, |x| near(x[1], 1.0));
        g.symmetry("z1", Symmetry::Z, |x| near(x[2], 1.0));
        let want = kappa * (theta.powi(-3) - 1.0);
        for s in &solve(&g).stress {
            assert!((0..3).all(|k| (s[k] - want).abs() < 1e-9 * kappa), "{formulation:?}: {s:?} vs {want}");
        }
    }
}

/// Constant tables give the constants' result bit for bit in a varying temperature: elastic,
/// neo-Hookean and plastic, full, incompatible and hybrid.
#[test]
fn constant_elastic_tables_change_nothing_in_a_nonlinear_step() {
    let flat = |v: f64| TemperatureTable(vec![[200.0, v], [900.0, v]]);
    let tables = TemperatureDependent {
        young: Some(flat(200_000.0)),
        poisson: Some(flat(0.3)),
        expansion: Some(MeanExpansion { table: flat(1.2e-5), reference_temperature: 250.0 }),
        ..TemperatureDependent::default()
    };
    let hybrid = Formulation { hybrid: true, ..Formulation::default() };
    let plastic = Some(Plastic::Table { points: curves()[0].clone() });
    let neo = Some(Hyperelastic::NeoHookean {});
    for (formulation, plastic, hyperelastic) in [
        (Formulation::default(), None, None),
        (incompatible(), None, neo),
        (hybrid, None, neo),
        (Formulation::default(), plastic.clone(), None),
        (hybrid, plastic, None),
    ] {
        let run = |tables: Option<TemperatureDependent>| {
            let base = hardening(curves()[0].clone(), Vec::new());
            let thermal = base.thermal.map(|t| Thermal { expansion: Some(Directional::Isotropic(1.2e-5)), ..t });
            let m = Material { plastic: plastic.clone(), hyperelastic, thermal, temperature_dependent: tables, ..base };
            let mut g = pulled(ElementKind::Hex8, formulation, NonlinearStatic::default(), m, 0.05, None);
            g.node_set("everything", |_| true);
            let (target, expression) = (Target::Set("everything".into()), "310 + 380 * x * y".into());
            g.load("heat", Load::TemperatureField { target, expression, length_unit: "m".into(), temperature_unit: "K".into() });
            solve(&g)
        };
        let (plain, tabled) = (run(None), run(Some(tables.clone())));
        assert_eq!((&plain.displacement, &plain.stress), (&tabled.displacement, &tabled.stress), "{formulation:?} {hyperelastic:?}");
        assert!(tabled.warnings.is_empty() && tabled.table_ranges.is_empty());
    }
}

#[test]
fn what_a_nonlinear_step_says_and_refuses_of_its_tables() {
    let one = |m: Material, temperature| pulled(ElementKind::Hex8, Formulation::default(), NonlinearStatic::default(), m, 0.05, temperature);
    let refused = |m: Material| solve_nonlinear(&one(m, Some(500.0)).model, Some("Step"), &Limits::default()).unwrap_err().to_string();
    let e = refused(Material { thermal: None, ..hardening(curves()[0].clone(), both()) });
    assert!(e.contains("`Mat`") && e.contains("stress-free temperature"), "{e}");
    // C01 fits the shear modulus cold and not hot.
    let cold_shear = 200_000.0 / 2.6;
    let rubber = Material {
        plastic: None,
        hyperelastic: Some(Hyperelastic::MooneyRivlin { c01: 0.45 * cold_shear }),
        temperature_dependent: Some(elastic(TemperatureDependent::default())),
        ..expanding_hardening()
    };
    let e = refused(rubber);
    assert!(e.contains("`Mat` at 700 K") && e.contains("C01"), "{e}");
    // Without temperatures every constant holds; beyond the tables each is named.
    let r = solve(&one(expanding_hardening(), None));
    assert!(["hardening curve", "elastic constants"].iter().all(|w| r.warnings.iter().any(|x| x.contains(w))), "{:?}", r.warnings);
    let r = solve(&one(expanding_hardening(), Some(800.0)));
    let [range] = r.table_ranges.as_slice() else { panic!("{:?}", r.table_ranges) };
    let names: Vec<&str> = range.tables.iter().map(|t| t.0.as_str()).collect();
    assert_eq!((names, range.points), (vec!["Young's modulus", "Poisson's ratio", "expansion", "hardening curve"], Some([8, 8])));
}
