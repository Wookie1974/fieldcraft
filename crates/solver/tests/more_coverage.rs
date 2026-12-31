//! Kinds of job that no other test of this crate checks for every solid element: heat flow against the
//! NAFEMS thermal benchmarks, a part that spins, a ring shrunk on another, and a material with three stiffnesses.
//!
//! - Heat: NAFEMS T2 (one-dimensional conduction with radiation, 927.0 K), T3 (one-dimensional transient,
//!   36.60 °C) and T4 (two-dimensional conduction with convection, 18.3 °C), as in *The Standard NAFEMS
//!   Benchmarks*, TNSB Rev. 3, 1990, each as a solid slab; and the stress of a thick cylinder with a
//!   temperature drop through its wall (S. P. Timoshenko, J. N. Goodier, *Theory of Elasticity*, 3rd ed.,
//!   McGraw-Hill 1970, §151).
//! - Spin: a thin ring (the same, §32).
//! - Shrink fit: two thick rings, by Lamé (the same, §28), the outer one cooled on the inner.
//! - Three stiffnesses: bending by a couple, exact for a bar along its material axes, and the torsion of a
//!   rectangular bar with two shear moduli (S. G. Lekhnitskii, *Theory of Elasticity of an Anisotropic Body*, Mir
//!   1981, §§ 25 and 32: Saint-Venant's series with the width scaled by the root of their ratio).

mod common;

use common::*;
use fieldcraft_model::*;
use fieldcraft_solver::{HeatResult, Limits, StaticResult, solve_heat, solve_nonlinear, solve_static};
use std::f64::consts::PI;

/// The elements most models are made of, and how fine each is taken.
const SOLIDS: [(&str, ElementKind); 5] = [
    ("tet4", ElementKind::Tet4),
    ("tet10", ElementKind::Tet10),
    ("wedge6", ElementKind::Wedge6),
    ("hex8", ElementKind::Hex8),
    ("hex20", ElementKind::Hex20),
];

fn quadratic(kind: ElementKind) -> bool {
    matches!(kind, ElementKind::Tet10 | ElementKind::Hex20)
}

fn thermal(g: &mut Grid, elastic: Elastic, density: Option<f64>, t: Thermal) {
    g.model.replace_material("Mat", Material { elastic: Some(elastic), density, thermal: Some(t), ..Material::default() }).unwrap();
}

fn conductor(k: f64) -> Thermal {
    Thermal { conductivity: Some(Directional::Isotropic(k)), ..Thermal::default() }
}

fn hold(g: &mut Grid, name: &str, value: f64, f: impl Fn([f64; 3]) -> bool) {
    g.node_set(name, f);
    g.bc(name, BoundaryCondition::Temperature { target: Target::Set(name.into()), value });
}

/// The mean temperature over the nodes where `f` holds, in the last frame.
fn mean(g: &Grid, r: &HeatResult, f: impl Fn([f64; 3]) -> bool) -> f64 {
    let at = g.nodes_where(f);
    assert!(!at.is_empty());
    at.iter().map(|l| r.temperature()[r.nodes.binary_search(l).unwrap()]).sum::<f64>() / at.len() as f64
}

fn index(r: &StaticResult, label: u32) -> usize {
    r.nodes.binary_search(&label).unwrap()
}

/// NAFEMS T2: a bar 0.1 m long, 1000 K at one end, radiating from the other to 300 K, emissivity 0.98, k 55.6 W/(m K).
#[test]
fn nafems_t2_radiation() {
    for (name, kind) in SOLIDS {
        let mut g = grid([10, 1, 1], kind, |p| [0.1 * p[0], 0.01 * p[1], 0.01 * p[2]]);
        g.define(iso(2e11, 0.3), None, full(), Procedure::HeatTransfer { transient: None });
        thermal(&mut g, iso(2e11, 0.3), None, conductor(55.6));
        hold(&mut g, "hot", 1000.0, |p| near(p[0], 0.0));
        g.face_set("end", |p| near(p[0], 1.0));
        g.load("out", Load::Radiation { set: "end".into(), emissivity: 0.98, ambient: 300.0 });
        let r = solve_heat(&g.model, None, &Limits::default()).unwrap();
        let t = mean(&g, &r, |p| near(p[0], 1.0));
        eprintln!("T2 {name}: {t:.2} K (927.0)");
        assert!((t - 927.0).abs() < 0.1, "{name}: {t}");
    }
}

/// NAFEMS T3: a bar 0.1 m long, 0 °C at one end and 100 sin(π t / 40) °C at the other, k 35 W/(m K),
/// c 440.5 J/(kg K), ρ 7200 kg/m³: 36.60 °C at 0.08 m after 32 s.
#[test]
fn nafems_t3_transient() {
    for (name, kind) in SOLIDS {
        let mut g = grid([40, 1, 1], kind, |p| [0.1 * p[0], 0.0025 * p[1], 0.0025 * p[2]]);
        let tr = Transient { end_time: 32.0, increment: 0.25, theta: 0.5, initial_temperature: 0.0 };
        g.define(iso(2e11, 0.3), Some(7200.0), full(), Procedure::HeatTransfer { transient: Some(tr) });
        thermal(&mut g, iso(2e11, 0.3), Some(7200.0), Thermal { specific_heat: Some(440.5), ..conductor(35.0) });
        hold(&mut g, "cold", 0.0, |p| near(p[0], 0.0));
        hold(&mut g, "hot", 100.0, |p| near(p[0], 1.0));
        let points = (0..=640).map(|i| AmplitudePoint { time: 0.05 * f64::from(i), value: (PI * 0.05 * f64::from(i) / 40.0).sin() }).collect();
        g.model.add_amplitude("sine", Amplitude::Tabular { points }).unwrap();
        g.model.set_boundary_condition_amplitude("hot", Some("sine")).unwrap();
        let r = solve_heat(&g.model, None, &Limits::default()).unwrap();
        let t = mean(&g, &r, |p| near(p[0], 0.8));
        eprintln!("T3 {name}: {t:.2} °C (36.60)");
        assert!((t - 36.6).abs() < 0.15, "{name}: {t}");
    }
}

/// NAFEMS T4: a plate 0.6 × 1.0 m, 100 °C along the bottom, insulated on the left, cooled by a fluid at 0 °C with
/// 750 W/(m² K) on the right and on top, k 52 W/(m K): 18.3 °C at the right, 0.2 m up. Corners make it settle slowly.
#[test]
fn nafems_t4_convection() {
    for (name, kind) in SOLIDS {
        let n = if quadratic(kind) { [12, 20, 1] } else { [24, 40, 1] };
        let mut g = grid(n, kind, |p| [0.6 * p[0], p[1], 0.05 * p[2]]);
        g.define(iso(2e11, 0.3), None, full(), Procedure::HeatTransfer { transient: None });
        thermal(&mut g, iso(2e11, 0.3), None, conductor(52.0));
        hold(&mut g, "bottom", 100.0, |p| near(p[1], 0.0));
        for (set, side) in [("right", 0), ("top", 1)] {
            g.face_set(set, |p| near(p[side], 1.0));
            g.load(set, Load::Convection { set: set.into(), film: 750.0, sink: 0.0 });
        }
        let r = solve_heat(&g.model, None, &Limits::default()).unwrap();
        let t = mean(&g, &r, |p| near(p[0], 1.0) && near(p[1], 0.2));
        eprintln!("T4 {name} {n:?}: {t:.2} °C (18.3)");
        assert!((t - 18.3).abs() < 0.2, "{name}: {t}");
    }
}

/// A quarter of a ring from `a` to `b`, `t` long: parameters are the share of the wall, the angle and the length.
fn ring(kind: ElementKind, n: [usize; 3], a: f64, b: f64, t: f64) -> Grid {
    grid(n, kind, |q| {
        let (r, th) = (a + (b - a) * q[0], PI / 2.0 * q[1]);
        [r * th.cos(), r * th.sin(), t * q[2]]
    })
}

fn quarter(g: &mut Grid) {
    g.symmetry("y0", Symmetry::Y, |q| near(q[1], 0.0));
    g.symmetry("x0", Symmetry::X, |q| near(q[1], 1.0));
}

/// The mean hoop stress and radial displacement at the nodes where `f` holds.
fn hoop(g: &Grid, r: &StaticResult, f: impl Fn([f64; 3]) -> bool) -> (f64, f64) {
    let at = g.nodes_where(f);
    let (mut stress, mut out) = (0.0, 0.0);
    for l in &at {
        let (x, i) = (g.model.node(*l).unwrap().xyz, index(r, *l));
        let rad = x[0].hypot(x[1]);
        let (c, s, v) = (x[0] / rad, x[1] / rad, r.stress[i]);
        stress += v[0] * s * s - 2.0 * v[3] * s * c + v[1] * c * c;
        out += r.displacement[i][0] * c + r.displacement[i][1] * s;
    }
    (stress / at.len() as f64, out / at.len() as f64)
}

/// The solids that can bend, with what each needs through a wall.
fn walls() -> [(&'static str, ElementKind, Formulation, usize); 3] {
    [("tet10", ElementKind::Tet10, full(), 6), ("hex20", ElementKind::Hex20, full(), 6), ("hex8 incompatible", ElementKind::Hex8, incompatible(), 16)]
}

/// A thick cylinder 1 to 2, held at its ends' planes, 100 degrees warmer inside than outside: the hoop stress on both
/// sides of the wall.
#[test]
fn a_wall_with_a_temperature_drop() {
    let (a, b, e, nu, alpha, drop) = (1.0f64, 2.0f64, 200e3, 0.3, 1.2e-5, 100.0);
    let exact = |r: f64| {
        let (l, m) = ((b / a).ln(), a * a / (b * b - a * a));
        e * alpha * drop / (2.0 * (1.0 - nu) * l) * (1.0 - (b / r).ln() - m * (1.0 + b * b / (r * r)) * l)
    };
    for (name, kind, f, n) in walls() {
        let mut g = ring(kind, [n, 8, 1], a, b, 0.25);
        g.define(iso(e, nu), None, f, Procedure::CoupledTemperatureDisplacement {});
        thermal(&mut g, iso(e, nu), None, Thermal { expansion: Some(Directional::Isotropic(alpha)), reference_temperature: 0.0, ..conductor(50.0) });
        hold(&mut g, "in", drop, |q| near(q[0], 0.0));
        hold(&mut g, "out", 0.0, |q| near(q[0], 1.0));
        quarter(&mut g);
        g.symmetry("ends", Symmetry::Z, |q| near(q[2], 0.0) || near(q[2], 1.0));
        let r = solve_static(&g.model, None, &Limits::default()).unwrap();
        for (side, rad) in [(0.0, a), (1.0, b)] {
            let got = hoop(&g, &r, |q| near(q[0], side) && near(q[1], 0.5)).0;
            eprintln!("wall {name}, r = {rad}: hoop {got:.2} ({:.2})", exact(rad));
            assert!((got - exact(rad)).abs() < 0.03 * exact(rad).abs(), "{name}, r = {rad}: {got} vs {}", exact(rad));
        }
    }
}

/// A thin ring 1 to 3 that spins: the hoop stress at the bore and how far the rim moves out.
#[test]
fn a_ring_that_spins() {
    let (a, b, e, nu, rho, w) = (1.0f64, 3.0f64, 200e3, 0.3, 7.8e-3, 100.0f64);
    let stress = rho * w * w / 4.0 * ((3.0 + nu) * b * b + (1.0 - nu) * a * a);
    // At the rim only the hoop stress is left: u = b σ_θ(b) / E.
    let rim = b / e * rho * w * w / 4.0 * ((3.0 + nu) * a * a + (1.0 - nu) * b * b);
    for (name, kind, f, n) in walls() {
        let mut g = ring(kind, [n, 8, 1], a, b, 0.05);
        g.define(iso(e, nu), Some(rho), f, Procedure::Static {});
        g.load("spin", Load::Centrifugal { angular_velocity: w, point: [0.0; 3], axis: [0.0, 0.0, 1.0], set: None });
        quarter(&mut g);
        g.symmetry("face", Symmetry::Z, |q| near(q[2], 0.0));
        let r = solve_static(&g.model, None, &Limits::default()).unwrap();
        let (bore, out) = (hoop(&g, &r, |q| near(q[0], 0.0) && near(q[1], 0.5)).0, hoop(&g, &r, |q| near(q[0], 1.0) && near(q[1], 0.5)).1);
        eprintln!("spin {name}: bore {bore:.2} ({stress:.2}), rim {out:.6} ({rim:.6})");
        assert!((bore / stress - 1.0).abs() < 0.03 && (out / rim - 1.0).abs() < 0.01, "{name}: {bore} {out}");
    }
}

/// A ring 2 to 3 cooled on one of 1 to 2 of the same steel, both held between planes: contact alone carries the pressure.
/// Its meshes do not match round the joint.
#[test]
fn a_ring_shrunk_on_another() {
    let (a, c, b, e, nu, alpha, cool) = (1.0f64, 2.0f64, 3.0f64, 200e3, 0.3, 1.2e-5, 100.0);
    // Plane strain: the free outer ring would shrink by (1 + ν) α ΔT c at the joint.
    let gap = (1.0 + nu) * alpha * cool * c;
    // Radial flexibility at the joint: a ring pressed outside, and one pressed inside.
    let pressed_out = c * (1.0 + nu) / e * ((1.0 - 2.0 * nu) * c * c + a * a) / (c * c - a * a);
    let pressed_in = c * (1.0 + nu) / e * ((1.0 - 2.0 * nu) * c * c + b * b) / (b * b - c * c);
    let p = gap / (pressed_out + pressed_in);
    let bore = -2.0 * p * c * c / (c * c - a * a);
    for (name, kind, f, n) in [
        ("tet10", ElementKind::Tet10, full(), [4, 8, 1]),
        ("hex20", ElementKind::Hex20, full(), [4, 8, 1]),
        ("hex8 incompatible", ElementKind::Hex8, incompatible(), [16, 40, 1]),
    ] {
        let mut g = ring(kind, n, a, c, 0.25);
        let outer = ring(kind, [n[0], n[1] + 3, 1], c, b, 0.25);
        // The outer ring into the same model, its parameters 1 to 2 through the wall.
        let (nodes, elements) = (*g.model.nodes().keys().last().unwrap(), *g.model.elements().keys().last().unwrap());
        for (l, x) in outer.model.nodes() {
            g.model.set_node(l + nodes, x.xyz).unwrap();
            let q = outer.param[l];
            g.param.insert(l + nodes, [q[0] + 10.0, q[1], q[2]]);
        }
        for (l, x) in outer.model.elements() {
            g.model.set_element(l + elements, x.kind, x.nodes.iter().map(|k| k + nodes).collect()).unwrap();
        }
        g.define(
            iso(e, nu),
            None,
            f,
            Procedure::NonlinearStatic(NonlinearStatic { nonlinear_geometry: false, initial_increment: 1.0, ..NonlinearStatic::default() }),
        );
        thermal(
            &mut g,
            iso(e, nu),
            None,
            Thermal { expansion: Some(Directional::Isotropic(alpha)), reference_temperature: 20.0, ..Thermal::default() },
        );
        g.face_set("shaft", |q| near(q[0], 1.0));
        g.face_set("hub", |q| near(q[0], 10.0));
        g.model.add_contact("fit", Contact::new(ContactSurfaces::Pair { main: "hub".into(), secondary: "shaft".into() })).unwrap();
        g.node_set("cooled", |q| q[0] > 5.0);
        g.load("cool", Load::Temperature { target: Target::Set("cooled".into()), value: 20.0 - cool });
        g.node_set("rest", |q| q[0] < 5.0);
        g.load("same", Load::Temperature { target: Target::Set("rest".into()), value: 20.0 });
        quarter(&mut g);
        g.symmetry("ends", Symmetry::Z, |q| near(q[2], 0.0) || near(q[2], 1.0));
        let r = solve_nonlinear(&g.model, None, &Limits::default()).unwrap();
        let got = hoop(&g, &r, |q| near(q[0], 0.0) && near(q[1], 0.5)).0;
        eprintln!("shrink {name}: bore {got:.2} ({bore:.2}), pressure {p:.2}");
        assert!((got / bore - 1.0).abs() < 0.03, "{name}: {got} vs {bore}");
    }
}

/// Saint-Venant's torsion constant of a rectangle `w` × `t`.
fn torsion_constant(w: f64, t: f64) -> f64 {
    let sum: f64 = (0..60).map(|i| 2.0 * f64::from(i) + 1.0).map(|n| (n * PI * w / (2.0 * t)).tanh() / n.powi(5)).sum();
    w * t.powi(3) * (1.0 / 3.0 - 64.0 / PI.powi(5) * t / w * sum)
}

/// A bar 10 × 1 × 0.6 stiff along itself and with three unequal shear moduli (spruce, as MPa: *Wood Handbook*,
/// USDA Forest Products Laboratory 2010, table 5-1, rounded), bent by a couple and twisted.
#[test]
fn a_bar_with_three_stiffnesses() {
    let elastic = Elastic::EngineeringConstants { young: [10_000.0, 800.0, 450.0], poisson: [0.37, 0.42, 0.45], shear: [1200.0, 600.0, 50.0] };
    let (length, w, t, couple) = (10.0, 1.0, 0.6, 1.0);
    let bent = couple * 12.0 / (w * f64::powi(t, 3)) / 10_000.0;
    let scale = f64::sqrt(600.0 / 1200.0);
    let twisted = couple / (1200.0 * torsion_constant(w * scale, t) / scale);
    for (name, kind, f, n) in [
        ("tet10", ElementKind::Tet10, full(), [20, 6, 4]),
        ("hex20", ElementKind::Hex20, full(), [20, 6, 4]),
        ("hex8 incompatible", ElementKind::Hex8, incompatible(), [40, 20, 12]),
    ] {
        let run = |moment: [f64; 3]| {
            let mut g = grid(n, kind, |q| [length * q[0], w * (q[1] - 0.5), t * (q[2] - 0.5)]);
            g.define(elastic, None, f, Procedure::Static {});
            g.couple_faces("Root", [0.0; 3], CouplingKind::Distributing, &[1, 2, 3, 4, 5, 6], |q| near(q[0], 0.0));
            g.couple_faces("Tip", [length, 0.0, 0.0], CouplingKind::Distributing, &[1, 2, 3, 4, 5, 6], |q| near(q[0], 1.0));
            g.bc("root", BoundaryCondition::Fixed { target: Target::ReferencePoint("Root".into()) });
            g.load("couple", Load::Moment { target: Target::ReferencePoint("Tip".into()), vector: moment, distribution: Distribution::Total });
            let r = solve_static(&g.model, None, &Limits::default()).unwrap();
            // How the middle half turns: away from the ends, where the couple goes in.
            let turn = |x: f64| {
                let u = |y: f64, z: f64| {
                    let l = g.nodes_where(|q| near(q[0], x) && near(q[1], y) && near(q[2], z))[0];
                    r.displacement[index(&r, l)]
                };
                [(u(1.0, 0.5)[2] - u(0.0, 0.5)[2]) / w, (u(0.5, 1.0)[0] - u(0.5, 0.0)[0]) / t]
            };
            let (p, q) = (turn(0.25), turn(0.75));
            [0, 1].map(|k| (q[k] - p[k]) / (0.5 * length))
        };
        let (twist, bend) = (run([couple, 0.0, 0.0])[0], run([0.0, couple, 0.0])[1]);
        eprintln!("three stiffnesses {name}: bend {:.4}, twist {:.4} of the exact one", bend / bent, twist / twisted);
        assert!((bend / bent - 1.0).abs() < 0.005 && (twist / twisted - 1.0).abs() < 0.01, "{name}: {bend} {bent} {twist} {twisted}");
    }
}
