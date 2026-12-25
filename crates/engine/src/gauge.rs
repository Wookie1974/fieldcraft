//! What a virtual strain gauge reads.
//!
//! **What is measured.** The grid of a bonded strain gauge stretches with the surface under it and
//! gives the change of its length over its length (K. Hoffmann, *An Introduction to Measurements
//! using Strain Gages*, HBM 1989, §2; C. C. Perry, H. R. Lissner, *The Strain Gage Primer*, 2nd
//! ed., McGraw-Hill 1962). So a reading here is the elongation of lines on the surface along the
//! measuring direction, ∫ t · du / ∫ ds, averaged over the grid's width: the mean strain over the
//! grid, not the strain at a node or at the centre. It is taken from the surface's displacement
//! alone. That needs no material, so it holds with plasticity and heat, and on a flat surface the
//! integral along a line is exact: the difference of its ends' displacements. In a step solved with
//! large deformation the elongation is that of the deformed line, so turning reads no strain.
//!
//! With a temperature the reading is the total strain, free expansion included.
//!
//! **Placing it.** The gauge's point is moved to the nearest point of its surface, its direction
//! into the surface, and its grid's lines are carried onto the surface along the normal there
//! ([`fieldcraft_fem::pierce`]), at every reading, on the mesh of the moment. A point farther from
//! the surface than half the grid's length is not on it, and a grid that hangs over the surface's
//! edge has nothing to stretch it: both are refused.
//!
//! **Rosettes.** Three grids at different angles θ give the strain state of the surface,
//! ε(θ) = εₓ cos²θ + ε_y sin²θ + γ sin θ cos θ (Perry and Lissner, ch. 7), solved by least squares
//! when there are more, and from it the principal strains and the angle of the larger one.

use fieldcraft_fem::contact::closest_point;
use fieldcraft_fem::frame::{Vec3, cross, dot, norm, sub};
use fieldcraft_fem::pierce::pierce;
use fieldcraft_model::{Procedure, StrainGauge};

use crate::results::{Kind, Pick, displacements};
use crate::{EngineError, Result, Session, StepResult};

/// Points across the grid's width (a Gauss–Legendre rule: exact for a strain that varies as a
/// polynomial of degree seven across the grid).
const ACROSS: usize = 4;
/// Pieces a line along the grid is cut into. On a flat surface any number gives the same; on a
/// curved one the line follows the surface as a chain of chords, whose length is short of the
/// arc's by (φ / 16)² / 24 for a grid that spans the angle φ: 4e-4 at a quarter turn.
const ALONG: usize = 16;
/// Most element faces under one gauge.
const MAX_FACES: usize = 200_000;
/// A direction whose part in the surface is less than this fraction of it is along the normal.
const MIN_SINE: f64 = 1e-6; // unit-factors: the sine of an angle

/// A gauge on its surface.
#[derive(Debug, Clone)]
pub struct Placed {
    /// The surface point under the grid's centre.
    pub point: Vec3,
    /// How far it is from the gauge's own point.
    pub distance: f64,
    /// The outward unit normal there.
    pub normal: Vec3,
    /// The unit measuring direction, in the surface.
    pub direction: Vec3,
    /// The faces near the grid: their nodes and where these are.
    faces: Vec<(Vec<u32>, Vec<Vec3>)>,
}

/// What a gauge reads.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    /// The strain of each grid, in the order of [`StrainGauge::angles`].
    pub strains: Vec<f64>,
    pub principal: Option<Principal>,
}

/// The principal strains in the surface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Principal {
    pub max: f64,
    pub min: f64,
    /// From the gauge's direction to the larger one, in (−π/2, π/2]; `None` when they are equal.
    pub angle: Option<f64>,
}

fn refuse<T>(why: impl Into<String>) -> Result<T> {
    Err(EngineError::Params(why.into()))
}

/// Put `g` on its surface.
pub fn place(s: &Session, g: &StrainGauge) -> Result<Placed> {
    let set = s.model.resolve_set(&g.surface)?;
    let half = 0.5 * g.length.hypot(g.width);
    let mut nearest: Option<(f64, Vec3)> = None;
    let mut faces = Vec::new();
    for (i, face) in set.faces.iter().enumerate() {
        if i.is_multiple_of(1024) {
            fieldcraft_model::progress::check()?;
        }
        if !s.model.element(face.element).is_some_and(|e| fieldcraft_fem::Basis::of(e.kind).dim() == 3) {
            return refuse(format!("set `{}` has faces that are not solid elements': a gauge on a shell is not supported yet", g.surface));
        }
        let Some(labels) = s.model.face_nodes(*face) else { continue };
        let Some(xyz) = labels.iter().map(|l| s.model.node(*l).map(|n| n.xyz)).collect::<Option<Vec<Vec3>>>() else { continue };
        let corners = if xyz.len() > 4 { xyz.len() / 2 } else { xyz.len() };
        if let Some(p) = xyz.get(..corners).and_then(|c| closest_point(c, g.at))
            && nearest.is_none_or(|(d, _)| p.distance < d)
        {
            nearest = Some((p.distance, p.normal));
        }
        faces.push((labels, xyz));
    }
    let Some((_, facing)) = nearest else {
        return refuse(format!("set `{}` has no element faces for a gauge to be glued to", g.surface));
    };
    // From the facet to the face itself, along the facet's normal.
    let Some((point, normal, _)) = onto(&faces, g.at, facing) else {
        return refuse(format!("the gauge's point is beside the surface `{}`, not on it", g.surface));
    };
    let distance = norm(sub(g.at, point));
    if distance > 0.5 * g.length {
        let shown = crate::results::shown(crate::results::Quantity::Length, distance, s.units());
        return refuse(format!(
            "the gauge's point is {} {} from the surface `{}`, farther than half its length",
            fieldcraft_model::units::format_number(shown),
            s.units().symbol(crate::results::Quantity::Length),
            g.surface
        ));
    }
    let wanted = match &g.axes {
        None => g.direction,
        Some(name) => {
            let system = crate::cmd::placed_coordinate_system(s, name)?;
            // On the axis itself there is no radial direction, however near the other points are.
            let Some(e) = system.directions_at(point, system.radius(point)) else {
                return refuse(format!("the gauge is on the axis of coordinate system `{name}`, where its directions do not exist"));
            };
            [0, 1, 2].map(|k| (0..3).map(|i| g.direction[i] * e[i][k]).sum())
        }
    };
    let off = dot(wanted, normal);
    let inside = [0, 1, 2].map(|k| wanted[k] - off * normal[k]);
    if !(norm(inside) > MIN_SINE * norm(wanted)) {
        return refuse("the gauge's direction is along the surface's normal");
    }
    let length = norm(inside);
    // Every point of the grid is within `half` of the centre across the normal, and the surface under it no
    // farther along it unless it bends by more than a gauge can.
    let reach = 2.0 * half + distance;
    faces.retain(|(_, xyz)| {
        (0..3).all(|k| {
            let (lo, hi) = xyz.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| (lo.min(x[k]), hi.max(x[k])));
            // A curved face bulges beyond its nodes' box by less than the box's own size.
            let bulge = hi - lo;
            lo - bulge <= point[k] + reach && hi + bulge >= point[k] - reach
        })
    });
    if faces.len() > MAX_FACES {
        return refuse(format!("more than {MAX_FACES} element faces lie under the gauge"));
    }
    Ok(Placed { point, distance, normal, direction: inside.map(|c| c / length), faces })
}

/// The point of the faces nearest to `p` along ± `along`, facing the way `along` points, its normal
/// and what it is made of: the face and its nodes' weights.
type Under = (Vec3, Vec3, (usize, [f64; 8]));

fn onto(faces: &[(Vec<u32>, Vec<Vec3>)], p: Vec3, along: Vec3) -> Option<Under> {
    let mut best: Option<(f64, Under)> = None;
    for (i, (_, xyz)) in faces.iter().enumerate() {
        // The distance of the line from the face's nodes, across it: most faces are nowhere near.
        let first = xyz.first()?;
        let size = 2.0 * xyz.iter().fold(0.0f64, |m, x| m.max(norm(sub(*x, *first))));
        let d = sub(*first, p);
        let s = dot(d, along);
        if norm([0, 1, 2].map(|k| d[k] - s * along[k])) > size {
            continue;
        }
        if let Some(hit) = pierce(xyz, p, along)
            && dot(hit.normal, along) > 0.0
            && best.as_ref().is_none_or(|(b, _)| hit.along.abs() < *b)
        {
            best = Some((hit.along.abs(), (hit.point, hit.normal, (i, hit.weights))));
        }
    }
    best.map(|(_, under)| under)
}

/// The lines that show `g`, placed as `at`: each grid's outline and the line it measures along, flat in the
/// surface's tangent plane at the gauge and lifted off it a little so that the surface does not hide them.
pub fn outline(g: &StrainGauge, at: &Placed) -> Vec<[Vec3; 2]> {
    const LIFT: f64 = 0.02; // unit-factors: relative to the grid's length
    let side = cross(at.normal, at.direction);
    let mut out = Vec::new();
    for angle in g.angles() {
        let (sin, cos) = (libm::sin(*angle), libm::cos(*angle));
        let t = [0, 1, 2].map(|k| cos * at.direction[k] + sin * side[k]);
        let across = cross(at.normal, t);
        let corner =
            |x: f64, y: f64| [0, 1, 2].map(|k| at.point[k] + LIFT * g.length * at.normal[k] + 0.5 * (x * g.length * t[k] + y * g.width * across[k]));
        let ring = [corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0)];
        out.extend([[ring[0], ring[1]], [ring[1], ring[2]], [ring[2], ring[3]], [ring[3], ring[0]], [corner(-1.0, 0.0), corner(1.0, 0.0)]]);
    }
    out
}

/// Whether `r`'s displacements are large ones, measured on the deformed part.
fn large(s: &Session, r: &StepResult) -> bool {
    let procedure = s.model.step(r.step()).map(|step| &step.procedure);
    match (r.kind(), procedure) {
        (_, Some(Procedure::NonlinearStatic(n))) => n.nonlinear_geometry,
        // Implicit dynamic steps are linear.
        (_, Some(Procedure::ImplicitDynamic(_))) => false,
        (Kind::Explicit(_), _) => true,
        _ => false,
    }
}

/// What `g`, placed as `at`, reads in state `pick` of `r`.
pub fn read(s: &Session, r: &StepResult, g: &StrainGauge, at: &Placed, pick: Pick) -> Result<Reading> {
    if !matches!(r.kind(), Kind::Static(_) | Kind::Explicit(_)) || r.grid().is_some() {
        return refuse(format!("a gauge reads static and explicit steps solved on a mesh; step `{}` is neither", r.step()));
    }
    let (u, nodes, large) = (displacements(r, pick)?, r.nodes(), large(s, r));
    let moved = |(face, weights): &(usize, [f64; 8])| -> Option<Vec3> {
        let (labels, _) = at.faces.get(*face)?;
        let mut sum = [0.0; 3];
        for (label, w) in labels.iter().zip(weights) {
            let v = u.get(nodes.binary_search(label).ok()?)?;
            for k in 0..3 {
                sum[k] += w * v[k];
            }
        }
        Some(sum)
    };
    let rule = fieldcraft_fem::quadrature::gauss_legendre(ACROSS);
    let mut strains = Vec::with_capacity(g.angles().len());
    for angle in g.angles() {
        fieldcraft_model::progress::check()?;
        let (sin, cos) = (libm::sin(*angle), libm::cos(*angle));
        let side = cross(at.normal, at.direction);
        let t = [0, 1, 2].map(|k| cos * at.direction[k] + sin * side[k]);
        let across = cross(at.normal, t);
        let (mut strain, mut missing) = (0.0, 0usize);
        for (y, w) in rule {
            let (mut length, mut stretch) = (0.0, 0.0);
            let mut last: Option<(Vec3, Vec3)> = None;
            for i in 0..=ALONG {
                let x = g.length * (i as f64 / ALONG as f64 - 0.5);
                let p = [0, 1, 2].map(|k| at.point[k] + x * t[k] + 0.5 * g.width * y * across[k]);
                let Some((point, _, made_of)) = onto(&at.faces, p, at.normal) else {
                    missing += 1;
                    continue;
                };
                let Some(moved) = moved(&made_of) else {
                    return refuse(format!("step `{}` has no displacement under the gauge", r.step()));
                };
                if let Some((p0, u0)) = last {
                    let (dx, du) = (sub(point, p0), sub(moved, u0));
                    let ds = norm(dx);
                    length += ds;
                    stretch += if large { norm([0, 1, 2].map(|k| dx[k] + du[k])) - ds } else { dot(dx, du) / ds };
                }
                last = Some((point, moved));
            }
            if length > 0.0 {
                strain += 0.5 * w * stretch / length;
            }
        }
        if missing > 0 {
            let share = 100.0 * missing as f64 / (rule.len() * (ALONG + 1)) as f64;
            return refuse(format!("the gauge's grid hangs over the edge of the surface `{}`: {share:.0} % of it is beside it", g.surface));
        }
        strains.push(strain);
    }
    let principal = principal(g.angles(), &strains);
    Ok(Reading { strains, principal })
}

/// The principal strains of a rosette; `None` for grids at fewer than three different angles.
fn principal(angles: &[f64], strains: &[f64]) -> Option<Principal> {
    // Least squares for (εₓ + ε_y)/2, (εₓ − ε_y)/2, γ/2 in ε(θ) = a + b cos 2θ + c sin 2θ.
    let rows: Vec<[f64; 3]> = angles.iter().map(|a| [1.0, libm::cos(2.0 * a), libm::sin(2.0 * a)]).collect();
    let mut m = [[0.0; 3]; 3];
    let mut b = [0.0; 3];
    for (row, e) in rows.iter().zip(strains) {
        for i in 0..3 {
            b[i] += row[i] * e;
            for j in 0..3 {
                m[i][j] += row[i] * row[j];
            }
        }
    }
    let n = rows.len() as f64;
    let det = dot(m[0], cross(m[1], m[2]));
    // Relative to n³, the largest it can be. Two grids a degree apart beside a third across them leave 1e-4;
    // round-off of angles meant to be equal leaves 1e-30.
    if !(det > 1e-9 * n * n * n) {
        return None;
    }
    let solve = |k: usize| {
        let mut c = m;
        for i in 0..3 {
            c[i][k] = b[i];
        }
        dot(c[0], cross(c[1], c[2])) / det
    };
    let (mean, half, shear) = (solve(0), solve(1), solve(2));
    let radius = half.hypot(shear);
    let scale = strains.iter().fold(0.0f64, |s, e| s.max(e.abs()));
    let angle = (radius > 1e-9 * scale).then(|| 0.5 * libm::atan2(shear, half)); // unit-factors: relative to the largest strain
    Some(Principal { max: mean + radius, min: mean - radius, angle })
}

#[cfg(test)]
pub(crate) mod tests;
