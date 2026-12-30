//! `mesh.hex.wall` (fork prototype, round 31): bricks through a thin wall: a pipe, an elbow, a
//! tee, a nozzle on a vessel, a thin housing. The wall's two skins are found from the body
//! itself, its outer skin meshed with quadrilaterals (the quad shell mesher, nodes then put on
//! the exact faces) and swept through the wall onto the inner skin in a chosen number of layers
//! ([`fieldcraft_mesh::hex::extrude_to_surface`] along the skin's normals, the faces between the
//! skins followed as its sides), then, for order 2, every edge's middle node put on the face it
//! lies on.
//!
//! **The skins.** From each face, rays go into the material along its inward normal from the
//! centroids of its triangles; the median distance to the material's other side is the face's
//! gap, and the face hit most often its partner. A face is part of a skin when its gap is less
//! than its width (twice its area over its perimeter): a wall is thin where it is thinner than
//! it is wide. Partners are on opposite skins, so the skin faces are coloured in two by their
//! partners; the faces that are not skin faces (pipe ends, cut planes, rims) are the sides. The
//! skin with the larger area is the outer one.
//!
//! **Why outside in.** Seen from outside, every point's inward normal enters the wall it belongs
//! to and crosses it. From inside a junction (a tee's crotch), a branch's normal near the crotch
//! runs along inside the run's wall and never reaches the outer skin. So the sweep starts on the
//! outer skin.
//!
//! **Refusals.** No two skins (a solid that is not a wall), skins that cannot be told apart, a
//! path that misses the inner skin, and a mesh whose least scaled Jacobian is under the
//! projection mesher's acceptance limit ([`fieldcraft_mesh::project::DEFAULT_MIN_QUALITY`])
//! are refused, saying which, with the wall's thickness range.

use std::collections::BTreeMap;

use fieldcraft_geometry::Shape;
use fieldcraft_mesh::surface::{BoundarySurface, SurfaceOptions};
use fieldcraft_mesh::tet::geometry::Tessellation;
use fieldcraft_model::{ElementKind, GeometryRef};
use serde_json::{Value, json};

use crate::requirement::Requirement;
use crate::{CommandKind, CommandSpec, EngineError, Result, Session};

pub const WALL: CommandSpec = CommandSpec {
    id: "mesh.hex.wall",
    label: "Wall Hex Mesh",
    params: r#"{"body"?: "Pipe" (default the design's only body), "size"?: 3.0 (element size along the wall, a length; default the global size, else 1/25 of the body's diagonal), "layers"?: 2 (elements through the wall, 1 to 64), "order"?: 1 | 2 (hex8, or hex20 with every edge's middle node on the face it lies on)} — meshes a thin-walled body (pipe, elbow, tee, nozzle, thin housing) in bricks through its wall: finds the wall's outer and inner skins and the faces between them (ends, cuts, rims), meshes the outer skin with quadrilaterals on the exact faces and sweeps them through the wall onto the inner skin, the faces between followed. Refuses a body that is not a thin wall, skins it cannot tell apart, a path that misses the inner skin, or a mesh whose least scaled Jacobian is under 0.2, saying which. Replies {body, outer, inner, sides (face names), thickness {min, max}, layers, kind, elements, nodes, quality {min_scaled_jacobian}, warnings (element faces that span a corner of the skin the nodes do not follow, such as a tee's crotch, where the peak stress is approximate)}"#,
    form: Some(super::forms::HEX_WALL),
    kind: CommandKind::Model,
    requires: &[Requirement::Design],
    run: wall,
};

/// Most rays cast per face, and most ray–triangle tests in all.
const MAX_RAYS_PER_FACE: usize = 64;
const MAX_RAY_WORK: u64 = 400_000_000;
/// The most layers through a wall.
const MAX_LAYERS: u64 = 64;
/// A ray starts this far into the material from its face, relative to the body's diagonal.
const RAY_START: f64 = 1e-9; // unit-factors: relative to the diagonal
/// Two unit axes are parallel when the sine of their angle is below this.
const PARALLEL: f64 = 1e-6; // unit-factors: the sine of an angle

/// A body's wall: its faces by role (indices into `Shape::faces`) and the gaps measured.
#[derive(Debug, Clone)]
pub(super) struct Wall {
    pub outer: Vec<usize>,
    pub inner: Vec<usize>,
    pub sides: Vec<usize>,
    pub thickness: (f64, f64),
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

/// The ray `o + t d` (t > 0) against triangle `a b c` (Möller and Trumbore 1997): its `t`.
fn ray_hit(o: [f64; 3], d: [f64; 3], a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> Option<f64> {
    let (e1, e2) = (sub(b, a), sub(c, a));
    let p = cross(d, e2);
    let det = dot(e1, p);
    if det == 0.0 {
        return None;
    }
    let inv = 1.0 / det;
    let s = sub(o, a);
    let u = dot(s, p) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = cross(s, e1);
    let v = dot(d, q) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = dot(e2, q) * inv;
    (t > 0.0).then_some(t)
}

/// The wall of `shape` (see the module docs), from its tessellation at `tolerance` (mm).
pub(super) fn find_wall(shape: &Shape, tolerance: f64) -> std::result::Result<Wall, String> {
    let mesh = shape.tessellate(tolerance).map_err(|e| format!("the body does not tessellate: {e}"))?;
    let nf = shape.faces().len();
    let at = |v: u32| mesh.positions.get(v as usize).copied().unwrap_or([0.0; 3]);
    let diag = shape.size().map_err(|e| e.to_string())?;
    let tris: Vec<[[f64; 3]; 3]> = mesh.triangles.iter().map(|t| t.map(at)).collect();
    let ntri = tris.len() as u64;
    // Per face: its triangles, area and perimeter (edges used once within the face).
    let mut area = vec![0.0; nf];
    let mut members: Vec<Vec<usize>> = vec![Vec::new(); nf];
    let mut edges: Vec<BTreeMap<(u32, u32), u32>> = vec![BTreeMap::new(); nf];
    for (i, (t, &f)) in mesh.triangles.iter().zip(&mesh.tri_face).enumerate() {
        let f = f as usize;
        let [a, b, c] = t.map(at);
        if let Some(x) = area.get_mut(f) {
            *x += 0.5 * norm(cross(sub(b, a), sub(c, a)));
        }
        if let Some(m) = members.get_mut(f) {
            m.push(i);
        }
        if let Some(e) = edges.get_mut(f) {
            for k in 0..3 {
                let (u, v) = (t[k], t[(k + 1) % 3]);
                *e.entry((u.min(v), u.max(v))).or_insert(0) += 1;
            }
        }
    }
    let perimeter: Vec<f64> = edges.iter().map(|e| e.iter().filter(|x| *x.1 == 1).map(|x| norm(sub(at(x.0.0), at(x.0.1)))).sum()).collect();
    let rays: u64 = members.iter().map(|m| m.len().min(MAX_RAYS_PER_FACE) as u64).sum();
    if rays.saturating_mul(ntri) > MAX_RAY_WORK {
        return Err(format!(
            "measuring the wall would take {} ray tests; the limit is {MAX_RAY_WORK} (a coarser tolerance or a simpler body)",
            rays * ntri
        ));
    }
    // Per face: the median gap and the face hit most.
    let mut gap = vec![f64::INFINITY; nf];
    let mut partner: Vec<Option<usize>> = vec![None; nf];
    for f in 0..nf {
        let list = members.get(f).map(Vec::as_slice).unwrap_or(&[]);
        let step = list.len().div_ceil(MAX_RAYS_PER_FACE).max(1);
        let mut dists = Vec::new();
        let mut hits: BTreeMap<usize, usize> = BTreeMap::new();
        for &i in list.iter().step_by(step) {
            let Some([a, b, c]) = tris.get(i).copied() else { continue };
            let n = cross(sub(b, a), sub(c, a));
            let len = norm(n);
            if len == 0.0 {
                continue;
            }
            let d = [-n[0] / len, -n[1] / len, -n[2] / len];
            let o0 = [(a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0, (a[2] + b[2] + c[2]) / 3.0];
            let o = [o0[0] + d[0] * RAY_START * diag, o0[1] + d[1] * RAY_START * diag, o0[2] + d[2] * RAY_START * diag];
            let best = tris
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != i)
                .filter_map(|(j, t)| ray_hit(o, d, t[0], t[1], t[2]).map(|h| (h, j)))
                .min_by(|x, y| x.0.total_cmp(&y.0));
            if let Some((h, j)) = best {
                dists.push(h);
                if let Some(&g) = mesh.tri_face.get(j) {
                    *hits.entry(g as usize).or_insert(0) += 1;
                }
            }
        }
        if dists.is_empty() {
            continue;
        }
        dists.sort_by(f64::total_cmp);
        if let Some(g) = gap.get_mut(f) {
            *g = dists.get(dists.len() / 2).copied().unwrap_or(f64::INFINITY);
        }
        if let Some(p) = partner.get_mut(f) {
            *p = hits.iter().max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0))).map(|(&g, _)| g);
        }
    }
    let width: Vec<f64> = area.iter().zip(&perimeter).map(|(a, p)| if *p > 0.0 { 2.0 * a / p } else { f64::INFINITY }).collect();
    let skin: Vec<bool> = (0..nf).map(|f| gap.get(f).zip(width.get(f)).is_some_and(|(g, w)| g < w)).collect();
    // Two colours by partners, breadth first from the largest skin face.
    let mut colour: Vec<Option<bool>> = vec![None; nf];
    let mut order: Vec<usize> = (0..nf).filter(|&f| skin.get(f).copied().unwrap_or(false)).collect();
    if order.is_empty() {
        return Err("no face sees the material's other side closer than the face is wide: the body is not a thin wall".into());
    }
    order.sort_by(|a, b| area.get(*b).copied().unwrap_or(0.0).total_cmp(&area.get(*a).copied().unwrap_or(0.0)).then(a.cmp(b)));
    // Partners both ways: f's partner and the faces whose partner is f.
    let linked = |f: usize| -> Vec<usize> {
        let mut out: Vec<usize> = partner.get(f).copied().flatten().into_iter().collect();
        out.extend((0..nf).filter(|&g| partner.get(g).copied().flatten() == Some(f)));
        out.retain(|&g| skin.get(g).copied().unwrap_or(false) && g != f);
        out
    };
    for &start in &order {
        if colour.get(start).copied().flatten().is_some() {
            continue;
        }
        if let Some(c) = colour.get_mut(start) {
            *c = Some(true);
        }
        let mut queue = std::collections::VecDeque::from([start]);
        while let Some(f) = queue.pop_front() {
            let cf = colour.get(f).copied().flatten().unwrap_or(true);
            for g in linked(f) {
                match colour.get(g).copied().flatten() {
                    None => {
                        if let Some(c) = colour.get_mut(g) {
                            *c = Some(!cf);
                        }
                        queue.push_back(g);
                    }
                    Some(cg) if cg == cf => {
                        let name = |k: usize| shape.faces().get(k).map(|x| x.name.clone()).unwrap_or_default();
                        return Err(format!(
                            "faces `{}` and `{}` face each other across the wall but are on the same side by others: the wall's two sides cannot be told apart",
                            name(f),
                            name(g)
                        ));
                    }
                    Some(_) => {}
                }
            }
        }
    }
    let (mut a, mut b, mut sides) = (Vec::new(), Vec::new(), Vec::new());
    for f in 0..nf {
        match colour.get(f).copied().flatten() {
            Some(true) => a.push(f),
            Some(false) => b.push(f),
            None => sides.push(f),
        }
    }
    if a.is_empty() || b.is_empty() {
        return Err("the body has one skin only: it is not a wall with two sides".into());
    }
    let total = |v: &[usize]| v.iter().filter_map(|&f| area.get(f)).sum::<f64>();
    let (outer, inner) = if total(&a) >= total(&b) { (a, b) } else { (b, a) };
    let gaps: Vec<f64> = outer.iter().chain(&inner).filter_map(|&f| gap.get(f).copied()).filter(|g| g.is_finite()).collect();
    let thickness = (gaps.iter().copied().fold(f64::INFINITY, f64::min), gaps.iter().copied().fold(0.0, f64::max));
    Ok(Wall { outer, inner, sides, thickness })
}

fn wall(s: &mut Session, p: &Value) -> Result<Value> {
    let design = s.design.clone().ok_or_else(|| EngineError::Params("open a design first".into()))?;
    let body: Option<String> = super::opt(p, "body")?;
    let shape = match &body {
        Some(b) => design.body(b).ok_or_else(|| EngineError::Params(format!("no body `{b}` in the design")))?,
        None => match design.bodies.as_slice() {
            [one] => one,
            _ => return Err(EngineError::Params("the design has several bodies: name one with `body`".into())),
        },
    };
    let shape = shape.clone();
    let name = shape.name.clone();
    let diag = shape.size()?;
    let size: Option<f64> = super::opt(p, "size")?;
    let size = match size {
        Some(h) if h.is_finite() && h > 0.0 => h,
        Some(_) => return Err(EngineError::Params("`size` must be a positive length".into())),
        None => s.model.global_size().unwrap_or(super::sizes::DEFAULT_RELATIVE_SIZE * diag),
    };
    let layers: u64 = super::opt(p, "layers")?.unwrap_or(2);
    if layers == 0 || layers > MAX_LAYERS {
        return Err(EngineError::Params(format!("`layers` must be 1 to {MAX_LAYERS}")));
    }
    let order: u64 = super::opt(p, "order")?.unwrap_or(1);
    if !(order == 1 || order == 2) {
        return Err(EngineError::Params("`order` must be 1 or 2".into()));
    }
    // The tessellation tolerance the extrusion uses (its default), for the wall and the faces.
    let tolerance = fieldcraft_mesh::DEFAULT_RELATIVE_TOLERANCE * diag;
    let w = find_wall(&shape, tolerance).map_err(|e| EngineError::Params(format!("body `{name}` is not meshed through its wall: {e}")))?;
    let face_name = |f: usize| shape.faces().get(f).map(|x| x.name.clone()).unwrap_or_default();
    let refs = |v: &[usize]| v.iter().map(|&f| json!({"body": name, "face": face_name(f)})).collect::<Vec<_>>();
    // The outer skin's quadrilaterals (with the rest of the skin, which the sweep replaces).
    super::shell::shell(s, &json!({"size": size, "kind": "quad4", "body": name}))?;
    // The projection onto the exact faces.
    let mesh = shape.tessellate(tolerance)?;
    let surface = BoundarySurface::new(
        &mesh.positions,
        &mesh.triangles,
        &mesh.tri_face,
        &SurfaceOptions { weld_distance: mesh.weld_distance, ..SurfaceOptions::default() },
    )
    .map_err(|e| EngineError::context(format!("body `{name}`"), e))?;
    let exact = Tessellation::new(&surface, super::mesh::analytic_surfaces(&shape));
    let onto = |faces: &[usize], p: [f64; 3]| -> Option<(usize, [f64; 3])> {
        faces
            .iter()
            .filter_map(|&f| exact.project_trimmed(f as u32, p).map(|q| (f, q)))
            .min_by(|a, b| norm(sub(a.1, p)).total_cmp(&norm(sub(b.1, p))))
    };
    // The outer skin's shell nodes onto the exact outer faces.
    let shell_nodes: std::collections::BTreeSet<u32> =
        s.model.elements().values().filter(|e| e.kind == ElementKind::Quad4).flat_map(|e| e.nodes.iter().copied()).collect();
    let mut moves = Vec::new();
    for &l in &shell_nodes {
        let Some(n) = s.model.node(l) else { continue };
        if let Some((_, q)) = onto(&w.outer, n.xyz)
            && norm(sub(q, n.xyz)) <= 2.0 * tolerance
        {
            moves.push((l, q));
        }
    }
    for (l, q) in moves {
        s.model.set_node(l, q)?;
    }
    let r = super::extrude::hex_extrude(
        s,
        &json!({"source": refs(&w.outer), "to_surface": refs(&w.inner), "sides": refs(&w.sides), "normal": true, "layers": layers, "body": name}),
    )
    .map_err(|e| {
        EngineError::Params(format!("body `{name}` is not meshed through its wall ({:.3} to {:.3} thick): {e}", w.thickness.0, w.thickness.1))
    })?;
    // Every element's faces tagged with the B-rep face their corners lie on (the extrusion tags
    // its whole section with one face), and order 2's middle nodes on their faces.
    let all: Vec<usize> = (0..shape.faces().len()).collect();
    let elements: Vec<u32> = s.model.elements().iter().filter(|(_, e)| e.kind == ElementKind::Hex8).map(|(l, _)| *l).collect();
    let on_face = |p: [f64; 3]| -> Vec<usize> {
        all.iter().copied().filter(|&f| exact.project_trimmed(f as u32, p).is_some_and(|q| norm(sub(q, p)) <= tolerance)).collect()
    };
    let mut node_faces: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    for &e in &elements {
        for &l in s.model.element(e).map(|x| x.nodes.clone()).unwrap_or_default().iter() {
            if let std::collections::btree_map::Entry::Vacant(slot) = node_faces.entry(l) {
                let p = s.model.node(l).map(|n| n.xyz).unwrap_or([0.0; 3]);
                slot.insert(on_face(p));
            }
        }
    }
    let common = |ls: &[u32]| -> Option<usize> {
        let first = node_faces.get(ls.first()?)?;
        first.iter().copied().find(|f| ls.iter().all(|l| node_faces.get(l).is_some_and(|v| v.contains(f))))
    };
    // A boundary face whose corners share no B-rep face (it spans a crease the inner skin's nodes
    // do not follow, such as a tee's crotch) takes the face its centre is nearest among its
    // corners' faces, so loads on the skin reach it.
    let mut uses: BTreeMap<[u32; 4], u32> = BTreeMap::new();
    for &e in &elements {
        let Some(el) = s.model.element(e) else { continue };
        for face in ElementKind::Hex8.faces() {
            let mut k = [0u32; 4];
            for (slot, &i) in k.iter_mut().zip(face.iter()) {
                *slot = el.nodes.get(i).copied().unwrap_or(0);
            }
            k.sort_unstable();
            *uses.entry(k).or_insert(0) += 1;
        }
    }
    let nearest_of = |ls: &[u32], s: &Session| -> Option<usize> {
        let pts: Vec<[f64; 3]> = ls.iter().filter_map(|l| s.model.node(*l).map(|n| n.xyz)).collect();
        let c = pts.iter().fold([0.0; 3], |a, p| [a[0] + p[0], a[1] + p[1], a[2] + p[2]]).map(|x| x / pts.len().max(1) as f64);
        let mut cand: Vec<usize> = ls.iter().filter_map(|l| node_faces.get(l)).flatten().copied().collect();
        cand.sort_unstable();
        cand.dedup();
        cand.into_iter()
            .filter_map(|f| exact.project_trimmed(f as u32, c).map(|q| (f, norm(sub(q, c)))))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(f, _)| f)
    };
    // An edge whose ends lie on two pieces of one surface (a cylinder split at its seam) has
    // its middle on that surface too: the nearer piece's projection.
    let surfaces = shape.face_surfaces().unwrap_or_default();
    let same_surface = |f: usize, g: usize| -> bool {
        use fieldcraft_geometry::FaceSurface as S;
        let close = |a: [f64; 3], b: [f64; 3]| norm(sub(a, b)) <= tolerance;
        let parallel = |a: [f64; 3], b: [f64; 3]| norm(cross(a, b)) <= PARALLEL;
        match (surfaces.get(f).copied().flatten(), surfaces.get(g).copied().flatten()) {
            (Some(S::Cylinder { origin: o1, axis: a1, radius: r1 }), Some(S::Cylinder { origin: o2, axis: a2, radius: r2 })) => {
                (r1 - r2).abs() <= tolerance && parallel(a1, a2) && norm(cross(sub(o2, o1), a1)) <= tolerance
            }
            (Some(S::Torus { center: c1, axis: a1, major: m1, minor: n1 }), Some(S::Torus { center: c2, axis: a2, major: m2, minor: n2 })) => {
                close(c1, c2) && parallel(a1, a2) && (m1 - m2).abs() <= tolerance && (n1 - n2).abs() <= tolerance
            }
            (Some(S::Sphere { center: c1, radius: r1 }), Some(S::Sphere { center: c2, radius: r2 })) => close(c1, c2) && (r1 - r2).abs() <= tolerance,
            _ => false,
        }
    };
    let seam_face = |a: u32, b: u32, m: [f64; 3]| -> Option<usize> {
        let (fa, fb) = (node_faces.get(&a)?, node_faces.get(&b)?);
        let pairs: Vec<usize> = fa.iter().flat_map(|&f| fb.iter().filter(move |&&g| same_surface(f, g)).flat_map(move |&g| [f, g])).collect();
        pairs
            .into_iter()
            .filter_map(|f| exact.project_trimmed(f as u32, m).map(|q| (f, norm(sub(q, m)))))
            .min_by(|x, y| x.1.total_cmp(&y.1))
            .map(|(f, _)| f)
    };
    let body_tag = s.model.geometry_tag(&GeometryRef::body(name.as_str())?)?;
    // Boundary element faces whose corners lie on different faces of the body: they span a corner
    // the swept nodes do not follow.
    let mut spanning = 0usize;
    let mut face_tags: BTreeMap<usize, u32> = BTreeMap::new();
    let mut mids: BTreeMap<(u32, u32), u32> = BTreeMap::new();
    let mut next = s.model.nodes().keys().next_back().copied().unwrap_or(0) + 1;
    for &e in &elements {
        let Some(el) = s.model.element(e).cloned() else { continue };
        let mut nodes = el.nodes.clone();
        if order == 2 {
            for edge in ElementKind::Hex20.edges() {
                let (Some(&a), Some(&b)) = (edge.first().and_then(|&i| el.nodes.get(i)), edge.get(1).and_then(|&i| el.nodes.get(i))) else {
                    continue;
                };
                let key = (a.min(b), a.max(b));
                let id = match mids.get(&key) {
                    Some(&id) => id,
                    None => {
                        let (pa, pb) = (s.model.node(a).map(|n| n.xyz).unwrap_or([0.0; 3]), s.model.node(b).map(|n| n.xyz).unwrap_or([0.0; 3]));
                        let mut m = [0.5 * (pa[0] + pb[0]), 0.5 * (pa[1] + pb[1]), 0.5 * (pa[2] + pb[2])];
                        if let Some(f) = common(&[a, b]).or_else(|| seam_face(a, b, m))
                            && let Some(q) = exact.project_trimmed(f as u32, m)
                        {
                            m = q;
                        }
                        s.model.set_node(next, m)?;
                        mids.insert(key, next);
                        next += 1;
                        next - 1
                    }
                };
                nodes.push(id);
            }
            s.model.set_element(e, ElementKind::Hex20, nodes)?;
        } else {
            s.model.set_element(e, ElementKind::Hex8, nodes)?;
        }
        s.model.tag_element(e, body_tag)?;
        for (k, face) in ElementKind::Hex8.faces().iter().enumerate() {
            let corners: Vec<u32> = face.iter().filter_map(|&i| el.nodes.get(i).copied()).collect();
            let mut key = [0u32; 4];
            for (slot, &c) in key.iter_mut().zip(&corners) {
                *slot = c;
            }
            key.sort_unstable();
            let boundary = uses.get(&key) == Some(&1);
            let shared = common(&corners);
            if shared.is_none() && boundary {
                spanning += 1;
            }
            let Some(f) = shared.or_else(|| if boundary { nearest_of(&corners, s) } else { None }) else { continue };
            let tag = match face_tags.get(&f) {
                Some(&t) => t,
                None => {
                    let t = s.model.geometry_tag(&GeometryRef::face(name.as_str(), face_name(f).as_str())?)?;
                    face_tags.insert(f, t);
                    t
                }
            };
            s.model.tag_element_face(e, k as u8 + 1, tag)?;
        }
    }
    let q = super::mesh::quality_report(s, &json!({}))?;
    let min_sj = q["metrics"]["scaled_jacobian"]["min"].as_f64().unwrap_or(f64::NAN);
    if !(min_sj >= fieldcraft_mesh::project::DEFAULT_MIN_QUALITY) {
        return Err(EngineError::Params(format!(
            "body `{name}` is not meshed through its wall ({:.3} to {:.3} thick): its least scaled Jacobian would be {min_sj:.3}, under {} (a wall that thickens or turns sharply; fewer layers or a finer size may do)",
            w.thickness.0,
            w.thickness.1,
            fieldcraft_mesh::project::DEFAULT_MIN_QUALITY
        )));
    }
    let mut warnings = Vec::new();
    if spanning > 0 {
        warnings.push(format!(
            "{spanning} element faces span a corner where two faces of the skin meet (such as a tee's inner crotch): the elements cut it with straight chords, so the corner's peak stress is approximate and a little of the pressure there is left out (0.4 % of a tee branch's pressure force at a quarter of its radius, 0.13 % at an eighth); halve the size and compare to check the peak"
        ));
    }
    Ok(json!({
        "warnings": warnings,
        "body": name,
        "outer": w.outer.iter().map(|&f| face_name(f)).collect::<Vec<_>>(),
        "inner": w.inner.iter().map(|&f| face_name(f)).collect::<Vec<_>>(),
        "sides": w.sides.iter().map(|&f| face_name(f)).collect::<Vec<_>>(),
        "thickness": {"min": w.thickness.0, "max": w.thickness.1},
        "layers": layers,
        "kind": if order == 2 { "hex20" } else { "hex8" },
        "elements": elements.len(),
        "nodes": s.model.nodes().len(),
        "quality": {"min_scaled_jacobian": min_sj},
        "extrusion": r,
    }))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    /// A quarter of a pipe (R 20 / 16, 60 long): its two round skins found, the four flat faces
    /// its sides, the wall 4 thick; hex20 through it in two layers fill it within 0.05 %.
    #[test]
    fn a_pipe_is_meshed_through_its_wall() {
        let (_d, mut s) = super::super::datum::tests::scripted(json!([
            {"command": "solid.cylinder", "params": {"base": [0.0, 0.0, 0.0], "radius": 20.0, "height": 60.0, "axis": "Z", "body_name": "Part"}},
            {"command": "solid.cylinder", "params": {"base": [0.0, 0.0, -1.0], "radius": 16.0, "height": 62.0, "axis": "Z", "operation": "cut", "targets": ["Part"]}},
            {"command": "solid.box", "params": {"corner": [-30.0, -30.0, -1.0], "length": 30.0, "width": 60.0, "height": 62.0, "operation": "cut", "targets": ["Part"]}},
            {"command": "solid.box", "params": {"corner": [-30.0, -30.0, -1.0], "length": 60.0, "width": 30.0, "height": 62.0, "operation": "cut", "targets": ["Part"]}}
        ]));
        s.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).unwrap();
        let r = s.execute("mesh.hex.wall", &json!({"size": 5.0, "layers": 2, "order": 2})).unwrap();
        assert_eq!(r["kind"], "hex20", "{r}");
        assert_eq!(r["sides"].as_array().unwrap().len(), 4, "{r}");
        let (t0, t1) = (r["thickness"]["min"].as_f64().unwrap(), r["thickness"]["max"].as_f64().unwrap());
        assert!((t0 - 4.0).abs() < 0.05 && (t1 - 4.0).abs() < 0.05, "{r}");
        assert!(r["quality"]["min_scaled_jacobian"].as_f64().unwrap() > 0.9, "{r}");
        assert!(s.model.elements().values().all(|e| e.kind == fieldcraft_model::ElementKind::Hex20));
        let q = s.execute("mesh.quality", &json!({})).unwrap();
        let exact = std::f64::consts::PI * (400.0 - 256.0) * 60.0 / 4.0;
        let v = q["volume"].as_f64().unwrap();
        assert!(((v - exact) / exact).abs() < 5e-4, "{v} vs {exact}");
    }

    /// A solid block is no wall: refused, saying so, and the model keeps no mesh.
    #[test]
    fn a_solid_block_is_refused_as_no_wall() {
        let (_d, mut s) = super::super::datum::tests::scripted(json!([
            {"command": "solid.box", "params": {"corner": [0.0, 0.0, 0.0], "length": 40.0, "width": 30.0, "height": 20.0, "body_name": "Part"}}
        ]));
        let e = s.execute("mesh.hex.wall", &json!({"size": 5.0})).unwrap_err().to_string();
        assert!(e.contains("not a thin wall") || e.contains("one skin"), "{e}");
        assert!(s.model.elements().is_empty());
    }
}
