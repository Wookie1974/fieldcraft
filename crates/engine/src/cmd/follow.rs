//! `geometry.follow`: a setup kept on its faces when a CAD file without names changes.
//!
//! A STEP or IGES file numbers its faces, and a change numbers them anew. Opening the changed file, the
//! faces of the old and the new design are compared by shape, size and place ([`compare`]):
//! - A face on the same surface that covers the same area, in whole or for the most part, is the same
//!   face (cut by a notch, grown with the part, split in pieces): what names it follows, and the reply
//!   says how its area changed.
//! - A face that is not where it was is looked for among the new faces that are nobody's: the same kind of
//!   surface facing the same way, of the same size, between the same neighbours. If there is one, and it
//!   suits no other face, it is likely; it is proposed and waits for a yes.
//! - Anything else is listed with what it could be, and never chosen.
//!
//! What waits is taken off its number, which is another face's now: its name becomes `<name>`
//! [`BEFORE_THE_CHANGE`](fieldcraft_model::geometry::BEFORE_THE_CHANGE), which no design has. The old mesh keeps it, a new mesh does not, so the check refuses to solve a new
//! mesh until it is settled. `geometry.follow` lists what waits and settles it.
//!
//! What is followed changes no number by itself: the shares and thresholds below decide when to ask, or to say how
//! a face changed, and are choices.
//!
//! The comparison needs both designs. The old one is open, or in the model file: a model on a STEP or IGES file
//! is saved with a copy of it (`file.save` with `geometry` "embed", its default then).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use fieldcraft_geometry::{Design, FaceSurface, Shape};
use fieldcraft_model::units::Quantity;
use fieldcraft_model::{Entity, GeometryRef, Model};
use serde_json::{Value, json};

use super::names::{Located, cross, dot, sub, triangle_area};
use crate::{CommandKind, CommandSpec, EngineError, Result, Session, requirement::Requirement};

use fieldcraft_model::geometry::BEFORE_THE_CHANGE as BEFORE;

/// Samples a face is compared at, about.
const SAMPLES: f64 = 64.0;
/// Times a triangle is divided for samples, at most (each time into four).
const DIVISIONS: u32 = 4;
/// A share of a face's area below this on another face is the edge between them.
const TOUCH: f64 = 0.02;
/// A face is the same when at least this share of it is still a face there. A new face that lies on an old one by
/// this share is a piece of it.
const MOST: f64 = 0.5;
/// A flat face with this share of it built upon could have moved with what was built. Where to ask is a choice: a rib
/// is less, an end made longer by a narrower piece more.
const BUILT_UPON: f64 = 0.1;
/// A face that followed with an area this far from what it was is said: a pressure on it adds up to as much more.
const GROWN: f64 = 0.05;
/// Areas that differ by less than this share are equal.
const SAME_AREA: f64 = 1e-3; // unit-factors: a share of the area
/// Directions that differ by less than this (1 − cosine) are equal: 0.08 degrees.
const SAME_WAY: f64 = 1e-6; // unit-factors: one less a cosine
/// Lengths that differ by less than this share of the body's size are equal.
const SAME_LENGTH: f64 = 1e-5;
/// Times the moved faces are looked for again with the neighbours found, at most.
const ROUNDS: usize = 8;
/// Most candidates listed for a face.
const LISTED: usize = 8;

pub const FOLLOW: CommandSpec = CommandSpec {
    id: "geometry.follow",
    label: "Follow Changed Faces",
    params: r#"{"accept"?: "likely"} | {"map"?: [{"from": "F1:face:4 (before the change)", "from_body": "Base", "body": "Base", "face": "F1:face:2"}]} — after a changed STEP or IGES file was opened: lists the faces, edges and vertices that sets, seeds and size controls name and that were not found again for certain (`waiting`: each with who names it, whether it is `likely`, `unsure` or `gone`, why, and the `candidates`). `accept` moves everything likely to its one candidate; each row of `map` moves what `from` names on `from_body` to a `face`, `edge` or `vertex` of the design (several rows with one `from`: to all of them). What waits is no face of the design: a new mesh cannot be solved until it is settled here or picked again"#,
    form: Some(super::forms::FOLLOW),
    kind: CommandKind::Model,
    requires: &[Requirement::Design],
    run: follow,
};

/// How sure it is what an old face became.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Status {
    /// Where it was, as it was.
    Same,
    /// Where it was, larger, smaller or in pieces.
    Reshaped,
    /// Moved: one new face suits it, and it no other.
    Likely,
    /// More than one could be it, or one that differs.
    Unsure,
    Gone,
}

impl Status {
    fn certain(self) -> bool {
        self <= Status::Reshaped
    }

    fn name(self) -> &'static str {
        match self {
            Status::Same => "same",
            Status::Reshaped => "reshaped",
            Status::Likely => "likely",
            Status::Unsure => "unsure",
            Status::Gone => "gone",
        }
    }
}

/// What one old face became.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Fate {
    pub(crate) status: Status,
    /// The new faces it is (certain), or could be.
    pub(crate) to: Vec<u32>,
    pub(crate) why: String,
}

/// A face as it is compared.
struct Card {
    surface: Option<FaceSurface>,
    /// Whether the material is inside a round surface (a boss) or round it (a hole).
    outward: bool,
    centroid: [f64; 3],
    /// Points on it, each with its share of the area.
    samples: Vec<([f64; 3], f64)>,
    neighbours: BTreeSet<u32>,
}

struct Side {
    at: Located,
    cards: Vec<Card>,
}

fn length(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

/// The distance of `p` from the line through `o` along the unit vector `a`.
fn off_line(p: [f64; 3], o: [f64; 3], a: [f64; 3]) -> f64 {
    length(cross(sub(p, o), a))
}

fn parallel(a: [f64; 3], b: [f64; 3]) -> bool {
    1.0 - dot(a, b).abs() < SAME_WAY
}

impl Side {
    fn new(shape: &Shape) -> std::result::Result<Side, String> {
        let at = Located::new(shape).ok_or("it could not be tessellated")?;
        let surfaces = shape.face_surfaces().map_err(|e| e.to_string())?;
        let mut cards: Vec<Card> = (0..shape.faces().len())
            .map(|i| Card {
                surface: surfaces.get(i).copied().flatten(),
                outward: true,
                centroid: [0.0; 3],
                samples: Vec::new(),
                neighbours: BTreeSet::new(),
            })
            .collect();
        for ([a, b, c], f) in &at.triangles {
            let (Some(card), Some(&area)) = (cards.get_mut(*f as usize), at.areas.get(*f as usize)) else { continue };
            if !(area > 0.0) {
                continue;
            }
            let mut stack = vec![([*a, *b, *c], 0u32)];
            while let Some(([a, b, c], depth)) = stack.pop() {
                let share = triangle_area(a, b, c) / area;
                if share > 1.0 / SAMPLES && depth < DIVISIONS {
                    let mid = |p: [f64; 3], q: [f64; 3]| [0, 1, 2].map(|k| 0.5 * (p[k] + q[k]));
                    let (ab, bc, ca) = (mid(a, b), mid(b, c), mid(c, a));
                    stack.extend([[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]].map(|t| (t, depth + 1)));
                    continue;
                }
                let p = [0, 1, 2].map(|k| (a[k] + b[k] + c[k]) / 3.0);
                card.centroid = [0, 1, 2].map(|k| card.centroid[k] + share * p[k]);
                card.samples.push((p, share));
            }
        }
        // The side the material is on, from the triangles' outward normals.
        let mut sums = vec![0.0; cards.len()];
        for ([a, b, c], f) in &at.triangles {
            let Some(card) = cards.get(*f as usize) else { continue };
            let p = [0, 1, 2].map(|k| (a[k] + b[k] + c[k]) / 3.0);
            let out = match card.surface {
                Some(FaceSurface::Cylinder { origin, axis, .. } | FaceSurface::Cone { apex: origin, axis, .. }) => {
                    let d = sub(p, origin);
                    sub(d, axis.map(|x| x * dot(d, axis)))
                }
                Some(FaceSurface::Sphere { center, .. }) => sub(p, center),
                _ => continue,
            };
            if let Some(s) = sums.get_mut(*f as usize) {
                *s += dot(cross(sub(*b, *a), sub(*c, *a)), out);
            }
        }
        for (card, s) in cards.iter_mut().zip(sums) {
            card.outward = s >= 0.0;
        }
        for e in shape.edges().map_err(|e| e.to_string())? {
            if let [a, b] = e.faces[..]
                && a != b
            {
                for (f, g) in [(a, b), (b, a)] {
                    if let Some(c) = cards.get_mut(f as usize) {
                        c.neighbours.insert(g);
                    }
                }
            }
        }
        Ok(Side { at, cards })
    }

    fn card(&self, f: u32) -> Option<&Card> {
        self.cards.get(f as usize)
    }

    fn area(&self, f: u32) -> f64 {
        self.at.areas.get(f as usize).copied().unwrap_or(0.0)
    }
}

/// Whether two faces lie on one surface, within the length `eps`; `None` where a surface is not a simple one.
fn one_surface(a: &Card, b: &Card, eps: f64) -> Option<bool> {
    use FaceSurface::*;
    let near = |x: f64, y: f64| (x - y).abs() <= eps;
    Some(match (a.surface?, b.surface?) {
        (Plane { normal: n, point: p }, Plane { normal: m, point: q }) => 1.0 - dot(n, m) < SAME_WAY && dot(sub(p, q), n).abs() <= eps,
        (Cylinder { origin: o, axis: x, radius: r }, Cylinder { origin: p, axis: y, radius: s }) => {
            a.outward == b.outward && parallel(x, y) && near(r, s) && off_line(p, o, x) <= eps
        }
        (Cone { apex: o, axis: x, half_angle: r }, Cone { apex: p, axis: y, half_angle: s }) => {
            a.outward == b.outward && parallel(x, y) && (r - s).abs() <= SAME_AREA && length(sub(o, p)) <= 10.0 * eps
        }
        (Sphere { center: o, radius: r }, Sphere { center: p, radius: s }) => a.outward == b.outward && near(r, s) && length(sub(o, p)) <= eps,
        (Torus { center: o, axis: x, major: r, minor: t }, Torus { center: p, axis: y, major: s, minor: u }) => {
            parallel(x, y) && near(r, s) && near(t, u) && length(sub(o, p)) <= eps
        }
        _ => false,
    })
}

/// Whether a face could be another moved: the same kind of surface facing the same way (`Some(true)`: of
/// the same radius too).
fn alike(a: &Card, b: &Card, eps: f64) -> Option<bool> {
    use FaceSurface::*;
    let near = |x: f64, y: f64| (x - y).abs() <= eps;
    match (a.surface, b.surface) {
        (Some(Plane { normal: n, .. }), Some(Plane { normal: m, .. })) => (1.0 - dot(n, m) < SAME_WAY).then_some(true),
        (Some(Cylinder { axis: x, radius: r, .. }), Some(Cylinder { axis: y, radius: s, .. })) => {
            (a.outward == b.outward && parallel(x, y)).then_some(near(r, s))
        }
        (Some(Cone { axis: x, half_angle: r, .. }), Some(Cone { axis: y, half_angle: s, .. })) => {
            (a.outward == b.outward && parallel(x, y)).then_some((r - s).abs() <= SAME_AREA)
        }
        (Some(Sphere { radius: r, .. }), Some(Sphere { radius: s, .. })) => (a.outward == b.outward).then_some(near(r, s)),
        (Some(Torus { axis: x, major: r, minor: t, .. }), Some(Torus { axis: y, major: s, minor: u, .. })) => {
            parallel(x, y).then_some(near(r, s) && near(t, u))
        }
        (None, None) => Some(true),
        _ => None,
    }
}

/// The share of each face of `a` that lies on each face of `b`.
fn cover(a: &Side, b: &Side, eps: f64) -> Vec<BTreeMap<u32, f64>> {
    // A flat face is drawn as it is, a curved one within the chords of both.
    let curved = 1.1 * (a.at.tolerance + b.at.tolerance);
    a.cards
        .iter()
        .map(|card| {
            let mut on: BTreeMap<u32, f64> = BTreeMap::new();
            let reach = if matches!(card.surface, Some(FaceSurface::Plane { .. })) { eps } else { curved };
            for (p, share) in &card.samples {
                if let Some((g, _)) = b.at.nearest(*p, reach)
                    && b.card(g).is_some_and(|other| one_surface(card, other, eps).unwrap_or(card.surface.is_none() && other.surface.is_none()))
                {
                    *on.entry(g).or_default() += share;
                }
            }
            on
        })
        .collect()
}

/// Neighbouring faces of `free` on one round surface (a hole's two halves) as one group, the others alone.
fn groups(side: &Side, free: &BTreeSet<u32>, eps: f64) -> Vec<BTreeSet<u32>> {
    let mut left = free.clone();
    let mut out = Vec::new();
    while let Some(first) = left.pop_first() {
        let mut group = BTreeSet::from([first]);
        let mut stack = vec![first];
        while let Some(f) = stack.pop() {
            let Some(card) = side.card(f) else { continue };
            if matches!(card.surface, None | Some(FaceSurface::Plane { .. })) {
                continue;
            }
            for &g in &card.neighbours {
                if left.contains(&g) && side.card(g).is_some_and(|o| one_surface(card, o, eps) == Some(true)) {
                    left.remove(&g);
                    group.insert(g);
                    stack.push(g);
                }
            }
        }
        out.push(group);
    }
    out
}

/// What each face of `old` became in `new`, by face index.
pub(crate) fn compare(old: &Shape, new: &Shape) -> std::result::Result<Vec<Fate>, String> {
    let (a, b) = (Side::new(old)?, Side::new(new)?);
    let eps = SAME_LENGTH * a.at.size.max(b.at.size);
    let (there, back) = (cover(&a, &b, eps), cover(&b, &a, eps));
    let share = |on: &[BTreeMap<u32, f64>], f: u32, g: u32| on.get(f as usize).and_then(|m| m.get(&g)).copied().unwrap_or(0.0);
    let index = |n: usize| (0..n).filter_map(|i| u32::try_from(i).ok());
    // Which faces are one in place, both ways.
    let mut on: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
    let mut of: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
    for f in index(a.cards.len()) {
        let whole = index(b.cards.len()).filter(|&g| share(&there, f, g) > TOUCH || share(&back, g, f) > MOST);
        for g in whole {
            on.entry(f).or_default().insert(g);
            of.entry(g).or_default().insert(f);
        }
    }
    let mut fates: Vec<Fate> = Vec::new();
    for f in index(a.cards.len()) {
        let to: Vec<u32> = on.get(&f).into_iter().flatten().copied().collect();
        let shared: BTreeSet<u32> = to.iter().filter_map(|g| of.get(g)).flatten().copied().filter(|&h| h != f).collect();
        let (area, now) = (a.area(f), to.iter().map(|&g| b.area(g)).sum::<f64>());
        let kept: f64 = to.iter().map(|&g| share(&there, f, g)).sum();
        let percent = if area > 0.0 { 100.0 * now / area } else { 0.0 };
        fates.push(if to.is_empty() {
            Fate { status: Status::Gone, to, why: String::new() }
        } else if !shared.is_empty() {
            Fate { status: Status::Unsure, to, why: "the face it is part of now was more than one face before".into() }
        } else if kept < MOST {
            Fate { status: Status::Unsure, to, why: "less than half of it is still a face".into() }
        } else if to.len() == 1 && kept > 1.0 - TOUCH && (now - area).abs() <= SAME_AREA * area {
            Fate { status: Status::Same, to, why: "where it was, as it was".into() }
        } else {
            let pieces = if to.len() > 1 { format!(", in {} pieces", to.len()) } else { String::new() };
            Fate { status: Status::Reshaped, to, why: format!("where it was{pieces}, with {percent:.0} % of its area") }
        });
    }
    // A new face can stand where an old one was and be another (a step whose wall is where the part ended). It
    // no longer borders a face that is still there, with no new face between them.
    let new_faces: BTreeSet<u32> = index(b.cards.len()).filter(|g| !of.contains_key(g)).collect();
    let borders = |g: u32| b.card(g).map(|c| &c.neighbours);
    let certain: Vec<bool> = fates.iter().map(|x| x.status.certain()).collect();
    let mut lost: Vec<(usize, u32)> = Vec::new();
    for (f, fate) in fates.iter().enumerate().filter(|(_, x)| x.status.certain()) {
        let mine: BTreeSet<u32> = fate.to.iter().filter_map(|&g| borders(g)).flatten().copied().collect();
        for &n in a.cards.get(f).map(|c| &c.neighbours).into_iter().flatten().filter(|&&n| certain.get(n as usize) == Some(&true)) {
            let theirs = fates.get(n as usize).map(|x| x.to.clone()).unwrap_or_default();
            let meets = theirs.iter().any(|g| mine.contains(g));
            let between = mine.intersection(&new_faces).any(|&m| borders(m).is_some_and(|s| theirs.iter().any(|g| s.contains(g))));
            if !meets && !between {
                lost.push((f, n));
            }
        }
    }
    // Where a flat face was built upon, the end of what was built could be meant.
    for (f, card) in a.cards.iter().enumerate() {
        let Some(FaceSurface::Plane { normal, point }) = card.surface else { continue };
        let Some(fate) = fates.get_mut(f).filter(|x| !x.to.is_empty()) else { continue };
        // The points that are on no face there any more.
        let held = |p: [f64; 3]| b.at.nearest(p, eps).is_some_and(|(g, _)| fate.to.contains(&g));
        let lost: Vec<_> = card.samples.iter().filter(|(p, _)| !held(*p)).collect();
        let mut upon: BTreeMap<u32, f64> = BTreeMap::new();
        for &g in &new_faces {
            let Some(FaceSurface::Plane { normal: m, point: q }) = b.card(g).and_then(|c| c.surface) else { continue };
            let out = dot(sub(q, point), normal);
            if 1.0 - dot(normal, m) < SAME_WAY && out > eps {
                let lifted = lost.iter().map(|(p, share)| ([0, 1, 2].map(|k| p[k] + out * normal[k]), share));
                let on = lifted.filter(|(p, _)| b.at.nearest(*p, eps).is_some_and(|(h, _)| h == g)).map(|(_, s)| s).sum::<f64>();
                upon.insert(g, on);
            }
        }
        if upon.values().sum::<f64>() > BUILT_UPON {
            if fate.status.certain() {
                fate.why = format!("{}, and what was built upon it ends in a face like it", fate.why);
            }
            fate.status = Status::Unsure;
            fate.to.extend(upon.into_iter().filter(|(_, s)| *s > TOUCH).map(|(g, _)| g));
        }
    }
    // Both sides of a border that is gone have lost it; what changed shape is the doubtful one, or both.
    for &(f, n) in &lost {
        let same = |i: usize| fates.get(i).is_some_and(|x| x.status == Status::Same);
        if same(f) && !same(n as usize) {
            continue;
        }
        if let Some(fate) = fates.get_mut(f) {
            fate.status = Status::Unsure;
            fate.why = format!("a face lies where it was, but no longer borders the {} it bordered", a.at.name(n));
        }
    }
    let gone: BTreeSet<u32> = index(fates.len()).filter(|&f| fates.get(f as usize).is_some_and(|x| x.to.is_empty())).collect();
    // A face found again tells of its neighbours, so once more until nothing is added.
    for _ in 0..ROUNDS {
        let known = fates.clone();
        moved(&a, &b, eps, &new_faces, &gone, &mut fates);
        if known == fates {
            break;
        }
    }
    repeated(&a, &b, eps, &new_faces, &gone, &mut fates);
    shifted(&a, &b, eps, &mut fates);
    Ok(fates)
}

/// Look for the faces of `a` that are gone from their place among the faces of `b` that are nobody's.
fn moved(a: &Side, b: &Side, eps: f64, new_faces: &BTreeSet<u32>, gone: &BTreeSet<u32>, fates: &mut [Fate]) {
    let (from, to) = (groups(a, gone, eps), groups(b, new_faces, eps));
    let area = |s: &Side, g: &BTreeSet<u32>| g.iter().map(|&f| s.area(f)).sum::<f64>();
    let centre = |s: &Side, g: &BTreeSet<u32>| {
        let whole = area(s, g).max(f64::MIN_POSITIVE);
        g.iter().fold([0.0; 3], |c, &f| {
            let (share, p) = (s.area(f) / whole, s.card(f).map(|x| x.centroid).unwrap_or_default());
            [0, 1, 2].map(|k| c[k] + share * p[k])
        })
    };
    // The faces still there that a group borders, as faces of `b`.
    let still = |g: &BTreeSet<u32>| -> Vec<Vec<u32>> {
        let around: BTreeSet<u32> = g.iter().filter_map(|&f| a.card(f)).flat_map(|c| &c.neighbours).copied().filter(|f| !g.contains(f)).collect();
        around.iter().filter_map(|&n| fates.get(n as usize)).filter(|x| x.status <= Status::Likely).map(|x| x.to.clone()).collect()
    };
    // (fits: one that suits in all, could: one of its kind).
    let judge = |g: &BTreeSet<u32>, h: &BTreeSet<u32>| -> (bool, bool) {
        let (Some(x), Some(y)) = (g.first().and_then(|&f| a.card(f)), h.first().and_then(|&f| b.card(f))) else { return (false, false) };
        let Some(sized) = alike(x, y, eps) else { return (false, false) };
        let borders: BTreeSet<u32> = h.iter().filter_map(|&f| b.card(f)).flat_map(|c| &c.neighbours).copied().collect();
        let around = still(g);
        let met = around.iter().filter(|n| n.iter().any(|f| borders.contains(f))).count();
        let between = met > 0 && met == around.len();
        let same_area = (area(a, g) - area(b, h)).abs() <= SAME_AREA * area(a, g);
        (sized && same_area && between, 2 * met >= around.len().max(1) || sized && same_area)
    };
    let table: Vec<Vec<(bool, bool)>> = from.iter().map(|g| to.iter().map(|h| judge(g, h)).collect()).collect();
    let mut out: Vec<(u32, Fate)> = Vec::new();
    for (i, g) in from.iter().enumerate() {
        let row = table.get(i).map(Vec::as_slice).unwrap_or_default();
        let fits: Vec<usize> = (0..to.len()).filter(|&j| row.get(j).is_some_and(|x| x.0)).collect();
        let rivals = |j: usize| table.iter().filter(|r| r.get(j).is_some_and(|x| x.0)).count();
        if let [j] = fits[..]
            && rivals(j) == 1
            && let Some(h) = to.get(j)
        {
            // Within the group, each face to the one as far from the group's middle.
            let (c, d) = (centre(a, g), centre(b, h));
            for &f in g {
                let want = a.card(f).map(|x| x.centroid).unwrap_or_default();
                let mate = h.iter().copied().filter(|&k| {
                    let at = b.card(k).map(|x| x.centroid).unwrap_or_default();
                    length(sub(sub(at, d), sub(want, c))) <= SAME_AREA * a.at.size && (a.area(f) - b.area(k)).abs() <= SAME_AREA * a.area(f)
                });
                let mates: Vec<u32> = mate.collect();
                let why = "moved: the one new face of its kind and size between the same neighbours".to_string();
                out.push((
                    f,
                    match mates[..] {
                        [k] => Fate { status: Status::Likely, to: vec![k], why },
                        _ => Fate { status: Status::Unsure, to: h.iter().copied().collect(), why: "moved, and its pieces are cut otherwise".into() },
                    },
                ));
            }
            continue;
        }
        let could: Vec<usize> = if fits.is_empty() { (0..to.len()).filter(|&j| row.get(j).is_some_and(|x| x.1)).collect() } else { fits.clone() };
        let faces: Vec<u32> = could.iter().filter_map(|&j| to.get(j)).flatten().copied().take(LISTED).collect();
        let fate = match (fits.len(), faces.len()) {
            (_, 0) => Fate { status: Status::Gone, to: faces, why: "no face like it is left".into() },
            (0, _) => {
                Fate { status: Status::Unsure, to: faces, why: "gone from its place; a new face of its kind differs in size or neighbours".into() }
            }
            (1, _) => Fate { status: Status::Unsure, to: faces, why: "moved, and another face that moved could be the same one".into() },
            _ => Fate { status: Status::Unsure, to: faces, why: format!("moved, and {} new faces suit it equally", fits.len()) },
        };
        out.extend(g.iter().map(|&f| (f, fate.clone())));
    }
    for (f, fate) in out {
        if let Some(slot) = fates.get_mut(f as usize) {
            *slot = fate;
        }
    }
}

/// Whether two faces could be each other's copy: the same kind, way, radius and area.
fn copies(a: &Side, f: u32, b: &Side, g: u32, eps: f64) -> bool {
    let alike = a.card(f).zip(b.card(g)).and_then(|(x, y)| alike(x, y, eps));
    alike == Some(true) && (a.area(f) - b.area(g)).abs() <= SAME_AREA * a.area(f)
}

/// Equal faces, one of which moved: those that seem to have stayed could be the one that did (the second
/// rib of a row stands where the third stood when the row moved on by one). They are asked about together: likely
/// where they are, unsure when all of them could have moved alike. So are the other repeated faces beside them.
fn repeated(a: &Side, b: &Side, eps: f64, new_faces: &BTreeSet<u32>, gone: &BTreeSet<u32>, fates: &mut [Fate]) {
    let every = |s: &Side| (0u32..).take(s.cards.len());
    let at = |s: &Side, f: u32| s.card(f).map(|c| c.centroid).unwrap_or_default();
    let near = SAME_AREA * a.at.size;
    let equals = |f: u32| -> Vec<u32> { every(a).filter(|&h| copies(a, f, a, h, eps)).collect() };
    let mut doubted: BTreeMap<u32, bool> = BTreeMap::new();
    for &f in gone {
        let now: Vec<u32> = every(b).filter(|&g| copies(a, f, b, g, eps)).collect();
        if !now.iter().any(|g| new_faces.contains(g)) {
            continue;
        }
        let before = equals(f);
        if before.len() < 2 {
            continue;
        }
        // One shift that takes each of them to one of the new.
        let shift = now.iter().map(|&g| sub(at(b, g), at(a, f))).find(|v| {
            let lands = |h: u32| now.iter().any(|&g| length(sub(sub(at(b, g), at(a, h)), *v)) <= near);
            now.len() == before.len() && before.iter().all(|&h| lands(h))
        });
        for &h in &before {
            *doubted.entry(h).or_default() |= shift.is_some();
            let Some(fate) = fates.get_mut(h as usize) else { continue };
            let there = shift.and_then(|v| now.iter().copied().find(|&g| length(sub(sub(at(b, g), at(a, h)), v)) <= near));
            if let Some(g) = there {
                fate.to.retain(|&t| t != g);
                fate.to.push(g);
                fate.status = Status::Unsure;
                fate.why = "it is one of several equal faces, and all of them could have moved alike".into();
            } else if fate.status.certain() {
                fate.status = Status::Likely;
                fate.why = "where it was, but an equal face moved, and could be this one".into();
            }
        }
    }
    // More or fewer of them than before: one that stands where another stood could have closed up or made room.
    for f in every(a) {
        let Some(fate) = fates.get_mut(f as usize).filter(|x| x.status.certain()) else { continue };
        let [g] = fate.to[..] else { continue };
        let (before, now) = (equals(f).len(), every(b).filter(|&h| copies(b, g, b, h, eps)).count());
        if before > 1 && now != before {
            fate.status = Status::Likely;
            fate.why = format!("where it was, but of {before} equal faces there are {now} now, and they could have moved");
            doubted.entry(f).or_default();
        }
    }
    let mut next: Vec<u32> = doubted.keys().copied().collect();
    while let Some(f) = next.pop() {
        let shift = doubted.get(&f).copied().unwrap_or(false);
        for &n in a.card(f).map(|c| &c.neighbours).into_iter().flatten() {
            let Some(fate) = fates.get_mut(n as usize).filter(|x| x.status.certain()) else { continue };
            if equals(n).len() > 1 {
                fate.status = if shift { Status::Unsure } else { Status::Likely };
                fate.why = "where it was, but one of several equal faces, beside one that could have moved".into();
                doubted.insert(n, shift);
                next.push(n);
            }
        }
    }
}

/// A body moved as it is: each face is the one as far away as all the others.
fn shifted(a: &Side, b: &Side, eps: f64, fates: &mut [Fate]) {
    let middle = |s: &Side| {
        let whole: f64 = s.at.areas.iter().sum::<f64>().max(f64::MIN_POSITIVE);
        (0u32..).zip(&s.cards).fold([0.0; 3], |m, (f, c)| [0, 1, 2].map(|k| m[k] + s.area(f) / whole * c.centroid[k]))
    };
    let by = sub(middle(b), middle(a));
    if a.cards.len() != b.cards.len() || length(by) <= SAME_AREA * a.at.size {
        return;
    }
    let mut mates = Vec::new();
    for (f, card) in (0u32..).zip(&a.cards) {
        let fits = |g: &u32| {
            copies(a, f, b, *g, eps) && b.card(*g).is_some_and(|c| length(sub(sub(c.centroid, card.centroid), by)) <= SAME_AREA * a.at.size)
        };
        let found: Vec<u32> = (0u32..).take(b.cards.len()).filter(fits).collect();
        let [g] = found[..] else { return };
        mates.push(g);
    }
    for (fate, g) in fates.iter_mut().zip(mates) {
        let why = "the whole body moved".to_string();
        *fate = Fate { status: Status::Likely, to: vec![g], why };
    }
}

/// A name that was not found again for certain.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Waiting {
    /// As the design named it before.
    was: GeometryRef,
    /// The name it has while it waits.
    pub(crate) name: GeometryRef,
    pub(crate) status: Status,
    why: String,
    pub(crate) candidates: Vec<GeometryRef>,
    /// The old face's edges and middle, in the geometry's millimetres, to draw where it was.
    outline: Vec<Vec<[f64; 3]>>,
    at: Option<[f64; 3]>,
    kind: Option<Kind>,
}

/// What a face is, to tell it by: its radius when it is round.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Flat,
    Hole(f64),
    Round(f64),
    Other,
}

impl Kind {
    fn of(shape: &Shape, face: usize) -> Option<Kind> {
        let surface = shape.face_surfaces().ok()?.get(face).copied()?;
        Some(match surface {
            Some(FaceSurface::Plane { .. }) => Kind::Flat,
            // Whether it is a hole is on the side of its material.
            Some(FaceSurface::Cylinder { radius, .. }) => match Side::new(shape).ok()?.cards.get(face)?.outward {
                true => Kind::Round(radius),
                false => Kind::Hole(radius),
            },
            _ => Kind::Other,
        })
    }

    fn words(self, s: &Session) -> String {
        let wide = |r: f64| crate::units::shown_length(s, 2.0 * r);
        match self {
            Kind::Flat => "flat face".into(),
            Kind::Hole(r) => format!("hole, {} wide", wide(r)),
            Kind::Round(r) => format!("round face, {} wide", wide(r)),
            Kind::Other => "curved face".into(),
        }
    }
}

impl Waiting {
    fn message(&self) -> String {
        let of = |r: &GeometryRef| r.entity.name().unwrap_or_default().to_string();
        let could = self.candidates.iter().map(|c| format!("`{}`", of(c))).collect::<Vec<_>>().join(", ");
        let could = if could.is_empty() { String::new() } else { format!(" (could be {could})") };
        format!("the {} was not followed for certain: {}{could}", self.was, self.why)
    }
}

/// A name that followed its face.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Followed {
    from: GeometryRef,
    to: Vec<GeometryRef>,
    why: String,
    owners: Vec<String>,
    /// For a face, its area now over its area before.
    area: Option<f64>,
}

/// What opening a changed design did to the names.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Report {
    /// The bodies compared.
    pub(crate) bodies: BTreeSet<String>,
    pub(crate) followed: Vec<Followed>,
    pub(crate) waiting: Vec<Waiting>,
}

impl Report {
    pub(crate) fn json(&self) -> Value {
        json!({
            "followed": self.followed.iter().map(|f| json!({"from": f.from, "to": f.to, "why": f.why, "named_by": f.owners})).collect::<Vec<_>>(),
            "waiting": self.waiting.len(),
        })
    }

    pub(crate) fn warnings(&self) -> Vec<String> {
        let mut out: Vec<String> = self.waiting.iter().map(Waiting::message).collect();
        if !out.is_empty() {
            out.push("what waits is on no face of the design until geometry.follow settles it, or it is picked again".into());
        }
        for (f, area) in self.followed.iter().filter_map(|f| Some((f, f.area?))).filter(|(_, area)| (area - 1.0).abs() > GROWN) {
            out.push(format!(
                "the {} was followed and has {:.0} % of its former area ({}): a pressure on it now adds up to that share of the force it did, and a total force on it is spread over that share of the area",
                f.from,
                100.0 * area,
                f.owners.join(", ")
            ));
        }
        out
    }
}

/// Whether `r` waits.
pub(crate) fn waits(r: &GeometryRef) -> bool {
    r.waits()
}

fn renamed(r: &GeometryRef, name: &str) -> Option<GeometryRef> {
    GeometryRef::new(r.body.clone(), r.entity.clone().with_name(name)).ok()
}

/// Bring every name of the bodies both designs have to what its face became. `before` is the design the names are
/// of, `after` the one opened.
pub(crate) fn carry(model: &mut Model, before: &Design, after: &Design) -> Report {
    let mut report = Report::default();
    for old in &before.bodies {
        // Merged, split and cut faces are named by the model's own operations, and keep the check of names.
        let whole = |s: &Shape| !s.has_merged_faces() && s.faces().iter().all(|f| !f.name.starts_with("split:") && !f.name.starts_with("merge:"));
        if !whole(old) {
            continue;
        }
        // Whether `body` is the old one at its place.
        let stands = |body: &Shape| {
            // The cheap things first: an assembly is compared body by body.
            let alike = |a: f64, b: f64| (a - b).abs() <= SAME_LENGTH * a.max(b);
            whole(body)
                && body.faces().len() == old.faces().len()
                && matches!((old.size(), body.size()), (Ok(a), Ok(b)) if alike(a, b))
                && compare(old, body).is_ok_and(|f| f.len() == body.faces().len() && f.iter().all(|x| x.status == Status::Same))
        };
        let Some(new) = after.body(&old.name) else {
            // Its name is gone: the one body with a new name that is just this one.
            let news: Vec<&Shape> = after.bodies.iter().filter(|b| before.body(&b.name).is_none() && stands(b)).collect();
            let twins = before.bodies.iter().filter(|b| after.body(&b.name).is_none() && whole(b));
            if let [new] = news[..]
                && twins.filter(|b| compare(b, new).is_ok_and(|f| f.iter().all(|x| x.status == Status::Same))).count() == 1
            {
                rename_body(model, old, new, &mut report);
            }
            continue;
        };
        let Ok(mut fates) = Some(new).filter(|n| whole(n)).ok_or(String::new()).and_then(|n| compare(old, n)) else { continue };
        // Two bodies that changed places, or names.
        if !fates.iter().any(|f| f.status.certain())
            && let Some(other) = after.bodies.iter().find(|b| b.name != old.name && stands(b))
        {
            for fate in &mut fates {
                fate.status = fate.status.max(Status::Unsure);
                fate.why = format!("{}, and body `{}` is now what this one was", fate.why, other.name);
            }
        }
        report.bodies.insert(old.name.clone());
        carry_body(model, old, new, &fates, &mut report);
    }
    for w in &report.waiting {
        model.mark_sets_in_doubt(&w.name, &format!("the design was opened again changed, and the {} was not found again for certain", w.was));
    }
    report
}

/// Move what sets and size controls name of body `old` to `new`, the same body under another name.
fn rename_body(model: &mut Model, old: &Shape, new: &Shape, report: &mut Report) {
    let Ok(fates) = compare(old, new) else { return };
    let ends = Ends::new(old, new, &fates);
    let uses = model.name_uses();
    let refs: BTreeSet<&GeometryRef> = uses.iter().map(|u| &u.reference).filter(|r| r.body == old.name).collect();
    let mut owners = BTreeSet::new();
    for r in refs {
        // The same reference on the new body.
        let there = |n: &GeometryRef| GeometryRef::new(new.name.clone(), n.entity.clone()).ok();
        let to: Vec<GeometryRef> = match &r.entity {
            Entity::Body => there(r).into_iter().collect(),
            Entity::Face(_) => face_fate(r, old, new, &fates).map(|(_, to)| to).unwrap_or_default().iter().filter_map(there).collect(),
            _ => ends.fate(r).filter(|(f, _)| f.status.certain()).map(|(_, to)| to).unwrap_or_default().iter().filter_map(there).collect(),
        };
        if !to.is_empty() {
            model.replace_in_regions(r, &to);
            owners.extend(uses.iter().filter(|u| &u.reference == r).map(|u| u.owner.clone()));
        }
    }
    let body = |n: &str| GeometryRef::body(n.to_string()).ok();
    if let (false, Some(from), Some(to)) = (owners.is_empty(), body(&old.name), body(&new.name)) {
        let why = "the same body at the same place, under another name".into();
        report.followed.push(Followed { from, to: vec![to], why, owners: owners.into_iter().collect(), area: None });
    }
}

fn carry_body(model: &mut Model, old: &Shape, new: &Shape, fates: &[Fate], report: &mut Report) {
    let uses = model.name_uses();
    let refs: BTreeSet<GeometryRef> = uses
        .iter()
        .map(|u| &u.reference)
        .chain(model.classification().entities())
        .filter(|r| r.body == old.name && r.entity != Entity::Body && !waits(r))
        .cloned()
        .collect();
    let owners =
        |r: &GeometryRef| uses.iter().filter(|u| &u.reference == r).map(|u| u.owner.clone()).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
    let mut moves: Vec<(GeometryRef, Fate, Vec<GeometryRef>)> = Vec::new();
    let ends = Ends::new(old, new, fates);
    for r in refs {
        let Some((fate, to)) = (match &r.entity {
            Entity::Face(_) => face_fate(&r, old, new, fates),
            _ => ends.fate(&r),
        }) else {
            continue;
        };
        moves.push((r, fate, to));
    }
    let areas = fates.iter().any(|f| f.status == Status::Reshaped).then(|| Some((Located::new(old)?.areas, Located::new(new)?.areas))).flatten();
    let grown = |was: &GeometryRef, to: &[GeometryRef]| -> Option<f64> {
        let (before, after) = areas.as_ref().filter(|_| matches!(was.entity, Entity::Face(_)))?;
        let on = |s: &Shape, areas: &[f64], named: &[GeometryRef]| -> f64 {
            let picked = |n: &str| named.iter().any(|r| renamed(r, n).is_some_and(|g| r.selects(&g)));
            s.faces().iter().zip(areas).filter(|(f, _)| picked(&f.name)).map(|(_, a)| a).sum()
        };
        Some(on(new, after, to) / on(old, before, std::slice::from_ref(was))).filter(|x| x.is_finite())
    };
    // What stays as it is named stays; everything else leaves its name first, so names can change places.
    moves.retain(|(r, fate, to)| {
        let stays = fate.status.certain() && matches!(&to[..], [only] if only == r);
        if stays && fate.status == Status::Reshaped {
            let named_by = owners(r);
            if !named_by.is_empty() {
                report.followed.push(Followed { from: r.clone(), to: to.clone(), why: fate.why.clone(), owners: named_by, area: grown(r, to) });
            }
        }
        !stays
    });
    let taken: BTreeSet<GeometryRef> =
        model.name_uses().into_iter().map(|u| u.reference).chain(model.classification().entities().iter().cloned()).collect();
    let mut left = Vec::new();
    for (r, fate, to) in moves {
        let base = r.entity.name().unwrap_or_default();
        let free = (1..1000).map(|k| if k == 1 { format!("{base}{BEFORE}") } else { format!("{base}{BEFORE} {k}") });
        let Some(name) = free.filter_map(|n| renamed(&r, &n)).find(|n| !taken.contains(n)) else { continue };
        if model.rename_entity(&r, &name).is_ok() {
            left.push((r, name, fate, to));
        }
    }
    for (was, name, fate, to) in left {
        let named_by = owners(&was);
        let mut why = fate.why.clone();
        if fate.status.certain() {
            match settle(model, &name, &to) {
                Ok(()) => {
                    if !named_by.is_empty() {
                        let area = grown(&was, &to);
                        report.followed.push(Followed { from: was, to, why, owners: named_by, area });
                    }
                    continue;
                }
                Err(e) => why = e.to_string(),
            }
        }
        if !named_by.is_empty() {
            let status = if fate.status.certain() { Status::Unsure } else { fate.status };
            let face = was.entity.name().and_then(|n| old.face_index(n)).filter(|_| matches!(was.entity, Entity::Face(_)));
            let outline = face.map(|f| ends.old.0.iter().filter(|e| e.faces.contains(&f)).map(|e| e.points.clone()).collect()).unwrap_or_default();
            let at = was.entity.name().filter(|_| face.is_some()).and_then(|n| old.face_centre(n).ok());
            let kind = face.and_then(|f| Kind::of(old, f as usize));
            report.waiting.push(Waiting { was, name, status, why, candidates: to, outline, at, kind });
        }
    }
}

/// What the faces `r` selects became together.
fn face_fate(r: &GeometryRef, old: &Shape, new: &Shape, fates: &[Fate]) -> Option<(Fate, Vec<GeometryRef>)> {
    let selected = |s: &Shape| -> Vec<u32> {
        let is = |n: &str| renamed(r, n).is_some_and(|g| r.selects(&g));
        (0u32..).zip(s.faces()).filter(|(_, f)| is(&f.name)).map(|(i, _)| i).collect()
    };
    let mine: Vec<&Fate> = selected(old).iter().filter_map(|&i| fates.get(i as usize)).collect();
    let worst = mine.iter().max_by_key(|f| f.status)?;
    let to: BTreeSet<u32> = mine.iter().flat_map(|f| &f.to).copied().collect();
    let fate = Fate { status: worst.status, to: to.iter().copied().collect(), why: worst.why.clone() };
    // The plain name still selects exactly these.
    let names = if !to.is_empty() && to.iter().copied().eq(selected(new)) {
        vec![r.clone()]
    } else {
        to.iter().filter_map(|&g| new.faces().get(g as usize)).filter_map(|f| renamed(r, &f.name)).collect()
    };
    Some((fate, names))
}

/// The edges and vertices of both bodies.
struct Ends<'a> {
    fates: &'a [Fate],
    old: (Vec<fieldcraft_geometry::Edge>, Vec<fieldcraft_geometry::Vertex>),
    new: (Vec<fieldcraft_geometry::Edge>, Vec<fieldcraft_geometry::Vertex>),
    eps: f64,
}

impl<'a> Ends<'a> {
    fn new(old: &Shape, new: &Shape, fates: &'a [Fate]) -> Ends<'a> {
        let eps = SAME_LENGTH * old.size().unwrap_or(0.0).max(new.size().unwrap_or(0.0));
        Ends { fates, old: old.edges_and_vertices().unwrap_or_default(), new: new.edges_and_vertices().unwrap_or_default(), eps }
    }

    /// An edge is the one between what its faces became, a vertex the one at its place.
    fn fate(&self, r: &GeometryRef) -> Option<(Fate, Vec<GeometryRef>)> {
        let unsure = |why: &str, to: Vec<GeometryRef>| Some((Fate { status: Status::Unsure, to: Vec::new(), why: why.into() }, to));
        let is = |n: &str| renamed(r, n).is_some_and(|g| r.selects(&g));
        if matches!(r.entity, Entity::Vertex(_)) {
            let v = self.old.1.iter().find(|v| is(&v.name))?;
            let near = self.new.1.iter().find(|n| length(sub(n.point, v.point)) <= self.eps);
            // Another corner can lie where this one was: it is this one where the faces that met there still meet.
            let became: BTreeSet<u32> = self
                .meeting(&self.old.0, v.point)
                .iter()
                .filter_map(|&f| self.fates.get(f as usize))
                .filter(|f| f.status.certain())
                .flat_map(|f| f.to.iter().copied())
                .collect();
            if near.is_some_and(|n| !self.meeting(&self.new.0, n.point).is_subset(&became)) {
                return unsure("a corner is where it was, but between other faces", near.and_then(|n| renamed(r, &n.name)).into_iter().collect());
            }
            return match near.and_then(|n| renamed(r, &n.name)) {
                Some(to) => Some((Fate { status: Status::Same, to: Vec::new(), why: "where it was".into() }, vec![to])),
                None => unsure("no corner of the design is where it was", Vec::new()),
            };
        }
        let mine: Vec<_> = self.old.0.iter().filter(|e| is(&e.name)).collect();
        let first = mine.first()?;
        let mut sides: Vec<&Fate> = Vec::new();
        for f in &first.faces {
            sides.push(self.fates.get(*f as usize)?);
        }
        let between: Vec<_> = self
            .new
            .0
            .iter()
            .filter(|e| match (&e.faces[..], &sides[..]) {
                ([g, h], [x, y]) => x.to.contains(g) && y.to.contains(h) || x.to.contains(h) && y.to.contains(g),
                ([g], [x]) => x.to.contains(g),
                _ => false,
            })
            .collect();
        let names: Vec<GeometryRef> = between.iter().take(LISTED).filter_map(|e| renamed(r, &e.name)).collect();
        if !sides.iter().all(|x| x.status.certain()) {
            return unsure("a face it borders was not found again for certain", names);
        }
        // One before and one now, or the one that is where it was.
        let placed: Vec<_> = between.iter().filter(|e| mine.len() == 1 && self.same_place(first, e)).copied().collect();
        match (mine.len(), &between[..], &placed[..]) {
            (_, [], _) => unsure("its faces no longer meet", Vec::new()),
            (1, [e], _) | (1, _, [e]) => {
                Some((Fate { status: Status::Same, to: Vec::new(), why: "between the same faces".into() }, renamed(r, &e.name).into_iter().collect()))
            }
            _ => unsure("its faces meet in more than one edge", names),
        }
    }

    /// The faces that meet at a corner: those of the edges that end there.
    fn meeting(&self, edges: &[fieldcraft_geometry::Edge], at: [f64; 3]) -> BTreeSet<u32> {
        let ends = |e: &fieldcraft_geometry::Edge| [e.points.first(), e.points.last()].into_iter().flatten().any(|p| length(sub(*p, at)) <= self.eps);
        edges.iter().filter(|e| ends(e)).flat_map(|e| e.faces.iter().copied()).collect()
    }

    fn same_place(&self, a: &fieldcraft_geometry::Edge, b: &fieldcraft_geometry::Edge) -> bool {
        match (a.point_at(0.5), b.point_at(0.5)) {
            (Some(p), Some(q)) => length(sub(p, q)) <= self.eps && (a.length - b.length).abs() <= self.eps,
            _ => false,
        }
    }
}

/// Move everything that names `from`, which waits, to `to`: sets and size controls to all of them, a seed or
/// another meshing instruction to the one there must be.
fn settle(model: &mut Model, from: &GeometryRef, to: &[GeometryRef]) -> Result<()> {
    let Some(first) = to.first() else { return Err(EngineError::Params("no face to move it to".into())) };
    let mut trial = model.clone();
    trial.replace_in_regions(from, to);
    let left: Vec<String> = trial.name_uses().into_iter().filter(|u| &u.reference == from).map(|u| u.owner).collect();
    if !left.is_empty() && to.len() > 1 {
        return Err(EngineError::Params(format!("{} takes one, and it became {}: pick it again", left.join(", "), to.len())));
    }
    match trial.rename_entity(from, first) {
        Ok(_) => {}
        // Only the old mesh's tag is left, and the mesh has the other name too: it goes with the mesh.
        Err(_) if left.is_empty() => {}
        Err(e) => return Err(e.into()),
    }
    trial.clear_doubt(to, waits);
    *model = trial;
    Ok(())
}

/// Draw where the faces that wait were, over the design as it is now, until nothing waits.
pub(crate) fn mark(s: &mut Session) {
    let named: BTreeSet<GeometryRef> = s.model.name_uses().into_iter().map(|u| u.reference).collect();
    let marks: Vec<crate::view::GeometryMark> = s
        .follow
        .iter()
        .filter(|w| named.contains(&w.name))
        .filter_map(|w| Some((w, w.at?)))
        .flat_map(|(w, at)| w.outline.iter().map(move |path| crate::view::GeometryMark { faces: Vec::new(), path: path.clone(), at, small: None }))
        .collect();
    s.geometry_marks =
        s.design.as_ref().filter(|_| !marks.is_empty()).map(|d| Arc::new(crate::view::GeometryMarks { design: Arc::downgrade(d), marks }));
}

fn listed(s: &Session) -> Vec<Value> {
    let uses = s.model.name_uses();
    let mut open: BTreeMap<GeometryRef, BTreeSet<String>> = BTreeMap::new();
    for u in uses.into_iter().filter(|u| waits(&u.reference)) {
        open.entry(u.reference).or_default().insert(u.owner);
    }
    let known: BTreeMap<&GeometryRef, &Waiting> = s.follow.iter().map(|w| (&w.name, w)).collect();
    open.iter()
        .map(|(name, owners)| match known.get(name) {
            Some(w) => json!({
                "from": name, "was": w.was, "status": w.status.name(), "why": w.why, "named_by": owners,
                "is": w.kind.map(|k| k.words(s)), "centre": w.at.and_then(|p| shown_point(s, p)),
                "candidates": w.candidates.iter().map(|c| candidate(s, c)).collect::<Vec<_>>(),
            }),
            None => json!({"from": name, "status": "gone", "why": "the design it was compared with is no longer open", "named_by": owners, "candidates": []}),
        })
        .collect()
}

/// A point of the geometry in the display units.
fn shown_point(s: &Session, p: [f64; 3]) -> Option<[f64; 3]> {
    let mm = crate::units::geometry();
    let shown = |x: f64| s.units().express(Quantity::Length, mm.to_si(Quantity::Length, x).ok()?).ok();
    Some([shown(p[0])?, shown(p[1])?, shown(p[2])?])
}

/// A candidate with where it is and what, to tell it by.
fn candidate(s: &Session, r: &GeometryRef) -> Value {
    let shape = s.design.as_deref().and_then(|d| d.body(&r.body));
    let at = shape.zip(r.entity.name()).and_then(|(b, n)| b.face_centre(n).ok()).and_then(|p| shown_point(s, p));
    let face = shape.zip(r.entity.name()).and_then(|(b, n)| Some((b, b.face_index(n)?)));
    let kind = face.filter(|_| matches!(r.entity, Entity::Face(_))).and_then(|(b, f)| Kind::of(b, f as usize));
    json!({"reference": r, "centre": at, "is": kind.map(|k| k.words(s))})
}

fn follow(s: &mut Session, p: &Value) -> Result<Value> {
    #[derive(serde::Deserialize)]
    struct Row {
        from: String,
        from_body: String,
        #[serde(flatten)]
        to: GeometryRef,
    }
    let mut rows: Vec<(GeometryRef, Vec<GeometryRef>)> = Vec::new();
    for row in super::opt::<Vec<Row>>(p, "map")?.unwrap_or_default() {
        let from = GeometryRef::new(row.from_body, row.to.entity.clone().with_name(&row.from))?;
        match rows.iter_mut().find(|(f, _)| *f == from) {
            Some((_, to)) => to.push(row.to),
            None => rows.push((from, vec![row.to])),
        }
    }
    match p.get("accept").map(|v| v.as_str()) {
        None => {}
        Some(Some("likely")) => {
            let named: BTreeSet<GeometryRef> = s.model.name_uses().into_iter().map(|u| u.reference).collect();
            let likely = s.follow.iter().filter(|w| w.status == Status::Likely && named.contains(&w.name));
            rows.extend(likely.map(|w| (w.name.clone(), w.candidates.clone())));
        }
        Some(_) => return Err(EngineError::Params(r#"`accept` must be "likely""#.into())),
    }
    let mut moved = Vec::new();
    for (from, to) in rows {
        if !waits(&from) {
            return Err(EngineError::Params(format!("the {from} does not wait: geometry.follow lists what does")));
        }
        for t in &to {
            let design = s.design.as_deref();
            let name = t.entity.name().unwrap_or_default();
            let known = design.and_then(|d| d.body(&t.body)).is_some_and(|b| match &t.entity {
                Entity::Face(_) => b.faces().iter().any(|f| f.name == name),
                Entity::Edge(_) => b.edges().is_ok_and(|e| e.iter().any(|e| e.name == name)),
                Entity::Vertex(_) => b.vertices().is_ok_and(|v| v.iter().any(|v| v.name == name)),
                Entity::Body => false,
            });
            if !known || t.entity.kind() != from.entity.kind() {
                return Err(EngineError::Params(format!(
                    "the {from} cannot be moved to the {t}: it must be of the same kind, and in the open design"
                )));
            }
        }
        settle(&mut s.model, &from, &to)?;
        moved.push(json!({"from": from, "to": to}));
    }
    mark(s);
    Ok(json!({"moved": moved, "waiting": listed(s)}))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bracket: a base of `length` × 60 × 10 mm and a wall, a fillet between them, two bolt holes of 10 mm
    /// through the base at `bolts` and a pin hole of 12 mm through the wall at height `pin`, then `more`.
    fn bracket(length: f64, bolts: [[f64; 2]; 2], pin: f64, fillet: bool, more: &[Value]) -> Vec<u8> {
        let hole = |base: [f64; 3], axis: &str, radius: f64| json!({"command": "solid.cylinder", "params": {"base": base, "axis": axis, "radius": radius, "height": 12, "operation": "cut", "targets": ["Part"]}});
        let mut c = vec![
            json!({"command": "solid.box", "params": {"body_name": "Part", "corner": [0, 0, 0], "length": length, "width": 60, "height": 10}}),
            json!({"command": "solid.box", "params": {"corner": [0, 0, 10], "length": 10, "width": 60, "height": 60, "operation": "join", "targets": ["Part"]}}),
        ];
        if fillet {
            c.push(json!({"command": "solid.fillet", "params": {"edges": [[10, 30, 10]], "radius": 8}}));
        }
        c.extend(bolts.map(|[x, y]| hole([x, y, -1.0], "Z", 5.0)));
        c.push(hole([-1.0, 30.0, pin], "X", 6.0));
        c.extend(more.iter().cloned());
        fieldcraft_geometry::script_design(&json!({"commands": c}).to_string()).unwrap()
    }

    const BOLTS: [[f64; 2]; 2] = [[70.0, 15.0], [70.0, 45.0]];

    fn block(corner: [f64; 3], size: [f64; 3], operation: &str) -> Value {
        json!({"command": "solid.box", "params": {"corner": corner, "length": size[0], "width": size[1], "height": size[2], "operation": operation, "targets": ["Part"]}})
    }

    /// A face by what it is on the bracket: the end of the base, its top, the back of the wall, the holes.
    fn face(side: &Side, what: &str, at: [f64; 3]) -> Vec<u32> {
        let is = |c: &Card| match (what, c.surface) {
            ("plane", Some(FaceSurface::Plane { normal, point })) => {
                let axis = (0..3).max_by(|&i, &j| at[i].abs().total_cmp(&at[j].abs())).unwrap();
                normal[axis] * at[axis].signum() > 0.99 && (point[axis] - at[axis].abs()).abs() < 1e-6
            }
            ("round", Some(FaceSurface::Cylinder { origin, axis, .. })) => off_line(at, origin, axis) < 1e-6,
            _ => false,
        };
        (0u32..).zip(&side.cards).filter(|(_, c)| is(c)).map(|(i, _)| i).collect()
    }

    /// Five changes, and some to be careful with: what each face the setup would name became, by place.
    #[test]
    fn faces_follow_a_change_or_wait() {
        let shape = |bytes: &[u8]| fieldcraft_geometry::open_design(bytes).unwrap().bodies.remove(0);
        let before = shape(&bracket(100.0, BOLTS, 50.0, true, &[]));
        let old = Side::new(&before).unwrap();
        // The faces looked at: what, and where before. A plane by its height along its normal, never zero here.
        let (end, top, wall) = (("plane", [100.0, 0.0, 0.0]), ("plane", [0.0, 0.0, 10.0]), ("plane", [0.0, 60.0, 0.0]));
        let (first, second, pin, fillet) =
            (("round", [70.0, 15.0, 5.0]), ("round", [70.0, 45.0, 5.0]), ("round", [5.0, 30.0, 50.0]), ("round", [18.0, 30.0, 18.0]));
        use Status::*;
        type Row = ((&'static str, [f64; 3]), Status, Vec<(&'static str, [f64; 3])>);
        let still = |list: &[(&'static str, [f64; 3])]| -> Vec<Row> { list.iter().map(|&f| (f, Same, vec![f])).collect() };
        let rib = block([10.0, 27.0, 10.0], [30.0, 6.0, 30.0], "join");
        let moved_end = ("plane", [120.0, 0.0, 0.0]);
        let cases: Vec<(&str, Vec<u8>, Vec<Row>)> = vec![
            ("nothing", bracket(100.0, BOLTS, 50.0, true, &[]), still(&[end, top, wall, first, second, pin, fillet])),
            (
                "a notch in the end",
                bracket(100.0, BOLTS, 50.0, true, &[block([90.0, 25.0, 0.0], [10.0, 10.0, 10.0], "cut")]),
                [still(&[wall, first, second, pin, fillet]), vec![(end, Reshaped, vec![end]), (top, Reshaped, vec![top])]].concat(),
            ),
            (
                "the pin hole moved",
                bracket(100.0, BOLTS, 55.0, true, &[]),
                [still(&[end, top, wall, first, second, fillet]), vec![(pin, Likely, vec![("round", [5.0, 30.0, 55.0])])]].concat(),
            ),
            (
                "a rib added",
                bracket(100.0, BOLTS, 50.0, true, std::slice::from_ref(&rib)),
                [still(&[end, wall, first, second, pin]), vec![(top, Reshaped, vec![top]), (fillet, Reshaped, vec![fillet])]].concat(),
            ),
            (
                "longer",
                bracket(120.0, BOLTS, 50.0, true, &[]),
                [
                    still(&[first, second, pin, fillet]),
                    vec![(end, Likely, vec![moved_end]), (top, Reshaped, vec![top]), (wall, Reshaped, vec![wall])],
                ]
                .concat(),
            ),
            (
                "no fillet",
                bracket(100.0, BOLTS, 50.0, false, &[]),
                [still(&[end, first, second, pin]), vec![(fillet, Gone, vec![]), (top, Reshaped, vec![top])]].concat(),
            ),
            (
                "both bolts moved: either could be either",
                bracket(100.0, [[75.0, 15.0], [75.0, 45.0]], 50.0, true, &[]),
                [
                    still(&[end, wall, pin]),
                    [first, second].map(|h| (h, Unsure, vec![("round", [75.0, 15.0, 5.0]), ("round", [75.0, 45.0, 5.0])])).to_vec(),
                ]
                .concat(),
            ),
            (
                "longer, with a step whose wall is where the end was",
                bracket(120.0, BOLTS, 50.0, true, &[block([100.0, 0.0, 5.0], [20.0, 60.0, 5.0], "cut")]),
                [still(&[top, first, second, pin]), vec![(end, Unsure, vec![end, moved_end])]].concat(),
            ),
            (
                "longer, with a rib and a notch in the new end",
                bracket(120.0, BOLTS, 50.0, true, &[rib, block([110.0, 25.0, 0.0], [10.0, 10.0, 10.0], "cut")]),
                [still(&[first, second, pin]), vec![(end, Unsure, vec![moved_end, ("plane", [110.0, 0.0, 0.0])])]].concat(),
            ),
        ];
        let mut cases = cases;
        cases.push((
            "a narrower piece on the end: the shoulder or the new end",
            bracket(100.0, BOLTS, 50.0, true, &[block([100.0, 10.0, 2.0], [20.0, 40.0, 6.0], "join")]),
            [still(&[top, wall, first, second, pin]), vec![(end, Unsure, vec![end, moved_end])]].concat(),
        ));
        cases.push((
            "a pocket that leaves a rim of the top",
            bracket(100.0, BOLTS, 50.0, false, &[block([12.0, 2.0, 5.0], [86.0, 56.0, 10.0], "cut")]),
            vec![(top, Unsure, vec![top]), (end, Same, vec![end])],
        ));
        cases.push((
            "one bolt moved: the other could be it",
            bracket(100.0, [[75.0, 15.0], BOLTS[1]], 50.0, true, &[]),
            [still(&[end, wall, pin]), vec![(first, Likely, vec![("round", [75.0, 15.0, 5.0])]), (second, Likely, vec![second])]].concat(),
        ));
        for (name, bytes, rows) in cases {
            let after = shape(&bytes);
            let new = Side::new(&after).unwrap();
            let fates = compare(&before, &after).unwrap();
            for ((what, at), status, to) in rows {
                let was = face(&old, what, at);
                assert!(!was.is_empty(), "{name}: {what} {at:?}");
                let got: BTreeSet<u32> = was.iter().flat_map(|&f| fates[f as usize].to.clone()).collect();
                let want: BTreeSet<u32> = to.iter().flat_map(|(w, p)| face(&new, w, *p)).collect();
                assert!(to.is_empty() || !want.is_empty(), "{name}: {to:?}");
                for &f in &was {
                    assert_eq!(fates[f as usize].status, status, "{name}: {what} {at:?}: {:?}", fates[f as usize]);
                }
                assert_eq!(got, want, "{name}: {what} {at:?}");
            }
        }
    }

    /// The file changes while the model is closed: the copy the model was saved with is what the new one is compared to.
    #[test]
    fn a_setup_follows_a_file_changed_while_the_model_was_closed() {
        let dir = crate::tests::TempDir::new();
        let step = dir.path().join("part.step");
        let write = |design: Vec<u8>| {
            let (_d, path) = crate::tests::design_file(&design);
            let mut s = Session::default();
            s.execute("geometry.open", &json!({"path": path})).unwrap();
            let _ = std::fs::remove_file(&step);
            s.execute("geometry.export.step", &json!({"path": step})).unwrap();
        };
        let of = |s: &Session, set: &str| s.model.sets()[set].geometry.clone();
        let on = |s: &Session, what: &str, p: [f64; 3]| -> Vec<GeometryRef> {
            let shape = &s.design.as_deref().unwrap().bodies[0];
            let side = Side::new(shape).unwrap();
            face(&side, what, p).iter().map(|&f| GeometryRef::face("Part", &shape.faces()[f as usize].name).unwrap()).collect()
        };
        write(bracket(100.0, BOLTS, 50.0, false, &[]));
        let mut s = Session::default();
        s.execute("geometry.open", &json!({"path": step})).unwrap();
        for (name, at) in [("top", ("plane", [0.0, 0.0, 10.0])), ("end", ("plane", [100.0, 0.0, 0.0])), ("pin", ("round", [5.0, 30.0, 50.0]))] {
            let geometry = on(&s, at.0, at.1);
            s.execute("model.set.create", &json!({"name": name, "geometry": geometry})).unwrap();
        }
        let file = dir.path().join("m.fc");
        s.execute("file.save", &json!({"path": file})).unwrap();
        write(bracket(120.0, BOLTS, 50.0, false, &[block([40.0, 25.0, 0.0], [10.0, 10.0, 10.0], "cut")]));
        let mut t = Session::default();
        t.execute("file.open", &json!({"path": file})).unwrap();
        assert!(t.is_dirty(), "the names moved");
        assert_eq!(of(&t, "top"), on(&t, "plane", [0.0, 0.0, 10.0]));
        assert_eq!(of(&t, "pin"), on(&t, "round", [5.0, 30.0, 50.0]));
        assert!(of(&t, "end").iter().all(waits));
        assert_eq!(t.execute("geometry.follow", &json!({"accept": "likely"})).unwrap()["waiting"], json!([]));
        assert_eq!(of(&t, "end"), on(&t, "plane", [120.0, 0.0, 0.0]));
        // Saved again it is of the new file, and opens without a word.
        t.execute("file.save", &json!({"path": file})).unwrap();
        let mut u = Session::default();
        u.execute("file.open", &json!({"path": file})).unwrap();
        assert!(!u.is_dirty() && of(&u, "end") == of(&t, "end"));
    }

    fn design(commands: Vec<Value>) -> Design {
        let bytes = fieldcraft_geometry::script_design(&json!({"commands": commands}).to_string()).unwrap();
        fieldcraft_geometry::open_design(&bytes).unwrap()
    }

    /// A row of equal ribs moved on by one pitch: two of them stand where their neighbours stood, and nothing in the
    /// file tells. Every face of a rib asks, with both it could be.
    #[test]
    fn a_row_moved_by_its_pitch_asks() {
        let row = |at: [f64; 3]| {
            let mut c =
                vec![json!({"command": "solid.box", "params": {"body_name": "Part", "corner": [0, 0, 0], "length": 100, "width": 40, "height": 10}})];
            c.extend(at.map(|x| block([x, 0.0, 10.0], [4.0, 40.0, 20.0], "join")));
            design(c).bodies.remove(0)
        };
        let (before, after) = (row([20.0, 40.0, 60.0]), row([40.0, 60.0, 80.0]));
        let (old, new) = (Side::new(&before).unwrap(), Side::new(&after).unwrap());
        let fates = compare(&before, &after).unwrap();
        let mut looked = 0;
        for (card, fate) in old.cards.iter().zip(&fates).filter(|(c, _)| c.centroid[2] > 15.0) {
            assert_eq!((fate.status, fate.to.len()), (Status::Unsure, 2), "{fate:?}");
            let by = |g: u32| new.card(g).unwrap().centroid[0] - card.centroid[0];
            assert!(fate.to.iter().any(|&g| (by(g) - 20.0).abs() < 1e-6), "the one it is, {fate:?}");
            looked += 1;
        }
        assert_eq!(looked, 9, "top and two sides of three ribs");
    }

    /// One of a row is gone, or there is one more: those that stand where one stood could have closed up. A plate that
    /// got thinner has as many equal holes as before, and is asked nothing.
    #[test]
    fn a_row_with_another_number_asks() {
        let row = |at: &[f64], thick: f64| {
            let mut c = vec![
                json!({"command": "solid.box", "params": {"body_name": "Part", "corner": [0, 0, 10.0 - thick], "length": 100, "width": 40, "height": thick}}),
            ];
            c.extend(at.iter().map(|x| block([*x, 0.0, 10.0], [4.0, 40.0, 20.0], "join")));
            c.extend([30.0, 90.0].map(|x| json!({"command": "solid.cylinder", "params": {"base": [x, 20, -1], "axis": "Z", "radius": 2, "height": 12, "operation": "cut", "targets": ["Part"]}})));
            design(c).bodies.remove(0)
        };
        let before = row(&[20.0, 40.0, 60.0], 10.0);
        let side = Side::new(&before).unwrap();
        let asked = |after: &Shape, what: &dyn Fn(&Card) -> bool| -> Vec<bool> {
            let fates = compare(&before, after).unwrap();
            side.cards.iter().zip(&fates).filter(|(c, _)| what(c)).map(|(_, f)| !f.status.certain()).collect()
        };
        let ribs = |c: &Card| c.centroid[2] > 15.0;
        let holes = |c: &Card| matches!(c.surface, Some(FaceSurface::Cylinder { .. }));
        for at in [&[20.0, 40.0][..], &[20.0, 60.0], &[20.0, 40.0, 60.0, 80.0]] {
            assert_eq!(asked(&row(at, 10.0), &ribs), [true; 9], "{at:?}");
        }
        assert_eq!(asked(&row(&[20.0, 40.0, 60.0], 8.0), &ribs), [false; 9]);
        assert_eq!(asked(&row(&[20.0, 40.0, 60.0], 8.0), &holes), [false; 2]);
    }

    /// Bodies: one more, one gone, another order change nothing for the others; one under another name is followed;
    /// one that moved asks; two that changed places ask and say so.
    #[test]
    fn bodies_follow_or_ask() {
        let parts = |l: &[(&str, f64)]| {
            let boxes = l.iter().enumerate().map(|(i, (n, x))| {
                let mut p = json!({"body_name": n, "corner": [x, 0, 0], "length": 10, "width": 20, "height": 30});
                if i > 0 {
                    p["operation"] = json!("new_body");
                }
                json!({"command": "solid.box", "params": p})
            });
            design(boxes.collect())
        };
        let before = parts(&[("A", 0.0), ("B", 50.0)]);
        let run = |after: Design| {
            let mut m = Model::default();
            for body in &before.bodies {
                let face = GeometryRef::face(&body.name, &body.faces()[0].name).unwrap();
                let geometry = vec![GeometryRef::body(&body.name).unwrap(), face];
                m.add_set(&body.name, fieldcraft_model::Set { geometry, ..Default::default() }).unwrap();
            }
            let report = carry(&mut m, &before, &after);
            let bodies = |n: &str| m.sets()[n].geometry.iter().map(|g| g.body.clone()).collect::<Vec<_>>();
            (
                report.waiting.iter().map(|w| (w.was.body.clone(), w.status, w.why.contains("is now what"))).collect::<Vec<_>>(),
                bodies("A"),
                bodies("B"),
            )
        };
        let same = |b: &str| vec![b.to_string(); 2];
        let s = |t: &str| t.to_string();
        assert_eq!(run(parts(&[("B", 50.0), ("New", 25.0), ("A", 0.0)])), (vec![], same("A"), same("B")), "one more, another order");
        assert_eq!(run(parts(&[("A", 0.0)])), (vec![], same("A"), same("B")), "gone: said by the check, as before");
        assert_eq!(run(parts(&[("A", 0.0), ("C", 50.0)])), (vec![], same("A"), same("C")), "another name");
        assert_eq!(run(parts(&[("A", 0.0), ("B", 70.0)])), (vec![(s("B"), Status::Likely, false)], same("A"), same("B")), "moved");
        let swapped = vec![(s("A"), Status::Unsure, true), (s("B"), Status::Unsure, true)];
        assert_eq!(run(parts(&[("B", 0.0), ("A", 50.0)])), (swapped, same("A"), same("B")), "changed places");
    }

    /// The whole way: a STEP file opened, set up, changed and opened again. What waits is no face of the design:
    /// a new mesh is refused while a load or support names it, also when the rest of its set was found, also after a
    /// save. A yes moves it, and undo brings the question back.
    #[test]
    fn a_setup_follows_a_changed_step_file() {
        let dir = crate::tests::TempDir::new();
        let step = dir.path().join("part.step");
        let write = |design: Vec<u8>| {
            let (_d, path) = crate::tests::design_file(&design);
            let mut s = Session::default();
            s.execute("geometry.open", &json!({"path": path})).unwrap();
            let _ = std::fs::remove_file(&step);
            s.execute("geometry.export.step", &json!({"path": step})).unwrap();
        };
        let at = |s: &Session, what: &str, p: [f64; 3]| -> Vec<Value> {
            let shape = &s.design.as_deref().unwrap().bodies[0];
            let side = Side::new(shape).unwrap();
            face(&side, what, p).iter().map(|&f| json!({"body": "Part", "face": shape.faces()[f as usize].name})).collect()
        };
        write(bracket(100.0, BOLTS, 50.0, false, &[]));
        let mut s = Session::default();
        s.execute("geometry.open", &json!({"path": step})).unwrap();
        let bolts = [at(&s, "round", [70.0, 15.0, 5.0]), at(&s, "round", [70.0, 45.0, 5.0])].concat();
        let end = at(&s, "plane", [100.0, 0.0, 0.0]);
        s.run_script(&json!([
            {"command": "model.set.create", "params": {"name": "all", "geometry": [{"body": "Part"}]}},
            {"command": "model.set.create", "params": {"name": "bolts", "geometry": bolts}},
            {"command": "model.set.create", "params": {"name": "end", "geometry": end}},
            {"command": "model.material.create", "params": {"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}}},
            {"command": "model.section.create", "params": {"name": "s", "set": "all", "material": "Steel", "kind": {"type": "shell", "thickness": 1}}},
            {"command": "model.boundary_condition.create", "params": {"name": "fix", "type": "fixed", "target": {"set": "bolts"}}},
            {"command": "model.load.create", "params": {"name": "F", "type": "force", "target": {"set": "end"}, "vector": [0, 0, -100]}},
            {"command": "model.step.create", "params": {"name": "S", "procedure": {"type": "static"}, "boundary_conditions": ["fix"], "loads": ["F"]}},
            {"command": "mesh.shell", "params": {"size": 20}},
        ]))
        .unwrap();
        // The notch numbers the faces anew, and one bolt hole moves.
        write(bracket(100.0, [[75.0, 15.0], BOLTS[1]], 50.0, false, &[block([90.0, 25.0, 0.0], [10.0, 10.0, 10.0], "cut")]));
        let r = s.execute("geometry.open", &json!({"path": step})).unwrap();
        assert_eq!(r["follow"]["waiting"], 2, "{r}");
        // 600 mm² with a notch of 100.
        assert!(r["warnings"].to_string().contains("was followed and has 83 % of its former area"), "{r}");
        let names = |s: &Session, set: &str| s.model.sets()[set].geometry.iter().map(|g| serde_json::to_value(g).unwrap()).collect::<Vec<_>>();
        let sorted = |mut v: Vec<Value>| {
            v.sort_by_key(|x| x.to_string());
            v
        };
        assert_eq!(sorted(names(&s, "end")), sorted(at(&s, "plane", [100.0, 0.0, 0.0])), "both pieces of the end");
        assert_eq!(names(&s, "end").len(), 2);
        assert_eq!(names(&s, "bolts").iter().filter(|g| g.to_string().contains("(before the change)")).count(), 2);
        s.execute("mesh.shell", &json!({"size": 20})).unwrap();
        let refused = |s: &mut Session| s.execute("solve.static", &json!({"step": "S"})).unwrap_err().to_string();
        assert!(refused(&mut s).contains("waits to be settled"), "one bolt of two is not the support that was meant");
        let file = dir.path().join("m.fc");
        s.execute("file.save", &json!({"path": file})).unwrap();
        let mut t = Session::default();
        t.execute("file.open", &json!({"path": file})).unwrap();
        assert!(refused(&mut t).contains("waits to be settled"), "after a save");
        // Only what waits is moved, and only to a face of the design.
        for bad in [json!({"accept": "all"}), json!({"map": [{"from": end[0]["face"], "from_body": "Part", "body": "Part", "face": end[0]["face"]}]})]
        {
            assert!(s.execute("geometry.follow", &bad).is_err(), "{bad}");
        }
        let listed = s.execute("geometry.follow", &json!({})).unwrap();
        assert_eq!((listed["waiting"][0]["status"].as_str(), listed["waiting"][0]["candidates"].as_array().map(Vec::len)), (Some("likely"), Some(1)));
        let from = listed["waiting"][0]["from"].clone();
        assert!(
            s.execute("geometry.follow", &json!({"map": [{"from": from["face"], "from_body": "Part", "body": "Part", "face": "nothing"}]})).is_err()
        );
        let r = s.execute("geometry.follow", &json!({"accept": "likely"})).unwrap();
        assert_eq!(r["waiting"], json!([]));
        let want = [at(&s, "round", [75.0, 15.0, 5.0]), at(&s, "round", [70.0, 45.0, 5.0])].concat();
        assert_eq!(sorted(names(&s, "bolts")), sorted(want));
        s.execute("mesh.shell", &json!({"size": 20})).unwrap();
        let r = s.execute("solve.static", &json!({"step": "S"})).unwrap();
        assert_eq!(r["warnings"], json!([]), "nothing is left to say");
        s.execute("edit.undo", &json!({})).unwrap();
        s.execute("edit.undo", &json!({})).unwrap();
        assert_eq!(s.execute("geometry.follow", &json!({})).unwrap()["waiting"][0]["status"], "likely", "undone");
    }

    /// A corner where the end of a base was, now of a step that ends there: another corner, so it asks. The corner on the
    /// other side, whose faces are the same, follows.
    #[test]
    fn a_corner_between_other_faces_asks() {
        let shape = |bytes: &[u8]| fieldcraft_geometry::open_design(bytes).unwrap().bodies.remove(0);
        let before = shape(&bracket(100.0, BOLTS, 50.0, false, &[]));
        let after = shape(&bracket(90.0, BOLTS, 50.0, false, &[block([90.0, 0.0, 0.0], [10.0, 20.0, 5.0], "join")]));
        let fates = compare(&before, &after).unwrap();
        let ends = Ends::new(&before, &after, &fates);
        let at = |p: [f64; 3]| {
            let v = ends.old.1.iter().find(|v| length(sub(v.point, p)) < 1e-6).unwrap();
            ends.fate(&GeometryRef::new("Part", Entity::Vertex(v.name.clone())).unwrap()).unwrap().0.status
        };
        assert_eq!(at([100.0, 0.0, 0.0]), Status::Unsure);
        assert_eq!(at([0.0, 0.0, 0.0]), Status::Same);
    }
}
