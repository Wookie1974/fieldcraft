//! Fork prototype for #1903 (not for upstream until the maintainer answers there): the small
//! details of a part without a feature tree found, shown and taken off its B-rep in one go.
//!
//! - `geometry.defeature.details` groups what `geometry.check` finds small or narrow against the
//!   element size into details a user can look at: an **engraving** (or pocket: walls with the
//!   floor they enclose), a **step** (one narrow riser), a **groove** (a narrow ring round an
//!   axis) and a **small face** (anything else), each with its faces and its narrowest width.
//! - `geometry.defeature.remove` takes chosen details and recognised features off the B-rep with
//!   SolidCraft's Delete Face (heal, grow) as one feature after the import, detail by detail so
//!   that one SolidCraft refuses does not stop the rest, and replies with the volume each one
//!   cost.

use std::collections::{BTreeMap, BTreeSet};

use fieldcraft_geometry::check::{CheckOptions, Kind, check};
use fieldcraft_geometry::{FaceSurface, Shape};
use serde_json::{Value, json};

use crate::requirement::Requirement;
use crate::{CommandKind, CommandSpec, EngineError, Result, Session};

pub const DETAILS: CommandSpec = CommandSpec {
    id: "geometry.defeature.details",
    label: "Find Small Details",
    params: r#"{"body": "Base", "size": 4 (the element size)} — groups what geometry.check finds small or narrow against the size into details (read-only, fork prototype #1903): `engraving` (two or more connected small or narrow faces with the faces they enclose, such as an engraved letter or a shallow pocket), `step` (one narrow riser between two faces), `groove` (one narrow ring round an axis) and `small face`. Fillets and chamfers are left to geometry.defeature.recognise. Replies `details` ([{id, category, faces, width}], `width` the narrowest finding in mm) and `summary`"#,
    form: Some(super::forms::DEFEATURE_DETAILS),
    kind: CommandKind::Model,
    requires: &[Requirement::Design],
    run: details,
};

pub const REMOVE: CommandSpec = CommandSpec {
    id: "geometry.defeature.remove",
    label: "Remove Details",
    params: r#"{"body": "Base", "size"?: 4, "details"?: true, "recognised"?: true, "below"?: {...as geometry.defeature.recognise}, "groups"?: [["F1:face:3", "F1:face:4"]]} — takes small details off the body's B-rep (fork prototype #1903): the faces are deleted and the gap healed from their neighbours (SolidCraft's Delete Face, one feature per group after the design's own), group by group: `groups` as given, or with `details` every detail geometry.defeature.details finds at `size`, and with `recognised` every proposed feature of geometry.defeature.recognise (a fillet chain whole). A group SolidCraft refuses is kept, with why (and `alone`: whether it comes off without the groups before it). Replies `removed` ([{faces, category, volume}], `volume` the mm³ that group's removal added (+) or took (−)), `refused` ([{faces, category, reason}]), `volume` {before, after, change_percent} and `faces` {before, after}"#,
    form: Some(super::forms::DEFEATURE_REMOVE),
    kind: CommandKind::Model,
    requires: &[Requirement::Design],
    run: remove,
};

/// A detail: its category, its faces (persistent names) and its narrowest width.
struct Detail {
    category: &'static str,
    faces: Vec<String>,
    width: f64,
}

fn shape<'a>(s: &'a Session, body: &str) -> Result<&'a Shape> {
    let design = s.design.as_deref().ok_or_else(|| EngineError::Params("open a design first".into()))?;
    design
        .source_body(body)
        .ok_or_else(|| EngineError::Params(format!("the open design has no body `{}`", body.chars().take(200).collect::<String>())))
}

/// The details of `shape` at element size `size` (see the module docs).
fn find(shape: &Shape, size: f64) -> Result<Vec<Detail>> {
    let findings = check(&[shape], &CheckOptions::new(size))?;
    // The narrowest finding on each small or narrow face.
    let mut flagged: BTreeMap<u32, f64> = BTreeMap::new();
    for f in findings.iter().filter(|f| matches!(f.kind, Kind::SmallFace | Kind::SliverFace)) {
        for &face in &f.face_indices {
            let w = flagged.entry(face).or_insert(f64::INFINITY);
            *w = w.min(f.value);
        }
    }
    let recognised: BTreeSet<String> = shape.recognise()?.into_iter().filter(|r| r.category != "hole").map(|r| r.face).collect();
    flagged.retain(|&f, _| !recognised.contains(&shape.face_label(f)));
    let mesh = shape.tessellate((shape.size()? * fieldcraft_geometry::EDGE_TOLERANCE).max(1e-4))?;
    let mut neighbours: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
    for faces in &mesh.edge_faces {
        if let &[a, b] = faces.as_slice()
            && a != b
        {
            neighbours.entry(a).or_default().insert(b);
            neighbours.entry(b).or_default().insert(a);
        }
    }
    let surfaces = shape.face_surfaces()?;
    let mut seen: BTreeSet<u32> = BTreeSet::new();
    let mut out = Vec::new();
    for &start in flagged.keys() {
        if !seen.insert(start) {
            continue;
        }
        // The connected flagged faces.
        let mut group = vec![start];
        let mut k = 0;
        while let Some(&f) = group.get(k) {
            k += 1;
            for &g in neighbours.get(&f).into_iter().flatten() {
                if flagged.contains_key(&g) && seen.insert(g) {
                    group.push(g);
                }
            }
        }
        // And the faces they enclose (an engraving's floor): every neighbour in the group.
        let inside: Vec<u32> = if group.len() >= 2 {
            let set: BTreeSet<u32> = group.iter().copied().collect();
            neighbours.iter().filter(|(f, n)| !set.contains(f) && !n.is_empty() && n.iter().all(|g| set.contains(g))).map(|(&f, _)| f).collect()
        } else {
            Vec::new()
        };
        let width = group.iter().filter_map(|f| flagged.get(f)).copied().fold(f64::INFINITY, f64::min);
        let closed = |f: u32| mesh.edge_faces.iter().any(|fs| fs.as_slice() == [f]);
        let category = match (group.as_slice(), inside.is_empty()) {
            ([f], _) => match surfaces.get(*f as usize).copied().flatten() {
                Some(FaceSurface::Plane { .. }) => "step",
                Some(FaceSurface::Cylinder { .. } | FaceSurface::Cone { .. }) if closed(*f) => "groove",
                _ => "small face",
            },
            _ => "engraving",
        };
        seen.extend(inside.iter().copied());
        let faces = group.iter().chain(&inside).map(|&f| shape.face_label(f)).collect();
        out.push(Detail { category, faces, width });
    }
    Ok(out)
}

fn size_of(p: &Value) -> Result<f64> {
    let size: f64 = super::req(p, "size")?;
    if !(size.is_finite() && size > 0.0 && size <= fieldcraft_model::MAX_COORD) {
        return Err(EngineError::invalid("size", "a length above 0"));
    }
    Ok(size)
}

fn details(s: &mut Session, p: &Value) -> Result<Value> {
    let body: String = super::req(p, "body")?;
    let size = size_of(p)?;
    let found = find(shape(s, &body)?, size)?;
    let mut count: BTreeMap<&str, usize> = BTreeMap::new();
    let list: Vec<Value> = found
        .iter()
        .enumerate()
        .map(|(i, d)| {
            *count.entry(d.category).or_default() += 1;
            json!({"id": i + 1, "category": d.category, "faces": d.faces, "width": d.width})
        })
        .collect();
    let summary = if list.is_empty() {
        format!("`{body}`: no small details against size {size} mm")
    } else {
        format!("`{body}`: {}", count.iter().map(|(c, n)| format!("{n} {c}")).collect::<Vec<_>>().join(", "))
    };
    Ok(json!({"body": body, "details": list, "summary": summary}))
}

fn remove(s: &mut Session, p: &Value) -> Result<Value> {
    let body: String = super::req(p, "body")?;
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    let mut recognised_warnings: Vec<String> = Vec::new();
    if let Some(given) = super::opt::<Vec<Vec<String>>>(p, "groups")? {
        groups.extend(given.into_iter().take(10_000).map(|g| ("given".to_string(), g)));
    }
    if super::opt::<bool>(p, "recognised")?.unwrap_or(false) {
        let mut params = json!({"body": body});
        if let Some(below) = p.get("below") {
            params["below"] = below.clone();
        }
        let r = s.execute("geometry.defeature.recognise", &params)?;
        recognised_warnings.extend(r["warnings"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string));
        let mut chains: BTreeMap<String, (String, Vec<String>)> = BTreeMap::new();
        for x in r["recognised"].as_array().into_iter().flatten().filter(|x| x["proposed"] == true) {
            let (Some(face), Some(category)) = (x["face"].as_str(), x["category"].as_str()) else { continue };
            let chain = x["chain"].as_str().unwrap_or(face).to_string();
            chains.entry(chain).or_insert_with(|| (category.to_string(), Vec::new())).1.push(face.to_string());
        }
        groups.extend(chains.into_values());
    }
    if super::opt::<bool>(p, "details")?.unwrap_or(false) {
        let size = size_of(p)?;
        groups.extend(find(shape(s, &body)?, size)?.into_iter().map(|d| (d.category.to_string(), d.faces)));
    }
    if groups.is_empty() {
        return Err(EngineError::Params("nothing to remove: give `groups`, `details: true` (with `size`) or `recognised: true`".into()));
    }
    // From the design before the model's body fits (they are applied again on top after), so the
    // volumes said are the details' own.
    let design = std::sync::Arc::new(s.design.as_deref().ok_or_else(|| EngineError::Params("open a design first".into()))?.unfitted());
    let measure = |d: &fieldcraft_geometry::Design| -> (f64, usize) {
        d.source_body(&body).map_or((f64::NAN, 0), |b| (b.measure().map_or(f64::NAN, |m| m.volume), b.faces().len()))
    };
    let (v0, n0) = measure(&design);
    let (mut kept, mut last, mut v) = (Vec::<Vec<String>>::new(), None, v0);
    let (mut removed, mut refused) = (Vec::new(), Vec::new());
    for (category, faces) in groups {
        // Its own Delete Face after those kept, or else one selection with all of them (SolidCraft
        // heals some details only together with others, and others only apart).
        let apart: Vec<Vec<String>> = kept.iter().cloned().chain([faces.clone()]).collect();
        let together: Vec<Vec<String>> = vec![apart.iter().flatten().cloned().collect()];
        let mut tried = design.with_face_groups_deleted(&body, &apart)?.map(|d| (d, apart));
        if tried.is_err()
            && !kept.is_empty()
            && let Ok(d) = design.with_face_groups_deleted(&body, &together)?
        {
            tried = Ok((d, together));
        }
        match tried {
            Ok((next, groups)) => {
                let (v1, _) = measure(&next);
                removed.push(json!({"faces": faces, "category": category, "volume": v1 - v}));
                (kept, last, v) = (groups, Some(next), v1);
            }
            Err(why) => {
                // Whether SolidCraft takes it off on its own, without the groups kept before it.
                let alone = !kept.is_empty() && matches!(design.with_face_groups_deleted(&body, std::slice::from_ref(&faces)), Ok(Ok(_)));
                refused.push(json!({"faces": faces, "category": category, "reason": why, "alone": alone}));
            }
        }
    }
    let (v1, n1) = last.as_ref().map_or((v0, n0), measure);
    if let Some(next) = last {
        s.design = Some(std::sync::Arc::new(next));
        // The model's own changes to the design (body fits, partitions, merges) again on top.
        super::datum::recut(s)?;
    }
    Ok(json!({
        "body": body,
        "removed": removed,
        "refused": refused,
        "volume": {"before": v0, "after": v1, "change_percent": 100.0 * (v1 - v0) / v0},
        "faces": {"before": n0, "after": n1},
        "warnings": recognised_warnings,
    }))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    /// An engraved letter and a 0.05 mm step are found as an engraving and a step. Removing them
    /// fills the engraving exactly (2 × 12 × 0.5 mm³); SolidCraft refuses the step riser on its
    /// own (solidcraft#44293), which the reply says, and the part keeps it.
    #[test]
    fn an_engraving_and_a_step_are_found_and_removed() {
        let (_d, native) = super::super::datum::tests::scripted(json!([
            {"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 60, "width": 40, "height": 20, "body_name": "Plate"}},
            {"command": "solid.box", "params": {"corner": [30, 0, 0], "length": 30, "width": 40, "height": 20.05, "body_name": "Pad"}},
            {"command": "solid.combine", "params": {"target": "Plate", "tools": ["Pad"], "operation": "join"}},
            {"command": "solid.box", "params": {"corner": [10, 10, 19.5], "length": 2, "width": 12, "height": 1, "operation": "cut", "targets": ["Plate"]}}
        ]));
        let dir = crate::tests::TempDir::new();
        let path = dir.path().join("part.step");
        let mut native = native;
        native.execute("geometry.export.step", &json!({"path": path.to_str().unwrap()})).unwrap();
        let mut s = crate::Session::default();
        s.execute("geometry.open", &json!({"path": path.to_str().unwrap()})).unwrap();
        let body = s.design.as_ref().unwrap().bodies[0].name.clone();
        let d = s.execute("geometry.defeature.details", &json!({"body": body, "size": 4})).unwrap();
        let cats: Vec<&str> = d["details"].as_array().unwrap().iter().map(|x| x["category"].as_str().unwrap()).collect();
        assert!(cats.contains(&"engraving") && cats.contains(&"step"), "{d}");
        let r = s.execute("geometry.defeature.remove", &json!({"body": body, "size": 4, "details": true})).unwrap();
        let removed = r["removed"].as_array().unwrap();
        let engraving = removed.iter().find(|x| x["category"] == "engraving").unwrap_or_else(|| panic!("{r}"));
        assert!((engraving["volume"].as_f64().unwrap() - 12.0).abs() < 1e-6, "{r}");
        for x in r["refused"].as_array().unwrap() {
            assert_eq!(x["category"], "step", "{r}");
            assert!(x["reason"].as_str().unwrap().contains("cannot close"), "{r}");
        }
        let left = s.execute("geometry.defeature.details", &json!({"body": body, "size": 4})).unwrap();
        assert!(left["details"].as_array().unwrap().iter().all(|x| x["category"] == "step"), "{left}");
    }
}
