//! Models put together at random, each told twice: along the axes, and turned against them with its nodes rounded to six
//! decimals, as a file holds them. The answer must turn with the model. Nothing here knows a right number: the test finds
//! what no hand-picked case thought of (a coupling that locked where it met a clamped edge, #2389). Each model is small,
//! so a few dozen take about a second; its number is in every message and builds it again.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use common::*;
use fieldcraft_model::*;
use fieldcraft_solver::{FrequencyOptions, Limits, solve_frequency, solve_static};

/// Numbers from a seed, the same on every machine (Vigna's splitmix64).
struct Dice(u64);

impl Dice {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }

    fn between(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[((self.next() * from.len() as f64) as usize).min(from.len() - 1)]
    }

    fn vector(&mut self, size: f64) -> [f64; 3] {
        std::array::from_fn(|_| self.between(-size, size))
    }
}

type Turn = [[f64; 3]; 3];

/// The turn by `angle` about `axis` (Rodrigues).
fn turn(axis: [f64; 3], angle: f64) -> Turn {
    let l = axis.iter().map(|v| v * v).sum::<f64>().sqrt();
    let n = axis.map(|v| v / l);
    let (s, c) = angle.sin_cos();
    let skew = [[0.0, -n[2], n[1]], [n[2], 0.0, -n[0]], [-n[1], n[0], 0.0]];
    std::array::from_fn(|i| std::array::from_fn(|j| f64::from(u8::from(i == j)) * c + n[i] * n[j] * (1.0 - c) + s * skew[i][j]))
}

fn turned(r: &Turn, v: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| (0..3).map(|j| r[i][j] * v[j]).sum())
}

/// Model `seed`, turned by `r` and rounded when `file`.
fn model(seed: u64, r: &Turn, file: bool, procedure: Procedure) -> (Grid, String) {
    let mut d = Dice(seed);
    let kind = d.pick(&[ElementKind::Hex8, ElementKind::Hex20, ElementKind::Tet4, ElementKind::Tet10, ElementKind::Wedge6]);
    let size = [d.between(2.0, 4.0), d.between(0.8, 1.6), d.between(0.5, 1.2)];
    let cells = [d.pick(&[2, 3]), d.pick(&[1, 2]), d.pick(&[1, 2])];
    let (bend, slope) = (d.between(-0.3, 0.3), d.between(-0.2, 0.2));
    let place = |x: [f64; 3]| {
        let y = turned(r, x);
        if file { y.map(|v| (v * 1e6).round() * 1e-6) } else { y }
    };
    let mut g = grid(cells, kind, |q| place([size[0] * q[0], size[1] * q[1] * (1.0 + slope * q[0]), size[2] * q[2] + bend * q[0] * (1.0 - q[0])]));
    g.define(iso(1000.0, d.between(0.0, 0.4)), Some(1e-3), full(), procedure);
    g.face_set("top", |q| near(q[2], 1.0));
    g.face_set("side", |q| near(q[1], 1.0));
    let hold = d.pick(&["clamped", "plane", "two planes"]);
    match hold {
        "clamped" => g.fixed("end", |q| near(q[0], 0.0)),
        _ => {
            g.symmetry("end", Symmetry::Normal(turned(r, [1.0, 0.0, 0.0])), |q| near(q[0], 0.0));
            if hold == "two planes" {
                g.symmetry("front", Symmetry::Normal(turned(r, [0.0, 1.0, 0.0])), |q| near(q[1], 0.0));
            }
            g.fixed("corner", |q| near(q[0], 0.0) && near(q[1], 0.0) && (near(q[2], 0.0) || near(q[2], 1.0)));
        }
    }
    let point = d.pick(&[None, Some(CouplingKind::Kinematic), Some(CouplingKind::Kinematic), Some(CouplingKind::Distributing)]);
    let on = d.pick(&["side", "far end"]);
    let (at, push, twist, drag) = (d.vector(2.0), d.vector(2.0), d.vector(1.0), d.vector(0.5));
    if let Some(coupling) = point {
        g.couple("RP", place([size[0] + at[0], size[1] + at[1], at[2]]), coupling, &[1, 2, 3, 4, 5, 6], |q| {
            near(if on == "side" { q[1] } else { q[0] }, 1.0)
        });
        let target = || Target::ReferencePoint("RP".into());
        g.load("push", Load::Force { target: target(), vector: turned(r, push), distribution: Distribution::default() });
        g.load("twist", Load::Moment { target: target(), vector: turned(r, twist), distribution: Distribution::default() });
        if d.next() < 0.5 {
            g.model.add_mass("motor", PointMass { target: target(), mass: Some(Mass::Isotropic(2e-3)), inertia: None }).unwrap();
        }
    }
    g.load("press", Load::Pressure { set: "top".into(), magnitude: d.between(-1.0, 1.0) });
    g.load("drag", Load::Traction { set: "side".into(), vector: turned(r, drag) });
    (g, format!("model {seed} ({kind:?}, {cells:?}, {hold}, {point:?} on the {on})"))
}

const ALONG: Turn = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

fn some_turn(seed: u64) -> Turn {
    let mut d = Dice(seed ^ 0x5eed);
    turn(d.vector(1.0), d.between(0.2, 3.0))
}

#[test]
fn still_loads_turn_with_the_model() {
    for seed in 0..200 {
        let r = some_turn(seed);
        let solve = |r: &Turn, file: bool| {
            let (g, name) = model(seed, r, file, Procedure::Static {});
            (solve_static(&g.model, Some("Step"), &Limits::default()), name)
        };
        let ((a, name), (b, _)) = (solve(&ALONG, false), solve(&r, true));
        let (a, b) = match (a, b) {
            (Ok(a), Ok(b)) => (a, b),
            (Err(_), Err(_)) => continue,
            (a, b) => panic!("{name}: along the axes {:?}, turned {:?}", a.err(), b.err()),
        };
        let most = a.displacement.iter().flat_map(|u| &u[..3]).fold(0.0f64, |m, v| m.max(v.abs()));
        for (u, v) in a.displacement.iter().zip(&b.displacement) {
            let want = turned(&r, [u[0], u[1], u[2]]);
            assert!((0..3).all(|k| (v[k] - want[k]).abs() < 1e-3 * most), "{name}: {v:?} turned, {want:?} expected, of {most}");
        }
    }
}

#[test]
fn natural_frequencies_do_not_change_when_the_model_turns() {
    for seed in 1000..1080 {
        let solve = |r: &Turn, file: bool| {
            let (g, name) = model(seed, r, file, Procedure::Frequency { modes: 4, min_hz: None, max_hz: None });
            (solve_frequency(&g.model, Some("Step"), &FrequencyOptions::default(), &Limits::default()), name)
        };
        let ((a, name), (b, _)) = (solve(&ALONG, false), solve(&some_turn(seed), true));
        let (a, b) = match (a, b) {
            (Ok(a), Ok(b)) => (a, b),
            (Err(_), Err(_)) => continue,
            (a, b) => panic!("{name}: along the axes {:?}, turned {:?}", a.err(), b.err()),
        };
        let (f, h): (Vec<f64>, Vec<f64>) = (a.modes.iter().map(|m| m.frequency).collect(), b.modes.iter().map(|m| m.frequency).collect());
        assert!(f.iter().zip(&h).all(|(x, y)| (x - y).abs() < 1e-3 * f[f.len() - 1]), "{name}: {f:?} along the axes, {h:?} turned");
    }
}
