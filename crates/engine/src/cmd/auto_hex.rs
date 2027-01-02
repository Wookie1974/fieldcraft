//! `mesh.hex.auto` (fork prototype, round 32): one command that picks a brick route for each
//! body and says, in plain words, which one it used, or why none fits. It is a thin layer over
//! the routes that exist: for each body, in turn,
//! 1. **structured** (Partitioned Mesh auto: extrude, sweep, revolve with 15-node wedges on the
//!    axis at order 2, mapped);
//! 2. **suggested cuts** (`mesh.cuts.suggest` + `mesh.cuts.accept`: planes that set a cross hole
//!    in a slab of its own), kept only when every piece meshes in bricks;
//! 3. **through the wall** (`mesh.hex.wall`: a thin wall's outer skin swept onto its inner one);
//! 4. else **tetrahedra**, with each route's reason.
//!
//! Each route runs on a copy of the session; the first that meshes the body all in bricks is
//! kept (its model and design: the cuts are partitions, the part's shape is never changed).
//! Bodies are meshed one by one, so two touching bodies are not joined here (Partitioned Mesh
//! joins the cells of one run).

use serde_json::{Value, json};

use crate::requirement::Requirement;
use crate::{CommandKind, CommandSpec, EngineError, Result, Session};

pub const AUTO: CommandSpec = CommandSpec {
    id: "mesh.hex.auto",
    label: "Auto Hex",
    params: r#"{"bodies"?: ["Part"] (default every body of the open design), "size"?: 3.0 (element size, a length; default the global size, else each route's own default), "order"?: 2 (1: hex8, 2: hex20), "layers"?: 2 (elements through a thin wall), "join"?: "tie" (default: bodies that touch are tied where they touch) | "none" (left loose, each touching pair named in `warnings` with the ways to connect it)} — meshes each body in bricks by the first route that fits: structured (extruded, swept, revolved with 15-node wedges on the axis, mapped; all bodies in one run, joined as Partitioned Mesh joins them), cut by suggested planes that set its cross holes apart, or swept through a thin wall; else in tetrahedra. Bodies meshed on their own lose their joins, so every touching pair is joined again by a tie on the faces where it touches (interaction.contact.find's pairs, interaction.tie). Replies per body the route, a plain sentence saying how it was meshed or why no brick route fits, the element kinds and count, and what each route tried said; `joins` (each touching pair and whether tied); `warnings` (pairs left loose, tied faces where the stress is approximate); the worst scaled Jacobian"#,
    form: Some(super::forms::HEX_AUTO),
    kind: CommandKind::Model,
    requires: &[Requirement::Design],
    run: auto,
};

/// A mesher's reason, shortened to what a user reads first: without the body's name, the
/// "not supported yet" prefix and the per-method details in brackets.
fn first_sentence(s: &str) -> String {
    let mut s = s.to_string();
    if s.starts_with("body `")
        && let Some(rest) = s.find("`: ").and_then(|i| s.get(i + 3..))
    {
        s = rest.to_string();
    }
    let s = s.trim_start_matches("not supported yet: ");
    let s = s.split(" (details:").next().unwrap_or(s);
    let s = s.split(" (extrude:").next().unwrap_or(s);
    let s = s.split("; split it").next().unwrap_or(s);
    s.trim().trim_end_matches('.').to_string()
}

/// How a structured method meshed a body, in plain words.
fn method_words(method: &str, wedges: bool) -> String {
    match method {
        "extrude" => "swept straight along its length (extruded)".into(),
        "sweep" => "swept from one end face to the other".into(),
        "revolve" if wedges => "revolved about its axis, with 15-node wedges on the axis".into(),
        "revolve" => "revolved about its axis".into(),
        "mapped" => "mapped as one block".into(),
        "decompose" => "split into blocks by a template".into(),
        other => format!("meshed by the {other} method"),
    }
}

fn worst(t: &mut Session) -> Option<f64> {
    t.execute("mesh.quality", &json!({})).ok().and_then(|q| q["metrics"]["scaled_jacobian"]["min"].as_f64())
}

fn kinds(t: &Session, body: &str) -> Vec<String> {
    // The body's elements, and its cells' when it was cut.
    let mut labels: Vec<u32> = t.model.body_elements(body);
    if let Some(d) = t.design.as_ref() {
        for b in d.bodies.iter().filter(|b| b.name.starts_with(&format!("{body}/"))) {
            labels.extend(t.model.body_elements(&b.name));
        }
    }
    let names: std::collections::BTreeSet<&str> = labels.iter().filter_map(|l| t.model.element(*l)).map(|e| e.kind.name()).collect();
    names.into_iter().map(String::from).collect()
}

fn bricks(kinds: &[String]) -> bool {
    !kinds.is_empty()
        && kinds.iter().all(|k| matches!(k.as_str(), "hex8" | "hex20" | "wedge6" | "wedge15" | "pyramid13" | "pyramid5"))
        && kinds.iter().any(|k| k.starts_with("hex"))
}

/// The design bodies (or cells) each element belongs to, by its top-level body name.
fn element_bodies(t: &Session, bodies: &[String]) -> std::collections::BTreeMap<u32, String> {
    let mut out = std::collections::BTreeMap::new();
    let names: Vec<String> = t.design.as_ref().map(|d| d.bodies.iter().map(|b| b.name.clone()).collect()).unwrap_or_default();
    for name in names {
        let top = bodies.iter().find(|b| name == **b || name.starts_with(&format!("{b}/"))).cloned().unwrap_or_else(|| name.clone());
        for l in t.model.body_elements(&name) {
            out.insert(l, top.clone());
        }
    }
    out
}

/// The ties (follower, leader) in a ring, if any: a body that follows itself through them (the
/// first ring a depth-first walk in tie order meets).
pub(crate) fn ring_of(ties: &[(&str, &str)]) -> Option<Vec<usize>> {
    use std::collections::BTreeMap;
    let mut out: BTreeMap<&str, Vec<(usize, &str)>> = BTreeMap::new();
    for (k, (from, to)) in ties.iter().enumerate() {
        out.entry(from).or_default().push((k, to));
    }
    // 0 unvisited, 1 on the path, 2 done.
    let mut state: BTreeMap<&str, u8> = BTreeMap::new();
    let starts: Vec<&str> = out.keys().copied().collect();
    for start in starts {
        if state.get(start).copied().unwrap_or(0) != 0 {
            continue;
        }
        // The walk: each body on the path, the index of its next tie, and the tie that led to it.
        let mut path: Vec<(&str, usize, Option<usize>)> = vec![(start, 0, None)];
        state.insert(start, 1);
        while let Some(&mut (body, ref mut next, _)) = path.last_mut() {
            let step = out.get(body).and_then(|v| v.get(*next)).copied();
            *next += 1;
            match step {
                None => {
                    state.insert(body, 2);
                    path.pop();
                }
                Some((k, to)) => match state.get(to).copied().unwrap_or(0) {
                    0 => {
                        state.insert(to, 1);
                        path.push((to, 0, Some(k)));
                    }
                    1 => {
                        // The ring: the ties from where `to` stands on the path, and this one.
                        let at = path.iter().position(|(b, _, _)| *b == to)?;
                        let mut ring: Vec<usize> = path.iter().skip(at + 1).filter_map(|(_, _, via)| *via).collect();
                        ring.push(k);
                        return Some(ring);
                    }
                    _ => {}
                },
            }
        }
    }
    None
}

/// The volume of the design body `top` (its cells `top/...` together), 0 when unknown.
fn body_volume(t: &Session, top: &str) -> f64 {
    let Some(design) = t.design.as_ref() else { return 0.0 };
    design.bodies.iter().filter(|b| b.name == top || b.name.starts_with(&format!("{top}/"))).filter_map(|b| b.measure().ok()).map(|m| m.volume).sum()
}

/// Whether a tie is one Auto Hex (`join-N` on `find-N-main`/`find-N-secondary`) or Partitioned
/// Mesh (`tie_X` on `tie_X_main`/`tie_X_secondary`) made: a user's own tie, whatever its name, is
/// never replaced.
fn made_here(name: &str, main: &str, secondary: &str) -> bool {
    if let Some(n) = name.strip_prefix("join-") {
        let (m, s) = (format!("find-{n}-main"), format!("find-{n}-secondary"));
        // Either way round: the smaller surface is made the secondary one.
        return (main == m && secondary == s) || (main == s && secondary == m);
    }
    name.starts_with("tie_") && main == format!("{name}_main") && secondary == format!("{name}_secondary")
}

type Point = [f64; 3];

/// The corner points of each face of face set `set` (3 of a triangle, 4 of a quadrilateral).
fn face_corners(t: &Session, set: &str) -> Vec<Vec<Point>> {
    let Some(faces) = t.model.sets().get(set).map(|s| s.faces.clone()) else { return Vec::new() };
    faces
        .iter()
        .filter_map(|f| t.model.face_nodes(*f))
        .map(|nodes| {
            let corners = if nodes.len() > 4 { nodes.len() / 2 } else { nodes.len() };
            nodes.iter().take(corners).filter_map(|l| t.model.node(*l).map(|n| n.xyz)).collect::<Vec<Point>>()
        })
        .filter(|c| c.len() >= 3)
        .collect()
}

fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: Point, b: Point) -> Point {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// A face's area (its corners' polygon, fanned from the first).
fn area(face: &[Point]) -> f64 {
    let mut sum = [0.0; 3];
    for w in 1..face.len().saturating_sub(1) {
        if let (Some(&a), Some(&b), Some(&c)) = (face.first(), face.get(w), face.get(w + 1)) {
            let n = cross(sub(b, a), sub(c, a));
            sum = [sum[0] + n[0], sum[1] + n[1], sum[2] + n[2]];
        }
    }
    0.5 * dot(sum, sum).sqrt()
}

/// Whether point `x` lies over face `face` (within its outline seen along its normal, less than
/// half the face's size from its plane), with `slack` a fraction of the size at the outline.
fn over(face: &[Point], x: Point, slack: f64) -> bool {
    let size = area(face).sqrt();
    let Some(&a) = face.first() else { return false };
    for w in 1..face.len().saturating_sub(1) {
        let (Some(&b), Some(&c)) = (face.get(w), face.get(w + 1)) else { continue };
        let n = cross(sub(b, a), sub(c, a));
        let nn = dot(n, n);
        if !(nn > 0.0) {
            continue;
        }
        if dot(sub(x, a), n).abs() / nn.sqrt() > 0.5 * size {
            continue;
        }
        // Barycentric coordinates of x projected on the triangle, each at least −slack.
        let (l1, l2) = (dot(cross(sub(x, a), sub(c, a)), n) / nn, dot(cross(sub(b, a), sub(x, a)), n) / nn);
        if l1 >= -slack && l2 >= -slack && 1.0 - l1 - l2 >= -slack {
            return true;
        }
    }
    false
}

/// The faces of `secondary` that the surface `main` ends inside: covered in part only, a corner
/// of theirs over no face of `main` while another is over one, or a corner of `main` inside them.
/// A tie keeps the force across such a face but not the moment (#1843).
fn partly_covered(main: &[Vec<Point>], secondary: &[Vec<Point>]) -> usize {
    const SLACK: f64 = 0.02;
    // Faces far from a face are skipped by their boxes.
    let bounds = |f: &[Point]| -> (Point, Point) {
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for p in f {
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        let pad = 0.5 * area(f).sqrt();
        ([lo[0] - pad, lo[1] - pad, lo[2] - pad], [hi[0] + pad, hi[1] + pad, hi[2] + pad])
    };
    let boxes: Vec<(Point, Point)> = main.iter().map(|f| bounds(f)).collect();
    let touch = |a: &(Point, Point), b: &(Point, Point)| (0..3).all(|k| a.0[k] <= b.1[k] && b.0[k] <= a.1[k]);
    secondary
        .iter()
        .filter(|f| {
            let own = bounds(f);
            let near: Vec<&Vec<Point>> = main.iter().zip(&boxes).filter(|(_, b)| touch(b, &own)).map(|(m, _)| m).collect();
            let covered = f.iter().filter(|x| near.iter().any(|m| over(m, **x, SLACK))).count();
            let inside = near.iter().any(|m| m.iter().any(|x| over(f, *x, -SLACK)));
            covered < f.len() && (covered > 0 || inside)
        })
        .count()
}

/// Join the meshed bodies of `t` where they touch: the ties earlier runs made (`join-N`) are
/// replaced by one tie per pair of touching mesh parts (interaction.contact.find's pairs, as
/// interaction.tie), or, with `tie` false, left out and listed. Returns the pairs of bodies (and
/// whether tied) for the reply.
fn join(t: &mut Session, bodies: &[String], tie: bool) -> Result<Vec<(String, String, usize, usize)>> {
    // An earlier run's ties (`join-N`, and `tie_*` from before) and the face sets they tie, so
    // running Auto Hex again (Refine Here does) starts from a clean slate.
    let old: Vec<(String, String, String)> = t
        .model
        .ties()
        .iter()
        .filter(|(n, tie)| made_here(n, &tie.main, &tie.secondary))
        .map(|(n, tie)| (n.clone(), tie.main.clone(), tie.secondary.clone()))
        .collect();
    for (name, main, secondary) in &old {
        t.execute("interaction.tie.delete", &json!({"name": name})).map_err(|e| EngineError::Params(e.to_string()))?;
        for set in [main, secondary] {
            let _ = t.execute("model.set.delete", &json!({"name": set}));
        }
    }
    let stray: Vec<String> =
        t.model.sets().keys().filter(|n| n.starts_with("find-") && (n.ends_with("-main") || n.ends_with("-secondary"))).cloned().collect();
    for set in stray {
        let _ = t.execute("model.set.delete", &json!({"name": set}));
    }
    let found = t.execute("interaction.contact.find", &json!({"create": true})).map_err(|e| EngineError::Params(e.to_string()))?;
    let owner = element_bodies(t, bodies);
    let body_of = |t: &Session, set: &str| -> String {
        t.model.sets().get(set).and_then(|s| s.faces.first().and_then(|f| owner.get(&f.element).cloned())).unwrap_or_default()
    };
    // Each touching pair: its tie's name, the main and secondary face sets and their bodies (the
    // secondary body follows the main one), and the number of touching faces.
    struct Plan {
        name: String,
        main: String,
        secondary: String,
        leader: String,
        follower: String,
        faces: usize,
    }
    let mut plans = Vec::new();
    for (n, entry) in found["touching"].as_array().cloned().unwrap_or_default().iter().enumerate() {
        let Some(contact) = entry["contact"].as_str() else { continue };
        let (main, secondary) = (format!("find-{}-main", n + 1), format!("find-{}-secondary", n + 1));
        let (a, b) = (body_of(t, &main), body_of(t, &secondary));
        t.execute("interaction.contact.delete", &json!({"name": contact})).map_err(|e| EngineError::Params(e.to_string()))?;
        let faces = entry["faces"][0].as_u64().unwrap_or(0) as usize;
        if !tie {
            let _ = t.execute("model.set.delete", &json!({"name": main}));
            let _ = t.execute("model.set.delete", &json!({"name": secondary}));
            plans.push(Plan { name: String::new(), main, secondary, leader: a, follower: b, faces });
            continue;
        }
        // The secondary surface is the one the other covers: every secondary face is then covered
        // where one surface lies within the other (a cap on a narrower post), and the moment
        // crosses the tie exactly (#1843). Where each covers the other (a bolt in its hole, two
        // plates face to face) the smaller body follows the larger, as Partitioned Mesh ties them
        // (#2422). Where neither covers the other the smaller surface is the secondary one.
        let (m, sec) = (face_corners(t, &main), face_corners(t, &secondary));
        let total = |faces: &[Vec<Point>]| faces.iter().map(|f| area(f)).sum::<f64>();
        let swap = match (partly_covered(&m, &sec), partly_covered(&sec, &m)) {
            (0, 0) => body_volume(t, &b) > body_volume(t, &a),
            (0, _) => false,
            (_, 0) => true,
            _ => total(&sec) > total(&m),
        };
        let name = format!("join-{}", n + 1);
        plans.push(if swap {
            Plan { name, main: secondary, secondary: main, leader: b, follower: a, faces }
        } else {
            Plan { name, main, secondary, leader: a, follower: b, faces }
        });
    }
    // FC_RING_KEEP (fork-only study, round 69): leave rings as the cover rule made them.
    if tie && std::env::var("FC_RING_KEEP").is_err() {
        // No body may follow itself round a ring of ties (a cover following the base that follows
        // the bolt that follows the cover, #2422): nodes where the ring closes are tied twice over
        // and the stiffness turns singular. Each ring's ties against the size order are turned so
        // the smaller body follows, until none is left: a tie turned to the size order is never
        // turned back, so this ends within one turn per tie.
        for _ in 0..=plans.len() {
            let Some(ring) = ring_of(&plans.iter().map(|p| (p.follower.as_str(), p.leader.as_str())).collect::<Vec<_>>()) else { break };
            for k in ring {
                if let Some(p) = plans.get_mut(k)
                    && body_volume(t, &p.follower).total_cmp(&body_volume(t, &p.leader)).then_with(|| p.follower.cmp(&p.leader)).is_gt()
                {
                    std::mem::swap(&mut p.main, &mut p.secondary);
                    std::mem::swap(&mut p.leader, &mut p.follower);
                }
            }
        }
    }
    let mut pairs = Vec::new();
    for p in plans {
        let mut partly = 0;
        if tie {
            partly = partly_covered(&face_corners(t, &p.main), &face_corners(t, &p.secondary));
            t.execute("interaction.tie", &json!({"name": p.name, "main": p.main, "secondary": p.secondary}))
                .map_err(|e| EngineError::Params(format!("tying {} and {}: {e}", p.leader, p.follower)))?;
        }
        pairs.push((p.leader, p.follower, p.faces, partly));
    }
    Ok(pairs)
}

fn auto(s: &mut Session, p: &Value) -> Result<Value> {
    let design = s.design.clone().ok_or_else(|| EngineError::Params("open a design first".into()))?;
    let bodies: Vec<String> = match super::opt::<Vec<String>>(p, "bodies")? {
        Some(b) => b,
        None => design.bodies.iter().map(|b| b.name.clone()).collect(),
    };
    if bodies.is_empty() {
        return Err(EngineError::Params("the design has no body to mesh".into()));
    }
    let join_mode: String = super::opt(p, "join")?.unwrap_or_else(|| "tie".to_string());
    if !(join_mode == "tie" || join_mode == "none") {
        return Err(EngineError::Params("`join` must be \"tie\" or \"none\"".into()));
    }
    // This command runs in SI; the routes read bare numbers in the input units.
    let display = s.input_units().clone();
    let size = match super::opt::<f64>(p, "size")? {
        Some(si) => Some(display.express(fieldcraft_model::units::Quantity::Length, si).map_err(|e| EngineError::Params(e.to_string()))?),
        None => None,
    };
    let order: u64 = super::opt(p, "order")?.unwrap_or(2);
    let layers: u64 = super::opt(p, "layers")?.unwrap_or(2);
    let with_size = |mut v: Value| {
        if let (Some(h), Some(o)) = (size, v.as_object_mut()) {
            o.insert("size".into(), json!(h));
        }
        v
    };
    // 1. Structured, all bodies in one run, so touching bodies are joined as Partitioned Mesh
    //    joins them.
    let mut t = s.clone();
    let all = t
        .execute("mesh.cells", &with_size(json!({"bodies": bodies, "default": "auto", "order": order})))
        .map_err(|e| EngineError::Params(format!("the bodies could not be meshed at all: {}", first_sentence(&e.to_string()))))?;
    let cell_of = |name: &str| all["cells"].as_array().into_iter().flatten().find(|c| c["body"] == name).cloned().unwrap_or_default();
    s.model = t.model.clone();
    s.design = t.design.clone();
    let mut report = Vec::new();
    let mut separately = false;
    for body in &bodies {
        let mut tried: Vec<Value> = Vec::new();
        let cell = cell_of(body);
        let k = kinds(s, body);
        if bricks(&k) {
            let wedges = k.iter().any(|x| x.starts_with("wedge"));
            let said = format!("meshed in bricks: {}", method_words(cell["method"].as_str().unwrap_or(""), wedges));
            report.push(json!({"body": body, "route": "structured", "said": said, "kinds": k, "elements": cell["elements"]}));
            continue;
        }
        let structured_why = cell["why"].as_str().map(first_sentence).unwrap_or_else(|| "no structured method fits".into());
        tried.push(json!({"route": "structured", "why": structured_why}));
        // 2. Suggested cuts.
        let mut c = s.clone();
        let cuts_why = match c.execute("mesh.cuts.suggest", &json!({"body": body})) {
            Err(e) => {
                let m = e.to_string();
                m.split(&format!("no cuts suggested for `{body}`: ")).nth(1).map(String::from).unwrap_or_else(|| first_sentence(&m))
            }
            Ok(sug) => {
                let planes = sug["cuts"].as_array().map(Vec::len).unwrap_or(0);
                let left: Vec<String> = sug["left"].as_array().into_iter().flatten().filter_map(|l| l["why"].as_str().map(String::from)).collect();
                if planes == 0 {
                    left.first().cloned().unwrap_or_else(|| "no hole runs across the part's direction".into())
                } else {
                    match c.execute("mesh.cuts.accept", &json!({})) {
                        Err(e) => format!("the suggested planes do not cut it ({})", first_sentence(&e.to_string())),
                        Ok(_) => {
                            let cells: Vec<String> = c
                                .design
                                .as_ref()
                                .map(|d| d.bodies.iter().map(|b| b.name.clone()).filter(|n| n.starts_with(&format!("{body}/"))).collect())
                                .unwrap_or_default();
                            match c.execute("mesh.cells", &with_size(json!({"bodies": cells, "default": "hex", "order": order}))) {
                                Ok(v) if bricks(&kinds(&c, body)) => {
                                    let merged = v["interfaces"].as_array().map(|i| i.iter().all(|x| x["joined"] == "merged")).unwrap_or(true);
                                    let said = format!(
                                        "meshed in bricks: cut into {} pieces by {planes} suggested planes that set its cross holes apart, each piece swept{}",
                                        cells.len(),
                                        if merged {
                                            ", the pieces sharing their nodes".to_string()
                                        } else {
                                            "; some pieces are tied (glued by constraints), not one mesh: a tie carries a smooth stress across it closely (on the census L bracket within 0.3 % of a fine tetrahedral mesh), but read a peak right at a cut with care".to_string()
                                        }
                                    );
                                    let k = kinds(&c, body);
                                    s.model = c.model;
                                    s.design = c.design;
                                    separately = true;
                                    report.push(
                                        json!({"body": body, "route": "cuts", "said": said, "kinds": k, "elements": v["elements"], "tried": tried}),
                                    );
                                    continue;
                                }
                                Ok(_) => "a piece of it still needs tetrahedra after the suggested cuts".into(),
                                Err(e) => first_sentence(&e.to_string()),
                            }
                        }
                    }
                }
            }
        };
        tried.push(json!({"route": "cuts", "why": cuts_why}));
        // 3. Through the wall.
        let mut w = s.clone();
        let mut wall = json!({"body": body, "layers": layers, "order": order});
        if let (Some(h), Some(o)) = (size, wall.as_object_mut()) {
            o.insert("size".into(), json!(h));
        }
        let wall_why = match w.execute("mesh.hex.wall", &wall) {
            Ok(v) => {
                let warn = v["warnings"].as_array().and_then(|a| a.first()).and_then(Value::as_str).map(|x| format!("; {x}")).unwrap_or_default();
                let said = format!(
                    "meshed in bricks through its wall: the outer surface's quadrilaterals swept onto the inner surface in {layers} layers{warn}"
                );
                let k = kinds(&w, body);
                s.model = w.model;
                s.design = w.design;
                separately = true;
                report.push(json!({"body": body, "route": "wall", "said": said, "kinds": k, "elements": v["elements"], "tried": tried}));
                continue;
            }
            Err(e) => {
                let m = e.to_string();
                if m.contains("does not reach the target surface") {
                    "it is not a wall of even thickness (a sweep from the outer surface misses the inner one)".to_string()
                } else if m.contains("not a thin wall") || m.contains("one skin") {
                    "it is not a thin wall".to_string()
                } else {
                    let m = m.split("its wall: ").nth(1).unwrap_or(&m).to_string();
                    first_sentence(&m)
                }
            }
        };
        tried.push(json!({"route": "wall", "why": wall_why}));
        // 4. Tetrahedra, as the structured run left it.
        let said =
            format!("meshed in tetrahedra, as no brick route fits: {structured_why}; cutting planes: {cuts_why}; through the wall: {wall_why}");
        report.push(json!({"body": body, "route": "tet", "said": said, "kinds": k, "elements": cell["elements"], "tried": tried}));
    }
    // Bodies meshed on their own after the joint run lost their joins: join every touching pair
    // again (or, with "join": "none", list them).
    let mut warnings: Vec<String> = Vec::new();
    let mut joins: Vec<Value> = Vec::new();
    if bodies.len() > 1 || separately {
        let mut j = s.clone();
        let pairs = join(&mut j, &bodies, join_mode == "tie")?;
        // With "none" the ties the joint run made are gone too, so what the reply says holds.
        s.model = j.model;
        for (a, b, n, partly) in &pairs {
            let words = if a == b { format!("the pieces of {a}") } else { format!("{a} and {b}") };
            if *partly > 0 {
                warnings.push(format!(
                    "{words}: their touching faces overlap in part only, so the tie between them ends inside {partly} of its secondary faces, where it carries the force across but can carry too little of the moment (#1843, until it is fixed): check the reactions against the loads, or mesh them together with Partitioned Mesh for shared nodes"
                ));
            }
            joins.push(json!({"bodies": [a, b], "faces": n, "joined": if join_mode == "tie" { "tied" } else { "not connected" }}));
            if join_mode == "none" {
                warnings.push(format!(
                    "{words} touch but are not connected: a solve sees them as loose parts. Tie them (run again with \"join\": \"tie\", or Tie, interaction.tie, on their touching faces), find contact between them (Find Contacts, interaction.contact.find), or mesh them together with Partitioned Mesh for shared nodes where their meshes match"
                ));
            }
        }
    }
    let worst_sj = worst(&mut s.clone());
    let in_bricks = report.iter().filter(|r| r["route"] != "tet").count();
    let tied: Vec<String> = joins
        .iter()
        .filter(|j| j["joined"] == "tied")
        .map(|j| format!("{} and {}", j["bodies"][0].as_str().unwrap_or(""), j["bodies"][1].as_str().unwrap_or("")))
        .collect();
    if !tied.is_empty() {
        warnings.push(format!(
            "tied where they touch (their meshes do not share nodes there, glued by constraints): {}; away from the tied faces the stress is as in one mesh, but read a peak right at a tied face (a weld toe, a corner) with care",
            tied.join(", ")
        ));
    }
    let mut out = json!({"bodies": report, "in_bricks": in_bricks, "in_tetrahedra": report.len() - in_bricks, "joins": joins, "warnings": warnings, "worst_scaled_jacobian": worst_sj});
    // The meshes the first run replaced and the sets that listed their labels, as every mesher says.
    for key in ["replaced", "stale_sets"] {
        if let Some(v) = all.get(key) {
            out[key] = v.clone();
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    /// Two boxes, one on the other with meshes that do not match: both in bricks; joined by a tie by default, and with
    /// "join": "none" left loose and named in a warning with the ways to connect them.
    #[test]
    fn the_smaller_touching_surface_is_tied_as_secondary_and_a_part_overlap_is_named() {
        // A post standing inside the base's top: its foot is the secondary surface, every face
        // of it over the base, and nothing to say about the moment.
        let inside = json!([
            {"command": "solid.box", "params": {"corner": [0.0, 0.0, 0.0], "length": 40.0, "width": 20.0, "height": 10.0, "body_name": "Base"}},
            {"command": "solid.box", "params": {"corner": [12.3, 1.7, 10.0], "length": 13.1, "width": 16.2, "height": 30.0, "body_name": "Post"}}
        ]);
        let (_d, mut s) = super::super::datum::tests::scripted(inside);
        let r = s.execute("mesh.hex.auto", &json!({"size": 5.0, "order": 1})).unwrap();
        let tie = s.model.ties().values().next().cloned().unwrap();
        let area = |set: &str| super::face_corners(&s, set).iter().map(|f| super::area(f)).sum::<f64>();
        assert!(area(&tie.secondary) < area(&tie.main), "{r}");
        assert!((area(&tie.secondary) - 13.1e-3 * 16.2e-3).abs() < 1e-9, "the post's foot: {}", area(&tie.secondary));
        assert!(!r["warnings"].to_string().contains("in part only"), "{r}");
        // The post hangs over the base's end: neither surface lies within the other.
        let over_edge = json!([
            {"command": "solid.box", "params": {"corner": [0.0, 0.0, 0.0], "length": 40.0, "width": 20.0, "height": 10.0, "body_name": "Base"}},
            {"command": "solid.box", "params": {"corner": [32.3, 1.7, 10.0], "length": 13.1, "width": 16.2, "height": 30.0, "body_name": "Post"}}
        ]);
        let (_d, mut s) = super::super::datum::tests::scripted(over_edge);
        let r = s.execute("mesh.hex.auto", &json!({"size": 5.0, "order": 1})).unwrap();
        let warnings = r["warnings"].to_string();
        assert!(warnings.contains("in part only") && warnings.contains("#1843"), "{r}");
    }

    #[test]
    fn touching_bodies_are_tied_or_named() {
        let script = json!([
            {"command": "solid.box", "params": {"corner": [0.0, 0.0, 0.0], "length": 40.0, "width": 20.0, "height": 10.0, "body_name": "Base"}},
            {"command": "solid.box", "params": {"corner": [12.3, 1.7, 10.0], "length": 13.1, "width": 16.2, "height": 30.0, "body_name": "Post"}}
        ]);
        for (join, tied) in [("tie", true), ("none", false)] {
            let (_d, mut s) = super::super::datum::tests::scripted(script.clone());
            let r = s.execute("mesh.hex.auto", &json!({"size": 5.0, "order": 1, "join": join})).unwrap();
            assert_eq!(r["in_bricks"], 2, "{r}");
            let joins = r["joins"].as_array().unwrap();
            assert_eq!(joins.len(), 1, "{r}");
            assert_eq!(joins[0]["joined"], if tied { "tied" } else { "not connected" }, "{r}");
            assert_eq!(s.model.ties().len(), usize::from(tied), "{r}");
            let warnings = r["warnings"].to_string();
            if tied {
                assert!(warnings.contains("tied where they touch"), "{r}");
            } else {
                assert!(warnings.contains("not connected") && warnings.contains("interaction.tie"), "{r}");
            }
        }
        // Run again: its own tie is replaced, not doubled, and a user's tie named `tie_…` stays.
        let (_d, mut s) = super::super::datum::tests::scripted(script.clone());
        s.execute("mesh.hex.auto", &json!({"size": 5.0, "order": 1})).unwrap();
        let base_faces: Vec<Value> =
            s.design.as_ref().unwrap().body("Base").unwrap().faces().iter().take(1).map(|f| json!({"body": "Base", "face": f.name})).collect();
        let post_faces: Vec<Value> =
            s.design.as_ref().unwrap().body("Post").unwrap().faces().iter().take(1).map(|f| json!({"body": "Post", "face": f.name})).collect();
        s.execute("model.set.create", &json!({"name": "nut", "geometry": base_faces})).unwrap();
        s.execute("model.set.create", &json!({"name": "plate", "geometry": post_faces})).unwrap();
        s.execute("interaction.tie", &json!({"name": "tie_bolt", "main": "nut", "secondary": "plate"})).unwrap();
        s.execute("mesh.hex.auto", &json!({"size": 5.0, "order": 1})).unwrap();
        let ties: Vec<&String> = s.model.ties().keys().collect();
        assert_eq!(ties.len(), 2, "{ties:?}");
        assert!(s.model.ties().contains_key("tie_bolt") && s.model.set("nut").is_some() && s.model.set("plate").is_some(), "{ties:?}");
    }

    /// A bolt through a cover and a base (#2422): the bolt's shank runs through both holes in one
    /// face, so its mesh faces cross the plates' meeting and by cover alone the base would follow
    /// the bolt that follows the cover that follows the base, a ring; the ring is turned to the
    /// size order, so the bolt follows both plates, and the model solves.
    #[test]
    fn a_bolt_through_two_plates_follows_both_and_solves() {
        let cyl = |base: [f64; 3], r: f64, h: f64, op: &str, target: &str| {
            if op == "new" {
                json!({"command": "solid.cylinder", "params": {"base": base, "axis": "Z", "radius": r, "height": h, "body_name": target, "operation": "new"}})
            } else {
                json!({"command": "solid.cylinder", "params": {"base": base, "axis": "Z", "radius": r, "height": h, "operation": op, "targets": [target]}})
            }
        };
        let (x, y) = (47.75, 76.875);
        let (_d, mut s) = super::super::datum::tests::scripted(json!([
            {"command": "solid.box", "params": {"body_name": "Base", "corner": [0, 0, 0], "length": 191, "width": 102.5, "height": 9.5}},
            {"command": "solid.box", "params": {"body_name": "I2c", "corner": [27.25, 56.375, 9.5], "length": 41, "width": 41, "height": 9.5}},
            cyl([x, y, 8.5], 6.0, 11.5, "cut", "I2c"),
            cyl([x, y, -1.0], 6.0, 11.5, "cut", "Base"),
            cyl([x, y, 0.0], 6.0, 19.0, "new", "I2"),
            cyl([x, y, 19.0], 10.8, 6.5, "join", "I2"),
        ]));
        s.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).unwrap();
        let r = s.execute("mesh.hex.auto", &json!({"size": 7.74, "order": 1})).unwrap();
        let body_of = |set: &str| -> String {
            let e = s.model.set(set).and_then(|x| x.faces.first()).map(|f| f.element).unwrap_or(0);
            ["Base", "I2c", "I2"].into_iter().find(|b| s.model.body_elements(b).contains(&e)).unwrap_or("").to_string()
        };
        let roles: Vec<(String, String)> = s.model.ties().values().map(|t| (body_of(&t.secondary), body_of(&t.main))).collect();
        assert_eq!(roles.len(), 3, "{roles:?}: {r}");
        assert!(roles.contains(&("I2".into(), "I2c".into())) && roles.contains(&("I2".into(), "Base".into())), "the bolt follows both: {roles:?}");
        assert!(roles.contains(&("I2c".into(), "Base".into())), "the cover's underside lies within the base's top: {roles:?}");
        let under: Vec<Value> = {
            let b = s.design.as_ref().unwrap().body("Base").unwrap();
            let surfaces = b.face_surfaces().unwrap();
            b.faces()
                .iter()
                .zip(surfaces)
                .filter(|(_, x)| matches!(x, Some(fieldcraft_geometry::FaceSurface::Plane { normal, point }) if normal[2] < -0.9 && point[2].abs() < 1e-9))
                .map(|(f, _)| json!({"body": "Base", "face": f.name}))
                .collect()
        };
        for (cmd, p) in [
            ("model.material.create", json!({"name": "S", "density": 7.85e-9, "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}})),
            ("model.set.create", json!({"name": "all", "geometry": [{"body": "Base"}, {"body": "I2c"}, {"body": "I2"}]})),
            ("model.section.create", json!({"name": "sec", "set": "all", "material": "S", "kind": {"type": "solid"}})),
            ("model.set.create", json!({"name": "under", "geometry": under})),
            ("model.boundary_condition.create", json!({"name": "h", "type": "fixed", "target": {"set": "under"}})),
            ("model.load.create", json!({"name": "g", "type": "gravity", "acceleration": [0, 0, -9810]})),
            ("model.step.create", json!({"name": "s", "procedure": {"type": "static"}, "boundary_conditions": ["h"], "loads": ["g"]})),
        ] {
            s.execute(cmd, &p).unwrap();
        }
        s.execute("solve.static", &json!({"step": "s"})).unwrap();
    }

    #[test]
    fn a_ring_of_ties_is_found() {
        let sorted = |r: Option<Vec<usize>>| {
            r.map(|mut r| {
                r.sort_unstable();
                r
            })
        };
        assert_eq!(super::ring_of(&[("a", "b"), ("b", "c")]), None);
        assert_eq!(sorted(super::ring_of(&[("cover", "base"), ("base", "bolt"), ("bolt", "cover")])), Some(vec![0, 1, 2]));
        assert_eq!(sorted(super::ring_of(&[("x", "y"), ("b", "c"), ("c", "b")])), Some(vec![1, 2]));
        assert_eq!(super::ring_of(&[]), None);
    }
}
