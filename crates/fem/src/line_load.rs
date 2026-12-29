//! Consistent nodal forces of a force per length on part of a straight line element
//! ([`LinePart`]): f = ∫ Nᵀ q ds over the loaded part, with the element's own shape functions, so
//! the work of the load is the element's (R. D. Cook et al., *Concepts and Applications of Finite
//! Element Analysis*, 4th ed., Wiley 2002, §3.9). q is linear and the shape functions at most
//! cubic in s, so four Gauss points on the part are exact.

use fieldcraft_model::LinePart;

use crate::quadrature::gauss_legendre;

/// Σ over the part of w ds · (the fraction s of the length, q there), for an element of `length`.
pub(crate) fn integrate(part: &LinePart, length: f64, mut add: impl FnMut(f64, [f64; 3])) {
    let width = part.to - part.from;
    for &(x, w) in gauss_legendre(4) {
        let t = 0.5 * (x + 1.0);
        let ds = 0.5 * w * width * length;
        add(part.from + t * width, [0, 1, 2].map(|k| ds * (part.start[k] + t * (part.end[k] - part.start[k]))));
    }
}

/// The nodal forces on the two or three translating nodes (ends first) of a straight element
/// with Lagrange shape functions; `middle` is where a third node lies along the length.
pub fn lagrange(part: &LinePart, length: f64, middle: Option<f64>) -> Vec<[f64; 3]> {
    let mut f = vec![[0.0; 3]; if middle.is_some() { 3 } else { 2 }];
    // With s = (ξ² + ξ)/2 + (1 − ξ²) m, ξ at a given s is the root of
    // (1/2 − m) ξ² + ξ/2 + m − s = 0 between −1 and 1, in the form without cancellation.
    let shape = |s: f64| match middle {
        None => [1.0 - s, s, 0.0],
        Some(m) => {
            let xi = 2.0 * (s - m) / (0.5 + (0.25 - 4.0 * (0.5 - m) * (m - s)).max(0.0).sqrt());
            [0.5 * xi * (xi - 1.0), 0.5 * xi * (xi + 1.0), 1.0 - xi * xi]
        }
    };
    integrate(part, length, |s, q| {
        for (fi, n) in f.iter_mut().zip(shape(s)) {
            for (c, qc) in fi.iter_mut().zip(q) {
                *c += n * qc;
            }
        }
    });
    f
}
