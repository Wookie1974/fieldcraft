//! The stress of a harmonic step, from the displacements it keeps.
//!
//! At a frequency the displacement is u(t) = Re(U e^{iωt}), U = X + iY. Strain follows it, and the stress that is in
//! balance with the loads and the inertia is that of the step's complex stiffness, K(1 + iη + iωβ): S = (1 + iη + iωβ) D B U,
//! so σ(t) = Re(S e^{iωt}) = R cos ωt − I sin ωt with S = R + iI (Craig & Kurdila 2006, §3.4 and §11.2). Dashpots and
//! mass-proportional damping act between the parts and on the mass, and stress no element. Where β only stands for a
//! damping measured at one mode, and not for a material that resists its rate of strain, its part is not in the material:
//! the elastic stress is S/(1 + iη + iωβ), the same at every node, smaller by [`HarmonicStresses::raised_by_damping`].
//!
//! A component's largest value over a cycle is its amplitude |S_j|. The von Mises stress is not such a wave: the
//! components need not peak together. Its square is a quadratic form Q of the tensor, so over the cycle it is
//! σ_v²(t) = ½(a + b) + ½(a − b) cos 2ωt − c sin 2ωt with a = Q(R, R), b = Q(I, I), c = Q(R, I), whose largest value is
//! ½(a + b) + √(¼(a − b)² + c²) ([`cycle_von_mises`]): exact, with no moments of the cycle to sample.

use std::f64::consts::TAU;

use fieldcraft_model::{Model, Procedure};

use crate::psd::{first_beam, mode_nodal_stresses, stress_layers, von_mises_bilinear};
use crate::system::Mesh;
use crate::{Error, HarmonicFrame, HarmonicResult, Limits, Result};

/// The largest von Mises stress over a cycle of the stress R cos ωt − I sin ωt.
pub fn cycle_von_mises(re: &[f64; 6], im: &[f64; 6]) -> f64 {
    let (a, b, c) = (von_mises_bilinear(re, re), von_mises_bilinear(im, im), von_mises_bilinear(re, im));
    (0.5 * (a + b) + libm::hypot(0.5 * (a - b), c)).max(0.0).sqrt()
}

/// The stress at the nodes at one frequency, in [`HarmonicResult::nodes`] order, averaged over the elements at a node as
/// a static step does.
#[derive(Debug, Clone, PartialEq)]
pub struct HarmonicStress {
    /// The stress in step with cos ωt and the one in step with −sin ωt, [xx, yy, zz, xy, xz, yz]. Of a shell's two faces
    /// a node has the one with the larger [`HarmonicStress::peak_von_mises`].
    pub stress: Vec<[f64; 6]>,
    pub stress_imag: Vec<[f64; 6]>,
    /// The largest von Mises stress over the cycle.
    pub peak_von_mises: Vec<f64>,
    /// The shell's face that stress is from, `top` or `bottom`; none where both have the same, or there is no shell.
    pub face: Vec<Option<&'static str>>,
}

/// Finds the stresses of a harmonic result's frequencies, on one mesh built once.
pub struct HarmonicStresses {
    mesh: Mesh,
    layers: usize,
    structural: f64,
    beta: f64,
}

impl HarmonicStresses {
    /// For the result `r` of the current `model`. Refuses a model with beams, whose stress depends on the point of their
    /// section, and a model other than the one that was solved.
    pub fn new(model: &Model, r: &HarmonicResult, limits: &Limits) -> Result<HarmonicStresses> {
        let step = model.select_step(Some(&r.step), |p| matches!(p, Procedure::Harmonic(_)), "harmonic")?;
        let Procedure::Harmonic(harmonic) = &step.procedure else { return Err(Error::Internal("harmonic step".into())) };
        let resolved = model.resolve()?;
        let mesh = Mesh::new(model, &resolved, limits.max_dofs)?;
        if mesh.labels != r.nodes {
            return Err(Error::Invalid(format!("the model's nodes differ from those of step `{}`'s result: solve it again", r.step)));
        }
        if let Some(beam) = first_beam(&mesh) {
            return Err(Error::NotSupported(format!(
                "the stress of a harmonic step in a model with beams (element {beam} is the first); no stress is given, for the other parts neither"
            )));
        }
        let layers = stress_layers(&mesh)?;
        Ok(HarmonicStresses { mesh, layers, structural: harmonic.damping.structural, beta: harmonic.damping.beta })
    }

    /// How many times the elastic stress the stress at `frequency` (Hz) is: |1 + iη + iωβ|.
    pub fn raised_by_damping(&self, frequency: f64) -> f64 {
        libm::hypot(1.0, self.loss(frequency))
    }

    fn loss(&self, frequency: f64) -> f64 {
        self.structural + TAU * frequency * self.beta
    }

    /// The stresses at the frequency of `f`, a frame of the result.
    pub fn at(&self, f: &HarmonicFrame) -> Result<HarmonicStress> {
        let parts = [(&f.displacement, &f.rotation, &f.point_motion), (&f.displacement_imag, &f.rotation_imag, &f.point_motion_imag)];
        let [x, y] = parts.map(|(u, r, p)| mode_nodal_stresses(&self.mesh, u, r, p, self.layers));
        let (x, y) = (x?, y?);
        let loss = self.loss(f.frequency);
        let n = self.mesh.labels.len();
        let mut out =
            HarmonicStress { stress: vec![[0.0; 6]; n], stress_imag: vec![[0.0; 6]; n], peak_von_mises: vec![-1.0; n], face: vec![None; n] };
        for (layer, (x, y)) in x.iter().zip(&y).enumerate() {
            let here = out.stress.iter_mut().zip(&mut out.stress_imag).zip(&mut out.peak_von_mises).zip(&mut out.face);
            for ((((re, im), peak), face), (x, y)) in here.zip(x.iter().zip(y)) {
                // (1 + i loss)(x + iy)
                let r: [f64; 6] = std::array::from_fn(|k| x[k] - loss * y[k]);
                let i: [f64; 6] = std::array::from_fn(|k| y[k] + loss * x[k]);
                let v = cycle_von_mises(&r, &i);
                if layer == 1 && (r != *re || i != *im) {
                    *face = Some(if v > *peak { "bottom" } else { "top" });
                }
                if v > *peak {
                    (*re, *im, *peak) = (r, i, v);
                }
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Against the cycle sampled ten thousand times: a tension and a shear a quarter cycle apart, where √(σ² + 3τ²) is
    /// never reached, and a tensor with every component at its own phase. In step, the peak is the amplitudes' own.
    #[test]
    fn the_peak_over_a_cycle_is_that_of_the_cycle() {
        let sampled = |re: &[f64; 6], im: &[f64; 6]| {
            (0..10_000).fold(0.0f64, |most, k| {
                let (s, c) = libm::sincos(TAU * f64::from(k) / 10_000.0);
                most.max(fieldcraft_fem::von_mises(&std::array::from_fn(|j| re[j] * c - im[j] * s)))
            })
        };
        let (pull, shear) = ([100.0, 0.0, 0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 40.0, 0.0, 0.0]);
        // √3 · 40 = 69.3 is below 100, so the peak is the tension's alone.
        assert!((cycle_von_mises(&pull, &shear) - 100.0).abs() < 1e-12);
        let mixed = ([80.0, -30.0, 10.0, 25.0, -5.0, 12.0], [-20.0, 60.0, 5.0, 30.0, 18.0, -9.0]);
        for (re, im) in [(&pull, &shear), (&shear, &pull), (&mixed.0, &mixed.1)] {
            let (exact, seen) = (cycle_von_mises(re, im), sampled(re, im));
            assert!(exact >= seen - 1e-9 && exact - seen < 1e-5 * exact, "{exact} {seen}");
        }
        let in_step = cycle_von_mises(&mixed.0.map(|v| 0.6 * v), &mixed.0.map(|v| 0.8 * v));
        assert!((in_step - fieldcraft_fem::von_mises(&mixed.0)).abs() < 1e-12 * in_step);
        assert_eq!(cycle_von_mises(&[0.0; 6], &[0.0; 6]), 0.0);
    }
}
