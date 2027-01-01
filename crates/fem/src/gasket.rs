//! A gasket: soft while it is pressed, stiff when it is let go.
//!
//! What a gasket does through its thickness is measured, not derived: the pressure against the closure while it is pressed
//! for the first time, and how it springs back from a pressure reached (EN 13555 calls the slope of that line E_G, and EN
//! 1591-1 takes it as a function of the pressure; A. Bouzid, A. Chaaban, *An accurate method of evaluating relaxation in
//! bolted flanged connections*, J. Pressure Vessel Technol. 119:10–17, 1997, uses both curves in a flange). With c the
//! closure over the thickness, the strain −ε_nn, and m the largest c so far:
//!
//! - c ≥ m: the pressure follows the loading curve, p = f(c), linear between its points;
//! - c < m: it follows the line p = f(m) − E_G(f(m)) (m − c), up and down, until c reaches m again;
//! - where that is below zero the faces part: no pressure, and no pull.
//!
//! Along the plane of the gasket the material is linear with the elastic constants: E in each direction with no
//! contraction through the thickness or across (so closing it does not push it outwards), and G in shear. The normal
//! behaviour is uncoupled from it, as measured data are for the whole thickness of a thin ring held between its flanges.
//!
//! The one number kept per point is m. Strains are small: the closure is measured along a direction that does not turn.

use fieldcraft_model::{Gasket, GasketPoint};

use crate::constitutive::{PAIRS, Response, Tangent};
use crate::{Error, Result};

/// History values per integration point: the largest closure so far.
pub const HISTORY: usize = 1;
/// The tangent of an open point, over that of letting go: it only keeps the matrix regular. An open point carries no stress,
/// so it does not enter the solution.
const OPEN: f64 = 1e-6; // unit-factors: a share of a stiffness
/// How far beyond the largest closure so far, over it, is pressed further. At the closure it has the gasket is as stiff as
/// when it is let go: a step that continues starts there, and from the soft side its first iteration would let go too far,
/// point by point back and forth. The pressure is the same on both lines there.
const FURTHER: f64 = 1e-9; // unit-factors: a share of a closure

/// The law of one gasket material.
#[derive(Debug, Clone, PartialEq)]
pub struct GasketLaw {
    /// Row a takes the strain (engineering shears) to the component a of the axes n, t₁, t₂: nn, 11, 22, n1, n2, 12.
    to_local: Tangent,
    loading: Vec<(f64, f64)>,
    unloading: Vec<(f64, f64)>,
    young: f64,
    shear: f64,
}

/// The value and the slope at `x` of the line through `points`, its first and last pieces carried on.
fn line(points: &[(f64, f64)], x: f64) -> (f64, f64) {
    let piece = points.windows(2).find(|w| matches!(w, [_, b] if x < b.0)).or_else(|| points.windows(2).last());
    match piece {
        Some([a, b]) => {
            let slope = (b.1 - a.1) / (b.0 - a.0);
            (a.1 + slope * (x - a.0), slope)
        }
        _ => (points.first().map_or(0.0, |p| p.1), 0.0),
    }
}

impl GasketLaw {
    pub fn new(g: &Gasket, young: f64, poisson: f64) -> Result<GasketLaw> {
        let bad = || Error::Invalid("a gasket's direction must be a finite, non-zero vector".into());
        let n = unit(g.normal).ok_or_else(bad)?;
        // The global axis least along n gives the plane's first direction.
        let k = (0..3).min_by(|a, b| n[*a].abs().total_cmp(&n[*b].abs())).unwrap_or(0);
        let mut e = [0.0; 3];
        e[k] = 1.0;
        let t1 = unit(cross(n, e)).ok_or_else(bad)?;
        let axes = [n, t1, cross(n, t1)];
        let mut to_local = [[0.0; 6]; 6];
        for (row, (p, q)) in to_local.iter_mut().zip(PAIRS) {
            for (v, (i, j)) in row.iter_mut().zip(PAIRS) {
                let both = if i == j { axes[p][i] * axes[q][i] } else { 0.5 * (axes[p][i] * axes[q][j] + axes[p][j] * axes[q][i]) };
                *v = if p == q { both } else { 2.0 * both };
            }
        }
        let loading = std::iter::once((0.0, 0.0)).chain(g.loading.iter().map(|GasketPoint { strain, stress }| (*strain, *stress))).collect();
        let unloading = g.unloading.iter().map(|u| (u.stress, u.modulus)).collect();
        Ok(GasketLaw { to_local, loading, unloading, young, shear: 0.5 * young / (1.0 + poisson) })
    }

    /// The pressure at closure `c` when the largest so far is `most`, its slope, and the largest with this one.
    pub fn pressure(&self, c: f64, most: f64) -> (f64, f64, f64) {
        if c > most * (1.0 + FURTHER) || most <= 0.0 && c >= 0.0 {
            let (p, slope) = line(&self.loading, c);
            return (p, slope, c);
        }
        let (reached, first) = line(&self.loading, most);
        // The stiffness of letting go holds outside the pressures it was measured at.
        let (lo, hi) = (self.unloading.first().map_or(0.0, |u| u.0), self.unloading.last().map_or(0.0, |u| u.0));
        let modulus = if most > 0.0 { line(&self.unloading, reached.clamp(lo, hi)).0 } else { first };
        let p = reached - modulus * (most - c);
        if most > 0.0 && p > 0.0 { (p, modulus, most) } else { (0.0, OPEN * modulus, most) }
    }

    /// The stress and its tangent at the small strain `strain`, from the history `committed` to `updated`.
    pub fn response(&self, strain: &[f64; 6], committed: &[f64], updated: &mut [f64]) -> Result<Response> {
        let local: [f64; 6] = std::array::from_fn(|a| self.to_local[a].iter().zip(strain).map(|(t, e)| t * e).sum());
        let most = committed.first().copied().unwrap_or(0.0);
        let (p, slope, now) = self.pressure(-local[0], most);
        if let Some(u) = updated.first_mut() {
            *u = now;
        }
        // No contraction across: E/2 in the plane's own shear keeps every direction in it alike.
        let stiffness = [slope, self.young, self.young, self.shear, self.shear, 0.5 * self.young];
        let mut stress: [f64; 6] = std::array::from_fn(|a| stiffness[a] * local[a]);
        stress[0] = -p;
        let out = Response {
            stress: std::array::from_fn(|b| (0..6).map(|a| self.to_local[a][b] * stress[a]).sum()),
            tangent: std::array::from_fn(|b| std::array::from_fn(|c| (0..6).map(|a| self.to_local[a][b] * stiffness[a] * self.to_local[a][c]).sum())),
        };
        if out.stress.iter().all(|s| s.is_finite()) { Ok(out) } else { Err(Error::Degenerate("the gasket's stress is not finite".into())) }
    }
}

fn unit(v: [f64; 3]) -> Option<[f64; 3]> {
    let l = libm::hypot(libm::hypot(v[0], v[1]), v[2]);
    (l.is_finite() && l > 0.0).then(|| v.map(|x| x / l))
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

#[cfg(test)]
mod tests {
    use fieldcraft_model::GasketUnloading;

    use super::*;

    fn law(normal: [f64; 3]) -> GasketLaw {
        let g = Gasket {
            normal,
            loading: vec![
                GasketPoint { strain: 0.02, stress: 4.0 },
                GasketPoint { strain: 0.06, stress: 20.0 },
                GasketPoint { strain: 0.1, stress: 50.0 },
            ],
            unloading: vec![GasketUnloading { stress: 10.0, modulus: 1000.0 }, GasketUnloading { stress: 50.0, modulus: 5000.0 }],
        };
        GasketLaw::new(&g, 300.0, 0.25).unwrap()
    }

    /// Pressed, let go, pressed again, and let go from higher: every pressure by hand.
    #[test]
    fn the_pressure_follows_the_two_curves() {
        let g = law([0.0, 0.0, 1.0]);
        let mut most = 0.0;
        for (c, want) in [
            (0.01, 2.0),
            (0.04, 12.0),
            // E_G at 12 is 1200.
            (0.035, 6.0),
            (0.03, 0.0),
            (0.0, 0.0),
            (-0.1, 0.0),
            (0.035, 6.0),
            (0.04, 12.0),
            (0.08, 35.0),
            // At 35: 3500.
            (0.075, 17.5),
            (0.06, 0.0),
            (0.12, 65.0),
            // Past the measured pressures: 5000.
            (0.115, 40.0),
        ] {
            let (p, _, now) = g.pressure(c, most);
            assert!((p - want).abs() < 1e-9, "{p} at {c}, not {want}");
            most = now;
        }
        assert_eq!(most, 0.12);
    }

    /// Turned, the same closure gives the same pressure along the gasket's own direction, and the tangent is the
    /// derivative of the stress, pressed for the first time, let go and open.
    #[test]
    fn the_response_turns_with_the_direction_and_its_tangent_is_consistent() {
        for normal in [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [1.0, -2.0, 0.5]] {
            let g = law(normal);
            let n = unit(normal).unwrap();
            for (closure, most, open) in [(0.05, 0.01, false), (0.05, 0.055, false), (0.01, 0.055, true)] {
                let mut strain: [f64; 6] = std::array::from_fn(|a| {
                    let (i, j) = PAIRS[a];
                    -closure * n[i] * n[j] * if i == j { 1.0 } else { 2.0 }
                });
                let at = |e: &[f64; 6]| g.response(e, &[most], &mut [0.0]).unwrap();
                let (r, p) = (at(&strain), g.pressure(closure, most).0);
                for (a, (i, j)) in PAIRS.into_iter().enumerate() {
                    assert!((r.stress[a] + p * n[i] * n[j]).abs() < 1e-9, "{normal:?}: {:?}", r.stress);
                }
                strain[3] += 0.003;
                strain[5] -= 0.002;
                let r = at(&strain);
                for b in 0..6 {
                    let (mut up, mut down) = (strain, strain);
                    up[b] += 1e-7;
                    down[b] -= 1e-7;
                    for a in 0..6 {
                        let slope = (at(&up).stress[a] - at(&down).stress[a]) / 2e-7;
                        // An open point's tangent is the small one that keeps the matrix regular.
                        assert!(
                            (slope - r.tangent[a][b]).abs() < if open { 0.1 } else { 1e-3 },
                            "{normal:?} {a}{b}: {slope}, not {}",
                            r.tangent[a][b]
                        );
                    }
                }
            }
        }
    }
}
