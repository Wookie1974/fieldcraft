//! Virtual topology: a short edge shrunk to a point for meshing only.
//!
//! A short edge between faces that meet at a sharp angle cannot go by a face merge (the faces
//! keep their crease), yet it forces mesh nodes at both its ends and every mesher grades down to
//! it. A [`Collapse`] makes its two vertices one, in what the meshers take from the body
//! ([`Shape::tessellate`]): every tessellation point on the edge moves to the point halfway
//! along it, the triangles that had a side on the edge vanish (their two corners there are one
//! now), and the edges that ended at either vertex end there. The B-rep is unchanged.
//!
//! The surface near the edge moves by at most the distance from that point to the edge's
//! farthest point, about half its length: a collapse is refused when that is more than the
//! tolerance it is given, and when it would turn a triangle over or flatten one that keeps its
//! area elsewhere (a face folding over its neighbour). This is the edge collapse of mesh
//! simplification (Hoppe, *Progressive meshes*, SIGGRAPH 1996), applied to the B-rep's
//! vertices as virtual topology does to its faces (Sheffer, Bercovier, Blacker and Clements,
//! *Virtual topology operators for meshing*, IJCGA 10(3), 2000).
//!
//! Collapses apply after the merges and splits, by edge name, whenever the design is opened.

use crate::edges::{EDGE_TOLERANCE, distance, polyline_length};
use crate::{Error, Result, Shape, SurfaceMesh};

/// Most collapses one body takes.
pub const MAX_COLLAPSES: usize = 1024;

/// A short edge of a body shrunk to its midpoint for meshing.
#[derive(Debug, Clone, PartialEq)]
pub struct Collapse {
    /// The edge, by persistent name, as the shape named it before this collapse.
    pub edge: String,
    /// The edge's two end points, start and end: they identify it in any tessellation.
    ends: [[f64; 3]; 2],
    /// Where its points go: halfway along it.
    target: [f64; 3],
}

/// What a collapse moves: the farthest a surface point goes (mm).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Collapsed {
    pub moved: f64,
    /// The edge's length (mm), along its polyline.
    pub length: f64,
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The distance from `p` to the polyline `line`.
fn to_polyline(p: [f64; 3], line: &[[f64; 3]]) -> f64 {
    if let [only] = line {
        return distance(p, *only);
    }
    line.windows(2)
        .map(|w| {
            let d = sub(w[1], w[0]);
            let l = dot(d, d);
            let t = if l > 0.0 { (dot(sub(p, w[0]), d) / l).clamp(0.0, 1.0) } else { 0.0 };
            distance(p, [w[0][0] + t * d[0], w[0][1] + t * d[1], w[0][2] + t * d[2]])
        })
        .fold(f64::INFINITY, f64::min)
}

/// How close a tessellation point must be to an edge to be on it: the weld distance, or the
/// smallest geometry length where the mesh is welded exactly.
fn on_edge(mesh: &SurfaceMesh) -> f64 {
    (2.0 * mesh.weld_distance).max(fieldcraft_model::units::min_geometry_length())
}

/// The index in `mesh` of the edge whose ends are `ends` (either way round).
fn find_edge(mesh: &SurfaceMesh, ends: [[f64; 3]; 2], close: f64) -> Option<usize> {
    mesh.edges.iter().position(|e| {
        let (Some(&a), Some(&b)) = (e.first(), e.last()) else { return false };
        (distance(a, ends[0]) <= close && distance(b, ends[1]) <= close) || (distance(a, ends[1]) <= close && distance(b, ends[0]) <= close)
    })
}

/// Apply `c` to `mesh` (and `pieces`, a per-triangle tag kept in step): the points on its edge
/// moved to its target and merged into one, the triangles left without area dropped, its edge
/// gone and the edges that ended on it ending at the target. `None` when the mesh has no such
/// edge.
fn apply_one(mesh: &mut SurfaceMesh, pieces: &mut Option<&mut Vec<u32>>, c: &Collapse) -> Option<()> {
    let close = on_edge(mesh).max(1e-9 * distance(c.ends[0], c.ends[1]));
    let i = find_edge(mesh, c.ends, close)?;
    let line = mesh.edges.get(i)?.clone();
    let reach = |p: [f64; 3]| to_polyline(p, &line) <= close;
    // The points on the edge become one: the first of them, at the target.
    let mut keep: Option<u32> = None;
    let mut remap: Vec<u32> = (0..mesh.positions.len() as u32).collect();
    for (v, p) in mesh.positions.iter_mut().enumerate() {
        if reach(*p) {
            *p = c.target;
            let k = *keep.get_or_insert(v as u32);
            if let Some(r) = remap.get_mut(v) {
                *r = k;
            }
        }
    }
    let map = |v: u32| remap.get(v as usize).copied().unwrap_or(v);
    let mut kept = Vec::with_capacity(mesh.triangles.len());
    let mut faces = Vec::with_capacity(mesh.triangles.len());
    let mut kept_pieces = Vec::with_capacity(mesh.triangles.len());
    for (t, tri) in mesh.triangles.iter().enumerate() {
        let m = tri.map(map);
        if m[0] == m[1] || m[1] == m[2] || m[2] == m[0] {
            continue;
        }
        kept.push(m);
        faces.push(mesh.tri_face.get(t).copied().unwrap_or(0));
        if let Some(p) = pieces.as_ref() {
            kept_pieces.push(p.get(t).copied().unwrap_or(0));
        }
    }
    mesh.triangles = kept;
    mesh.tri_face = faces;
    if let Some(p) = pieces.as_mut() {
        **p = kept_pieces;
    }
    mesh.edges.remove(i);
    mesh.edge_faces.remove(i);
    for e in &mut mesh.edges {
        for p in e.iter_mut() {
            if reach(*p) {
                *p = c.target;
            }
        }
        e.dedup();
    }
    Some(())
}

/// Apply `collapses` in order ([`apply_one`]); one whose edge is not in the mesh changes nothing.
pub(crate) fn apply(mesh: &mut SurfaceMesh, mut pieces: Option<&mut Vec<u32>>, collapses: &[Collapse]) {
    for c in collapses {
        let _ = apply_one(mesh, &mut pieces, c);
    }
}

impl Shape {
    /// This shape with edge `edge` (by name) shrunk to the point halfway along it, for meshing
    /// ([`crate::vertex_merge`]), and how far that moves the surface. Refused for an edge the
    /// body lacks, a closed edge, a move farther than `tolerance` (mm), and a collapse that would
    /// turn a triangle of the body's tessellation over or leave one without area.
    pub fn collapse_edge(&self, edge: &str, tolerance: f64) -> Result<(Shape, Collapsed)> {
        if !(tolerance > 0.0 && tolerance.is_finite()) {
            return Err(Error::Invalid("the collapse tolerance must be a finite, positive length".into()));
        }
        if self.collapses.len() >= MAX_COLLAPSES {
            return Err(Error::Invalid(format!("a body takes at most {MAX_COLLAPSES} edge collapses")));
        }
        let edges = self.edges()?;
        let Some(e) = edges.iter().find(|e| e.name == edge) else {
            return Err(Error::Invalid(format!("body `{}` has no edge `{edge}`", self.name)));
        };
        let (Some(&a), Some(&b)) = (e.points.first(), e.points.last()) else {
            return Err(Error::Invalid(format!("edge `{edge}` of body `{}` has no points", self.name)));
        };
        let length = polyline_length(&e.points);
        if distance(a, b) <= f64::EPSILON * length.max(1.0) {
            return Err(Error::Invalid(format!("edge `{edge}` of body `{}` is closed: it has no two ends to join", self.name)));
        }
        let target = e.point_at(0.5).unwrap_or(a);
        let moved = e.points.iter().map(|&p| distance(p, target)).fold(0.0, f64::max);
        if moved > tolerance {
            return Err(Error::Invalid(format!(
                "collapsing edge `{edge}` of body `{}` would move the surface by {moved:.4} mm, more than the tolerance of {tolerance:.4} mm",
                self.name
            )));
        }
        let c = Collapse { edge: edge.to_string(), ends: [a, b], target };
        // On the tessellation the edges were placed on: no triangle may turn over or flatten.
        let mut mesh = self.tessellate((self.size()? * EDGE_TOLERANCE).max(1e-4))?;
        let before = mesh.clone();
        if apply_one(&mut mesh, &mut None, &c).is_none() {
            return Err(Error::Invalid(format!("edge `{edge}` of body `{}` is not in its tessellation", self.name)));
        }
        check_folds(&before, &mesh, &self.name, edge)?;
        let mut shape = self.clone();
        shape.collapses.push(c);
        Ok((shape, Collapsed { moved, length }))
    }

    /// The edge collapses applied to this shape, by edge name, in order.
    pub fn collapsed_edges(&self) -> Vec<String> {
        self.collapses.iter().map(|c| c.edge.clone()).collect()
    }
}

/// Refuse a collapse that turned a triangle over or flattened one: each triangle of `after` that
/// moved against its own normal before (the triangles match by face and their unmoved corners).
fn check_folds(before: &SurfaceMesh, after: &SurfaceMesh, body: &str, edge: &str) -> Result<()> {
    let at = |m: &SurfaceMesh, v: u32| m.positions.get(v as usize).copied().unwrap_or([0.0; 3]);
    let normal = |m: &SurfaceMesh, t: [u32; 3]| cross(sub(at(m, t[1]), at(m, t[0])), sub(at(m, t[2]), at(m, t[0])));
    // The triangles left keep their order; a triangle of `after` is the next one of `before`
    // that was not dropped, so walk both.
    let mut j = 0usize;
    for t in &after.triangles {
        // Skip the dropped triangles of `before`: those whose corners no longer differ.
        while let Some(&b) = before.triangles.get(j) {
            let moved = b.map(|v| at(after, v));
            let gone = distance(moved[0], moved[1]) == 0.0 || distance(moved[1], moved[2]) == 0.0 || distance(moved[2], moved[0]) == 0.0;
            if !gone {
                break;
            }
            j += 1;
        }
        let Some(&b) = before.triangles.get(j) else { break };
        j += 1;
        let (n0, n1) = (normal(before, b), normal(after, *t));
        let (l0, l1) = (dot(n0, n0).sqrt(), dot(n1, n1).sqrt());
        if l0 > 0.0 && (dot(n0, n1) <= 0.0 || l1 <= 1e-12 * l0) {
            let c = at(after, t[0]);
            return Err(Error::Invalid(format!(
                "collapsing edge `{edge}` of body `{body}` would fold its surface near ({:.3}, {:.3}, {:.3}) mm",
                c[0], c[1], c[2]
            )));
        }
    }
    Ok(())
}
