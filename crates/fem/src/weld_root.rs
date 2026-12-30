//! The nominal stress in the two fillet welds that join a plate end to another part, for fatigue
//! cracks that start at the weld root.
//!
//! A plate of thickness t is welded with a fillet on each side, without penetration, so the gap
//! between plate end and joint is a crack from the start. All that the plate carries goes through
//! the two throats a. The weld root is assessed with the stress averaged over the throat, the one
//! static weld design uses (W. Fricke, *IIW guideline for the assessment of weld root fatigue*,
//! Welding in the World 57:753–791, 2013):
//!
//! ```text
//! σ_wf = √(σ⊥² + τ⊥²)      across the weld
//! τ_wf = τ∥                along the weld
//! ```
//!
//! Per length of weld, let the plate carry at the joint the normal force N, the shear Q through
//! its thickness, the shear L along the weld and the moment M about the weld line. The mid-lines of
//! the two throats, at 45°, are e = t + a/√2 apart, and by equilibrium (each weld taking half of
//! the shears) the weld on either side carries
//!
//! ```text
//! n = N/2 ± M/e,   q = Q/2,   l = L/2
//! ```
//!
//! σ⊥ and τ⊥ are the two components of the force (n, q) on the throat, so σ_wf = √(n² + q²)/a
//! whatever the throat's angle, and τ_wf = |l|/a.
//!
//! The forces are read in the plate at a distance d from the joint, where the stress no longer has
//! the peak at the weld. N, Q and L are the same there, and M grows towards the joint by Q d
//! (dM/dy = Q, equilibrium of a plate strip without loads between).

use crate::{Error, Result};

/// What a plate carries across a section, per length of weld.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Carried {
    /// Normal to the joint, tension positive (N/m).
    pub normal: f64,
    /// Shear through the thickness, positive when the joint pushes the plate towards its second side (N/m).
    pub through: f64,
    /// Shear along the weld (N/m).
    pub along: f64,
    /// Moment about the weld line: positive puts the second side in tension (N).
    pub moment: f64,
}

impl Carried {
    /// The same at the joint, `distance` further on.
    pub fn at_joint(self, distance: f64) -> Carried {
        Carried { moment: self.moment + self.through * distance, ..self }
    }

    /// The change from `start` to `self`.
    pub fn since(self, start: Carried) -> Carried {
        Carried {
            normal: self.normal - start.normal,
            through: self.through - start.through,
            along: self.along - start.along,
            moment: self.moment - start.moment,
        }
    }
}

/// The nominal stresses in one weld.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Throat {
    /// σ_wf, across the weld.
    pub across: f64,
    /// τ_wf, along the weld.
    pub along: f64,
}

/// The stresses in the welds on the first and the second side of a plate of `thickness` with fillet
/// welds of `throat`, from what the plate carries at the joint.
pub fn throats(at_joint: Carried, thickness: f64, throat: f64) -> Result<[Throat; 2]> {
    if !(thickness > 0.0 && throat > 0.0 && thickness.is_finite() && throat.is_finite()) {
        return Err(Error::Invalid("the plate thickness and the weld throat must be positive".into()));
    }
    let apart = thickness + throat * std::f64::consts::FRAC_1_SQRT_2;
    let Carried { normal, through, along, moment } = at_joint;
    Ok([-1.0, 1.0].map(|side| {
        let (n, q) = (0.5 * normal + side * moment / apart, 0.5 * through);
        Throat { across: (n * n + q * q).sqrt() / throat, along: 0.5 * along.abs() / throat }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) {
        assert!((a - b).abs() <= 1e-12 * b.abs().max(1.0), "{a} {b}");
    }

    /// Tension σ over the plate gives σ t / 2a in both welds (F/(2 a L)), shear along the weld
    /// likewise.
    #[test]
    fn tension_and_shear_divide_over_both_throats() {
        let [first, second] = throats(Carried { normal: 100.0 * 15.0, along: -40.0 * 15.0, ..Carried::default() }, 15.0, 5.0).unwrap();
        assert_eq!(first, second);
        close(first.across, 150.0);
        close(first.along, 60.0);
    }

    /// A moment is a couple of the two throats' mid-lines, and a shear at a distance is one.
    #[test]
    fn a_moment_is_a_couple() {
        let (t, a) = (10.0, 4.0 * 2f64.sqrt());
        let [first, second] = throats(Carried { moment: 280.0, ..Carried::default() }, t, a).unwrap();
        close(first.across, 280.0 / 14.0 / a);
        close(second.across, first.across);
        let both = throats(Carried { moment: 280.0, normal: 40.0, ..Carried::default() }, t, a).unwrap();
        close(both[0].across, 0.0);
        close(both[1].across, 40.0 / a);
        let sheared = Carried { through: 6.0, ..Carried::default() }.at_joint(20.0);
        close(sheared.moment, 120.0);
        close(throats(sheared, t, a).unwrap()[1].across, ((120.0f64 / 14.0).powi(2) + 9.0).sqrt() / a);
    }

    #[test]
    fn sizes_that_are_not_positive_are_refused() {
        for (t, a) in [(0.0, 5.0), (10.0, 0.0), (f64::NAN, 5.0), (10.0, f64::INFINITY)] {
            assert!(throats(Carried::default(), t, a).is_err());
        }
    }
}
