//! Where a straight line meets an element face, flat or curved.
//!
//! The face is the isoparametric surface x(ξ, η) = Σ Nᵢ(ξ, η) xᵢ of its 3, 4, 6 or 8 nodes in
//! face order ([`crate::basis`]). The line p + s d meets it where x(ξ, η) − p − s d = 0, three
//! equations in ξ, η and s, solved by Newton's method with the exact Jacobian
//! [∂x/∂ξ, ∂x/∂η, −d] (the parametric surface intersection of W. H. Press, S. A. Teukolsky, W. T.
//! Vetterling, B. P. Flannery, *Numerical Recipes*, 3rd ed., Cambridge 2007, §9.6 for the
//! iteration). It starts from the closest point of the face's corner facet
//! ([`crate::contact::closest_point`]), which is exact for a flat face seen along its normal.

use crate::basis::Basis;
use crate::contact::closest_point;
use crate::frame::{Vec3, cross, dot, norm, sub};

/// Newton iterations; a mildly curved face takes three or four.
const MAX_NEWTON: usize = 25;
/// The residual accepted, relative to the face's size: about round-off of the coordinates.
const CONVERGED: f64 = 1e-12; // unit-factors: relative to the face's size
/// How far outside its natural bounds a point still belongs to a face, so that a line through
/// the edge two faces share misses neither of them by round-off.
const ON_EDGE: f64 = 1e-7; // unit-factors: natural coordinates

/// Where a line meets a face.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pierced {
    /// How far along the line, in units of its direction's length.
    pub along: f64,
    pub point: Vec3,
    /// The unit right-hand normal of the face there.
    pub normal: Vec3,
    /// The face's shape functions there, per node (0 past the face's nodes).
    pub weights: [f64; 8],
}

/// The interpolation of a face of `nodes` nodes; `None` for another number than 3, 4, 6 or 8.
pub fn face_basis(nodes: usize) -> Option<Basis> {
    Some(match nodes {
        3 => Basis::Tri3,
        4 => Basis::Quad4,
        6 => Basis::Tri6,
        8 => Basis::Quad8,
        _ => return None,
    })
}

/// Where the line through `origin` along `direction` meets the face with these nodes; `None` when
/// it passes beside the face, is tangent to it or the iteration does not settle.
pub fn pierce(face: &[Vec3], origin: Vec3, direction: Vec3) -> Option<Pierced> {
    let basis = face_basis(face.len())?;
    if face.iter().chain([&origin, &direction]).flatten().any(|c| !c.is_finite()) || !(norm(direction) > 0.0) {
        return None;
    }
    let first = *face.first()?;
    let size = face.iter().fold(0.0f64, |m, x| m.max(norm(sub(*x, first))));
    let start = closest_point(face.get(..basis.corners())?, origin)?;
    let mut xi = start.xi;
    let mut along = dot(sub(start.point, origin), direction) / dot(direction, direction);
    let at = |xi: [f64; 2]| {
        let shape = basis.eval([xi[0], xi[1], 0.0]);
        let (mut x, mut a, mut b, mut weights) = ([0.0; 3], [0.0; 3], [0.0; 3], [0.0; 8]);
        for (((node, n), d), w) in face.iter().zip(shape.values()).zip(shape.derivatives()).zip(&mut weights) {
            *w = *n;
            for k in 0..3 {
                x[k] += n * node[k];
                a[k] += d[0] * node[k];
                b[k] += d[1] * node[k];
            }
        }
        (x, a, b, weights)
    };
    for _ in 0..MAX_NEWTON {
        let (x, a, b, weights) = at(xi);
        let r = [0, 1, 2].map(|k| x[k] - origin[k] - along * direction[k]);
        let normal = cross(a, b);
        // det [a, b, −d] = −(a × b) · d.
        let det = -dot(normal, direction);
        if !(det.abs() > f64::EPSILON * norm(normal) * norm(direction)) {
            return None;
        }
        if norm(r) <= CONVERGED * size {
            let inside = if basis.corners() == 3 {
                xi[0] >= -ON_EDGE && xi[1] >= -ON_EDGE && xi[0] + xi[1] <= 1.0 + ON_EDGE
            } else {
                xi.iter().all(|c| c.abs() <= 1.0 + ON_EDGE)
            };
            let length = norm(normal);
            return inside.then(|| Pierced { along, point: x, normal: normal.map(|c| c / length), weights });
        }
        // Cramer's rule for J (δξ, δη, δs) = −r.
        let d = direction.map(|c| -c);
        xi[0] -= dot(r, cross(b, d)) / det;
        xi[1] -= dot(r, cross(d, a)) / det;
        along -= dot(r, normal) / det;
        // A line that passes far beside the face: its extension bends without bound.
        if !xi.iter().all(|c| c.abs() <= 10.0) || !along.is_finite() {
            return None;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A curved quad8: nodes on the cylinder x² + z² = 1 about y, 40° wide.
    fn curved() -> Vec<Vec3> {
        let on = |deg: f64, y: f64| [deg.to_radians().sin(), y, deg.to_radians().cos()];
        vec![on(-20.0, 0.0), on(20.0, 0.0), on(20.0, 1.0), on(-20.0, 1.0), on(0.0, 0.0), on(20.0, 0.5), on(0.0, 1.0), on(-20.0, 0.5)]
    }

    #[test]
    fn a_line_meets_flat_faces_where_it_should() {
        let tri = [[0.0, 0.0, 1.0], [2.0, 0.0, 1.0], [0.0, 2.0, 1.0]];
        let quad = [[0.0, 0.0, 1.0], [2.0, 0.0, 1.0], [2.0, 2.0, 1.0], [0.0, 2.0, 1.0]];
        for face in [&tri[..], &quad[..]] {
            let p = pierce(face, [0.5, 0.25, 4.0], [0.0, 0.0, -2.0]).unwrap();
            assert!((p.along - 1.5).abs() < 1e-14 && (p.point[2] - 1.0).abs() < 1e-14 && (p.normal[2] - 1.0).abs() < 1e-14, "{p:?}");
            // Slanted.
            let p = pierce(face, [0.0, 0.0, 0.0], [0.5, 0.5, 1.0]).unwrap();
            assert!((p.point[0] - 0.5).abs() < 1e-14 && (p.point[1] - 0.5).abs() < 1e-14, "{p:?}");
            // Beside it, and parallel to it.
            assert_eq!(pierce(face, [-0.1, 0.5, 4.0], [0.0, 0.0, 1.0]), None);
            assert_eq!(pierce(face, [0.5, 0.5, 4.0], [1.0, 0.0, 0.0]), None);
        }
        // The edge two faces share belongs to both.
        assert!(pierce(&tri, [1.0, 1.0, 0.0], [0.0, 0.0, 1.0]).is_some());
    }

    /// On the curved face the point satisfies the face's own interpolation, and the weights
    /// reproduce a field that is linear in space.
    #[test]
    fn a_line_meets_a_curved_face_on_its_surface() {
        let face = curved();
        for (x, y) in [(0.0, 0.5), (0.2, 0.1), (-0.3, 0.9)] {
            let p = pierce(&face, [x, y, 0.0], [0.0, 0.0, 1.0]).unwrap();
            assert!((p.point[0] - x).abs() < 1e-12 && (p.point[1] - y).abs() < 1e-12, "{p:?}");
            // The parabola through −20°, 0 and 20° leaves the circle by less than 1e-3.
            assert!((p.point[2] - (1.0 - x * x).sqrt()).abs() < 1e-3, "{p:?}");
            assert!((norm(p.normal) - 1.0).abs() < 1e-14);
            let field = |v: &Vec3| 3.0 - 2.0 * v[0] + 5.0 * v[1] + 7.0 * v[2];
            let read: f64 = face.iter().zip(p.weights).map(|(v, w)| w * field(v)).sum();
            assert!((read - field(&p.point)).abs() < 1e-12);
        }
        assert_eq!(pierce(&face, [0.5, 0.5, 0.0], [0.0, 0.0, 1.0]), None);
    }

    #[test]
    fn hostile_faces_never_panic() {
        let z = [0.0, 0.0, 1.0];
        assert_eq!(pierce(&[], [0.0; 3], z), None);
        assert_eq!(pierce(&[[0.0; 3]; 5], [0.0; 3], z), None);
        assert_eq!(pierce(&[[0.0; 3]; 4], [0.0; 3], z), None, "collapsed");
        assert_eq!(pierce(&[[f64::NAN; 3]; 3], [0.0; 3], z), None);
        assert_eq!(pierce(&curved(), [0.0; 3], [0.0; 3]), None);
        assert_eq!(pierce(&curved(), [1e300; 3], z), None);
    }
}
