//! Defeaturing for meshing: `geometry.defeature` takes holes, fillets, chamfers and small bosses
//! out of the open design by suppressing their SolidCraft features (virtually, as a face merge,
//! when a feature cannot be suppressed on its own), and `geometry.defeature.propose` lists the
//! candidates of a body against size thresholds and the last geometry.check.
//! `geometry.defeature.recognise` finds a body's fillets, chamfers and holes on its B-rep alone,
//! for a part without a feature tree (an imported STEP or IGES file), and says how each is taken
//! out for meshing.
//!
//! A defeature is part of the model (`fieldcraft_model::Defeature`, by feature id); the geometry
//! layer applies it to the design as opened (`fieldcraft_geometry::defeature`), before the
//! partitions, whenever the design is opened or cut again ([`super::datum::partitioned`]), so the
//! meshers, the viewport and the checks all see the part without them.

use std::collections::{BTreeMap, BTreeSet};

use fieldcraft_geometry::defeature::{Candidate, candidate};
use fieldcraft_model::Defeature;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::requirement::Requirement;
use crate::{CommandKind, CommandSpec, EngineError, Result, Session};

pub const DEFEATURE: CommandSpec = CommandSpec {
    id: "geometry.defeature",
    label: "Defeature",
    params: r#"{"name": "Small", "features": [3, "F7"] (feature ids, as geometry.features and geometry.defeature.propose list them; or the text "3, F7")} — takes features of the open design out for meshing: the design is rebuilt without them, as SolidCraft builds it with them suppressed (a hole filled, a fillet or chamfer back to its sharp edge, a boss gone), and the other faces keep their persistent names. A feature that cannot be suppressed alone (a later feature needs it, or a body would go) is defeatured virtually instead: its faces are merged into the neighbour they share the longest edges with, for meshing only (virtual topology; the B-rep keeps it). A feature that builds a body or a sketch, or one the design lacks, is an error. Kept in the model by feature id and applied again whenever the design is opened (before the partitions); the same name again replaces its features. A suppressed feature affects every body it shaped. The bodies lose their meshes (`replaced`; remesh them); sets naming their faces are `stale_sets`. Replies `suppressed` (feature ids), `virtual` ([{feature, reason}]) and `bodies`. One undo step; geometry.defeature.delete turns them back on"#,
    form: Some(super::forms::DEFEATURE),
    kind: CommandKind::Model,
    requires: &[Requirement::Design],
    run: defeature,
};

pub const DEFEATURE_DELETE: CommandSpec = CommandSpec {
    id: "geometry.defeature.delete",
    label: "Delete Defeature",
    params: r#"{"name": "Small"} — turns a defeature's features back on: the design is rebuilt with them; the bodies they shaped lose their meshes (`replaced`)"#,
    form: Some(super::forms::DEFEATURE_DELETE),
    kind: CommandKind::Model,
    requires: &[Requirement::Defeature],
    run: delete,
};

pub const DEFEATURE_PROPOSE: CommandSpec = CommandSpec {
    id: "geometry.defeature.propose",
    label: "Propose Defeaturing",
    params: r#"{"body": "Base", "below"?: {"hole_diameter"?: 6, "fillet_radius"?: 2, "chamfer"?: 1, "boss_height"?: 2} (lengths), "from_check"?: false, "name"?: "Defeature"} — lists the features of a body (as opened) that defeaturing may take out (read-only): holes (a hole, or a cut of a circle or cylinder) by diameter, fillets by radius, chamfers by distance, bosses (a join of an extrude, cylinder or box) by height. A candidate is `proposed` when it is smaller than its `below` threshold, or with `from_check` when one of its faces is a finding of the last geometry.check (still marked). Replies `candidates` ([{id, feature, name, type, category, size, faces, proposed, suppressed, by, method}]: `suppressed` when a defeature takes it out, `by` that defeature, `method` suppressed or virtual), `proposal` (the proposed ids) and `name`, the defeature the panel's on/off switches edit (geometry.defeature with that name)"#,
    form: Some(super::forms::DEFEATURE_PROPOSE),
    kind: CommandKind::Model,
    requires: &[Requirement::Design],
    run: propose,
};

pub const DEFEATURE_RECOGNISE: CommandSpec = CommandSpec {
    id: "geometry.defeature.recognise",
    label: "Recognise Features",
    params: r#"{"body": "Base", "below"?: {"hole_diameter"?: 6, "fillet_radius"?: 2, "chamfer"?: 1} (lengths)} — finds the fillets, chamfers and holes of a body on its B-rep alone, for a part without a feature tree such as an imported STEP or IGES file (read-only): a fillet is an open cylinder, torus or sphere face that meets two or more neighbours tangentially (within 1°), sized by its radius; a chamfer a plane face that meets two or more neighbours at more than 1° and less than 89°, sized by its mean width (2 × area / perimeter); a hole a cylinder face that closes round its axis with the material outside it, sized by its diameter. One face is one feature; fillets that meet tangentially (a round and the corner blend where it runs into another) are one `chain`, named after its first face. A recognised feature is `proposed` when it is smaller than its `below` threshold, a fillet only when every round of its chain is (the chain comes off whole; a small one held by a larger one says so in `held`). Replies `recognised` ([{category, face, size, chain, proposed, held?, take_out}]): a fillet's or chamfer's `take_out` is the geometry.face.absorb that merges it into its best neighbour for meshing ({"command", "params"}, named `Fillet-1`, `Chamfer-1`, …); a hole has none, since filling it needs the B-rep changed (`reason`), and `proposal`, the proposed faces"#,
    form: Some(super::forms::DEFEATURE_RECOGNISE),
    kind: CommandKind::Model,
    requires: &[Requirement::Design],
    run: recognise,
};

/// A feature id: `3` or `"F3"`.
#[derive(Deserialize)]
#[serde(untagged)]
enum FeatureId {
    Id(u64),
    Name(String),
}

/// The feature ids of `features`: a list, or the form's text (`3, F7`).
fn ids(p: &Value) -> Result<Vec<u64>> {
    let given: Vec<FeatureId> = match p.get("features") {
        Some(Value::String(t)) if t.len() <= 64 * 1024 => {
            t.split([',', ' ', ';']).filter(|w| !w.is_empty()).map(|w| FeatureId::Name(w.to_string())).collect()
        }
        _ => super::req(p, "features")?,
    };
    if given.is_empty() || given.len() > fieldcraft_model::virtual_faces::MAX_DEFEATURE_FEATURES {
        return Err(EngineError::invalid("features", format!("1 to {} feature ids", fieldcraft_model::virtual_faces::MAX_DEFEATURE_FEATURES)));
    }
    let mut out = Vec::with_capacity(given.len());
    for f in given {
        let id = match f {
            FeatureId::Id(id) => Some(id),
            FeatureId::Name(n) => n.strip_prefix('F').unwrap_or(&n).parse().ok(),
        };
        match id {
            Some(id) if !out.contains(&id) => out.push(id),
            Some(_) => {}
            None => return Err(EngineError::invalid("features", "feature ids: 3 or \"F3\"")),
        }
    }
    Ok(out)
}

/// The bodies of the open design (as opened) that features `ids` shaped.
fn shaped(s: &Session, ids: &BTreeSet<u64>) -> Vec<String> {
    let Some(design) = s.design.as_deref() else { return Vec::new() };
    let graph = design.undefeatured().features(None).unwrap_or_default();
    let sources: Vec<String> = graph.into_iter().filter(|b| b.features.iter().any(|f| ids.contains(&f.id))).map(|b| b.body).collect();
    // A body the partitions cut: each of its cells.
    design.bodies.iter().map(|b| b.name.clone()).filter(|n| design.source_of(n).is_some_and(|src| sources.iter().any(|x| x == src))).collect()
}

/// What the design's defeatures did with the features of `name`, as the reply lists them.
fn outcome(s: &Session, name: &str) -> (Vec<u64>, Vec<Value>) {
    let report = s.design.as_deref().map(|d| d.defeat_report().to_vec()).unwrap_or_default();
    let mine = report.into_iter().filter(|r| r.defeature == name);
    let (mut suppressed, mut virt) = (Vec::new(), Vec::new());
    for r in mine {
        if r.method == "suppressed" {
            suppressed.push(r.feature);
        } else {
            virt.push(json!({"feature": r.feature, "reason": r.reason}));
        }
    }
    (suppressed, virt)
}

fn defeature(s: &mut Session, p: &Value) -> Result<Value> {
    let name = super::name(p)?.to_string();
    let features = ids(p)?;
    let before: BTreeSet<u64> = s.model.defeatures().iter().filter(|d| d.name == name).flat_map(|d| d.features.clone()).collect();
    s.model.set_defeature(Defeature { name: name.clone(), features: features.clone() })?;
    let mut touched = before;
    touched.extend(&features);
    let bodies = shaped(s, &touched);
    let merges: Vec<String> = features.iter().map(|id| format!("merge {name}-F{id}")).collect();
    let mut errors = vec![format!("defeature {name}")];
    errors.extend(merges);
    let reply = super::virtual_faces::reapply(s, &errors, &bodies, json!({"name": name}))?;
    let (suppressed, virt) = outcome(s, &name);
    let bodies = shaped(s, &touched);
    let mut reply = reply;
    if let Some(o) = reply.as_object_mut() {
        o.insert("suppressed".into(), json!(suppressed));
        o.insert("virtual".into(), json!(virt));
        o.insert("bodies".into(), json!(bodies));
    }
    Ok(reply)
}

fn delete(s: &mut Session, p: &Value) -> Result<Value> {
    let name = super::name(p)?;
    let removed = s.model.remove_defeature(name)?;
    let bodies = shaped(s, &removed.features.iter().copied().collect());
    let mut cleared = super::datum::recut(s)?;
    cleared.extend(super::replace::clear(&mut s.model, bodies.iter().map(String::as_str)));
    Ok(cleared.report_if_any(s, json!({"deleted": name, "features": removed.features, "bodies": bodies})))
}

/// Size thresholds of a proposal (mm).
#[derive(Deserialize, Default, Clone, Copy)]
#[serde(deny_unknown_fields)]
struct Below {
    hole_diameter: Option<f64>,
    fillet_radius: Option<f64>,
    chamfer: Option<f64>,
    boss_height: Option<f64>,
}

impl Below {
    fn of(&self, category: &str) -> Option<f64> {
        match category {
            "hole" => self.hole_diameter,
            "fillet" => self.fillet_radius,
            "chamfer" => self.chamfer,
            "boss" => self.boss_height,
            _ => None,
        }
    }
}

fn recognise(s: &mut Session, p: &Value) -> Result<Value> {
    let body: String = super::req(p, "body")?;
    let below: Below = super::opt(p, "below")?.unwrap_or_default();
    if below.boss_height.is_some() {
        return Err(EngineError::invalid("below", "`boss_height`: bosses are not recognised without a feature tree yet"));
    }
    for (k, v) in [("hole_diameter", below.hole_diameter), ("fillet_radius", below.fillet_radius), ("chamfer", below.chamfer)] {
        if v.is_some_and(|v| !(0.0..=fieldcraft_model::MAX_COORD).contains(&v)) {
            return Err(EngineError::invalid("below", format!("`{k}` is a length of 0 or more")));
        }
    }
    let design = s.design.as_deref().ok_or_else(|| EngineError::Params("open a design first".into()))?;
    let shape = design
        .body(&body)
        .ok_or_else(|| EngineError::Params(format!("the open design has no body `{}`", body.chars().take(200).collect::<String>())))?;
    let found = shape.recognise()?;
    // Without a fillet limit, one from the part: fillets narrower than half the default element
    // size (the tet mesher's, a twentieth-odd of the body's diagonal) are below what a mesh of that
    // size resolves; those in inside corners are left, as stress gathers there.
    let given_fillet = below.fillet_radius.is_some();
    let suggested = 0.5 * shape.size()? / fieldcraft_mesh::tet::DEFAULT_ELEMENTS_ACROSS;
    let below = Below { fillet_radius: below.fillet_radius.or(Some(suggested)), ..below };
    let mut warnings: Vec<String> = Vec::new();
    // A chain of fillets is proposed whole or not at all: only when every round in it is below
    // the threshold, and, with the suggested limit, none of it in an inside corner.
    let small = |r: &fieldcraft_geometry::recognise::Recognised| {
        below.of(r.category).is_some_and(|t| r.size < t) && (given_fillet || r.category != "fillet" || r.inside_corner != Some(true))
    };
    let chain_small: BTreeMap<usize, bool> = found.iter().fold(BTreeMap::new(), |mut m, r| {
        *m.entry(r.chain).or_insert(true) &= small(r);
        m
    });
    let (mut recognised, mut proposal) = (Vec::new(), Vec::new());
    let mut taken: BTreeMap<&'static str, usize> = BTreeMap::new();
    for r in &found {
        let proposed = small(r) && chain_small.get(&r.chain).copied().unwrap_or(false);
        if proposed {
            proposal.push(r.face.clone());
        }
        let chain = found.get(r.chain).map_or(r.face.clone(), |c| c.face.clone());
        let mut entry = json!({"category": r.category, "face": r.face, "size": r.size, "chain": chain, "proposed": proposed});
        if let Some(inside) = r.inside_corner {
            entry["inside_corner"] = json!(inside);
        }
        if inside_kept(r, given_fillet, &below) {
            entry["kept"] = json!(
                "an inside corner, where stress gathers: taking the fillet off leaves a sharp corner whose stress grows as the mesh gets finer; give a `below` fillet radius to take it off anyway"
            );
        }
        if proposed && given_fillet && r.inside_corner == Some(true) {
            warnings.push(format!(
                "fillet `{}` (radius {}) is in an inside corner, where stress gathers: taking it off leaves a sharp corner whose stress grows as the mesh gets finer; keep it where the stress there matters",
                r.face,
                crate::units::shown_length(s, r.size)
            ));
        }
        if small(r) && !proposed {
            entry["held"] = json!("it continues a larger round of its chain, which stays: the chain comes off whole or not at all");
        }
        if let Some(o) = entry.as_object_mut() {
            if r.category == "hole" {
                o.insert("take_out".into(), Value::Null);
                o.insert("reason".into(), json!("filling a hole needs the B-rep changed, which meshing-only defeaturing cannot do yet"));
            } else {
                let into = shape.absorbing_neighbour(&r.face)?;
                let k = taken.entry(r.category).or_default();
                *k += 1;
                let label = if r.category == "fillet" { "Fillet" } else { "Chamfer" };
                o.insert(
                    "take_out".into(),
                    json!({"command": "geometry.face.absorb", "params": {"name": format!("{label}-{k}"), "face": {"body": body, "face": r.face}, "into": into}}),
                );
            }
        }
        recognised.push(entry);
    }
    let count = |c: &str| recognised.iter().filter(|r| r["category"] == c).count();
    let summary = format!(
        "`{body}`: {} fillets, {} chamfers, {} holes recognised; {} proposed",
        count("fillet"),
        count("chamfer"),
        count("hole"),
        proposal.len()
    );
    let mut out = json!({"body": body, "recognised": recognised, "proposal": proposal, "summary": summary, "warnings": warnings});
    if !given_fillet {
        out["suggested_below"] =
            json!({"fillet_radius": suggested, "why": "half the default element size: a mesh of that size does not resolve a narrower fillet"});
    }
    Ok(out)
}

/// Whether `r`, a fillet under the limit in an inside corner, was kept back because the limit was
/// the suggested one.
fn inside_kept(r: &fieldcraft_geometry::recognise::Recognised, given_fillet: bool, below: &Below) -> bool {
    !given_fillet && r.category == "fillet" && r.inside_corner == Some(true) && below.fillet_radius.is_some_and(|t| r.size < t)
}

fn propose(s: &mut Session, p: &Value) -> Result<Value> {
    let body: String = super::req(p, "body")?;
    let below: Below = super::opt(p, "below")?.unwrap_or_default();
    for (k, v) in [
        ("hole_diameter", below.hole_diameter),
        ("fillet_radius", below.fillet_radius),
        ("chamfer", below.chamfer),
        ("boss_height", below.boss_height),
    ] {
        if v.is_some_and(|v| !(0.0..=fieldcraft_model::MAX_COORD).contains(&v)) {
            return Err(EngineError::invalid("below", format!("`{k}` is a length of 0 or more")));
        }
    }
    let from_check: bool = super::opt(p, "from_check")?.unwrap_or(false);
    let name = match p.get("name") {
        None | Some(Value::Null) => "Defeature".to_string(),
        Some(_) => super::name(p)?.to_string(),
    };
    let design = s.design.as_deref().ok_or_else(|| EngineError::Params("open a design first".into()))?;
    let source = design
        .source_of(&body)
        .ok_or_else(|| EngineError::Params(format!("the open design has no body `{}`", body.chars().take(200).collect::<String>())))?;
    let graph = design.undefeatured().features(Some(source))?;
    // The faces the last check marked on the body (merged faces by their B-rep faces).
    let mut flagged: BTreeSet<String> = BTreeSet::new();
    if from_check {
        let marks = crate::view::geometry_marks(s)
            .ok_or_else(|| EngineError::Params("`from_check`: run geometry.check (with marks) on the open design first".into()))?;
        for (b, i) in marks.marks.iter().flat_map(|m| m.faces.iter()) {
            if design.source_of(b) != Some(source) {
                continue;
            }
            if let Some(f) = design.body(b).and_then(|shape| shape.faces().get(*i as usize)) {
                flagged.insert(f.name.split('#').next().unwrap_or(&f.name).to_string());
                flagged.extend(f.members.iter().cloned());
            }
        }
    }
    // Which defeature takes each feature out, and how.
    let by: BTreeMap<u64, (String, &'static str)> = design.defeat_report().iter().map(|r| (r.feature, (r.defeature.clone(), r.method))).collect();
    let mut candidates = Vec::new();
    let mut proposal = Vec::new();
    for c in graph.iter().flat_map(|b| b.features.iter()).filter_map(candidate) {
        let Candidate { id, name: fname, kind, category, size, faces } = c;
        let small = below.of(category).is_some_and(|t| size < t);
        let hit = faces.iter().any(|f| flagged.contains(f));
        let proposed = small || hit;
        if proposed {
            proposal.push(id);
        }
        let taken = by.get(&id);
        candidates.push(json!({
            "id": id,
            "feature": format!("F{id}"),
            "name": fname,
            "type": kind,
            "category": category,
            "size": size,
            "faces": faces,
            "proposed": proposed,
            "suppressed": taken.is_some(),
            "by": taken.map(|t| t.0.clone()),
            "method": taken.map(|t| t.1),
        }));
    }
    let off = candidates.iter().filter(|c| c["suppressed"] == true).count();
    let summary = format!(
        "{} on `{source}`: {} proposed, {} defeatured",
        match candidates.len() {
            1 => "1 candidate".to_string(),
            n => format!("{n} candidates"),
        },
        proposal.len(),
        off
    );
    Ok(json!({"body": source, "name": name, "candidates": candidates, "proposal": proposal, "summary": summary}))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::Session;

    fn faces(s: &Session) -> usize {
        s.design.as_ref().unwrap().bodies[0].faces().len()
    }

    fn hole(s: &mut Session) -> u64 {
        let body = s.design.as_ref().unwrap().bodies[0].name.clone();
        let r = s.execute("geometry.defeature.propose", &json!({"body": body, "below": {"hole_diameter": 12}})).unwrap();
        assert_eq!(r["proposal"].as_array().map(Vec::len), Some(1), "{r}");
        r["proposal"][0].as_u64().unwrap()
    }

    /// The sample plate: its hole is proposed below 12 mm, suppressing it gives a block meshed
    /// without it (tet and hex), undo and redo take it out and put it back, it is saved and
    /// replayed on open, and deleting the defeature brings the hole back.
    #[test]
    fn the_plate_hole_is_suppressed_meshed_undone_saved_and_restored() {
        let (mut s, dir) = super::super::datum::tests::plate();
        let body = s.design.as_ref().unwrap().bodies[0].name.clone();
        assert_eq!(faces(&s), 7);
        let none = s.execute("geometry.defeature.propose", &json!({"body": body, "below": {"hole_diameter": 5}})).unwrap();
        assert_eq!((none["candidates"].as_array().map(Vec::len), none["proposal"].as_array().map(Vec::len)), (Some(1), Some(0)), "{none}");
        let id = hole(&mut s);
        s.execute("mesh.tet.generate", &json!({"body": body, "size": 4})).unwrap();
        let with_hole = s.model.elements().len();
        let r = s.execute("geometry.defeature", &json!({"name": "Holes", "features": [id]})).unwrap();
        assert_eq!(r["suppressed"], json!([id]), "{r}");
        assert_eq!(r["replaced"][0]["body"].as_str(), Some(body.as_str()), "{r}");
        assert_eq!(faces(&s), 6);
        // The proposal shows it off, by the defeature.
        let p = s.execute("geometry.defeature.propose", &json!({"body": body})).unwrap();
        assert_eq!((p["candidates"][0]["suppressed"].as_bool(), p["candidates"][0]["by"].as_str()), (Some(true), Some("Holes")), "{p}");
        // Meshed without it: a tet mesh fills the whole block, and the block sweeps into hexes.
        s.execute("mesh.tet.generate", &json!({"body": body, "size": 4})).unwrap();
        let volume = |s: &Session| s.design.as_ref().unwrap().bodies[0].measure().unwrap().volume;
        assert!((volume(&s) - 40.0 * 30.0 * 10.0).abs() < 1e-6, "{}", volume(&s));
        assert_ne!(s.model.elements().len(), with_hole);
        s.execute("mesh.hex.sweep", &json!({"body": body, "size": 5})).unwrap();
        assert!(s.model.elements().values().all(|e| e.nodes.len() == 8), "a block sweeps into hexes only");
        // Undo the meshes and the defeature: the hole is back; redo takes it out again.
        while !s.model.defeatures().is_empty() {
            s.execute("edit.undo", &json!({})).unwrap();
        }
        assert_eq!(faces(&s), 7);
        s.execute("edit.redo", &json!({})).unwrap();
        assert_eq!(faces(&s), 6);
        // Saved, and replayed on open of the model and on a re-open of the design.
        let file = dir.join("defeatured.fieldcraft");
        s.execute("file.save", &json!({"path": file.to_str().unwrap()})).unwrap();
        let mut t = Session::default();
        t.execute("file.open", &json!({"path": file.to_str().unwrap()})).unwrap();
        assert_eq!((t.model.defeatures().len(), faces(&t)), (1, 6));
        let design = s.sources.design.as_ref().unwrap().path().to_string();
        s.execute("geometry.open", &json!({"path": design})).unwrap();
        assert_eq!(faces(&s), 6);
        // Switched back on.
        let r = s.execute("geometry.defeature.delete", &json!({"name": "Holes"})).unwrap();
        assert_eq!(r["features"], json!([id]), "{r}");
        assert_eq!(faces(&s), 7);
        std::fs::remove_dir_all(dir).ok();
    }

    /// Unknown features, body-building ones and bad ids are refused and leave the model as it was.
    #[test]
    fn bad_features_are_refused() {
        let (mut s, dir) = super::super::datum::tests::plate();
        for features in [json!([999]), json!(["Fx"]), json!([]), json!("F1, x"), json!(7)] {
            assert!(s.execute("geometry.defeature", &json!({"name": "Bad", "features": features})).is_err(), "{features}");
        }
        let body = s.design.as_ref().unwrap().bodies[0].name.clone();
        let base = s.execute("geometry.features", &json!({"body": body})).unwrap()["bodies"][0]["features"][0]["id"].as_u64().unwrap();
        let e = s.execute("geometry.defeature", &json!({"name": "Bad", "features": [base]})).unwrap_err();
        assert!(e.to_string().contains("builds a body"), "{e}");
        assert!(s.model.defeatures().is_empty() && faces(&s) == 7);
        for below in [json!({"hole_diameter": -1}), json!({"hole_diameter": "x"}), json!({"nope": 1})] {
            assert!(s.execute("geometry.defeature.propose", &json!({"body": body, "below": below})).is_err(), "{below}");
        }
        assert!(s.execute("geometry.defeature.propose", &json!({"body": "Nope"})).is_err());
        std::fs::remove_dir_all(dir).ok();
    }

    /// On the bracket's B-rep alone, its 6 mm fillet and its two 8 mm holes are recognised, and
    /// nothing else: the fillet is proposed below 8 mm and taken out with the absorb it names,
    /// which merges it into a neighbour; a hole has no meshing-only take-out.
    #[test]
    fn a_brackets_fillet_and_holes_are_recognised_on_its_geometry() {
        let (_dir, mut s) = super::super::datum::tests::scripted(json!([
            {"command": "sketch.create", "params": {"plane": "XY", "name": "Profile"}},
            {"command": "sketch.line", "params": {"points": [[0, 0], [60, 0], [60, 8], [8, 8], [8, 50], [0, 50]], "closed": true}},
            {"command": "sketch.finish", "params": {}},
            {"command": "solid.extrude", "params": {"distance": 40, "body_name": "Bracket"}},
            {"command": "solid.fillet", "params": {"edges": [[8, 8, 20]], "radius": 6}},
            {"command": "solid.hole", "params": {"position": [40, 8, 20], "diameter": 8}},
            {"command": "solid.hole", "params": {"position": [8, 32, 20], "diameter": 8}}
        ]));
        let r = s.execute("geometry.defeature.recognise", &json!({"body": "Bracket", "below": {"fillet_radius": 8}})).unwrap();
        let found: Vec<(String, f64)> = r["recognised"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| (x["category"].as_str().unwrap().to_string(), (x["size"].as_f64().unwrap() * 1e6).round() / 1e6))
            .collect();
        let mut sorted = found.clone();
        sorted.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(sorted, [("fillet".to_string(), 6.0), ("hole".to_string(), 8.0), ("hole".to_string(), 8.0)], "{r}");
        assert_eq!(r["proposal"].as_array().unwrap().len(), 1, "{r}");
        let fillet = r["recognised"].as_array().unwrap().iter().find(|x| x["category"] == "fillet").unwrap().clone();
        assert!(r["recognised"].as_array().unwrap().iter().filter(|x| x["category"] == "hole").all(|x| x["take_out"].is_null()), "{r}");
        let before = faces(&s);
        let take = &fillet["take_out"];
        assert_eq!(take["command"], "geometry.face.absorb", "{r}");
        s.execute("geometry.face.absorb", &take["params"]).unwrap();
        assert_eq!(faces(&s), before - 1);
        assert!(s.execute("geometry.defeature.recognise", &json!({"body": "Bracket", "below": {"boss_height": 2}})).is_err());
        assert!(s.execute("geometry.defeature.recognise", &json!({"body": "Nope"})).is_err());
    }

    /// A hole cut as two half cylinders is no pair of fillets: each half meets the other on its
    /// own surface, so neither blends two other faces (and a split hole is not yet a hole).
    #[test]
    fn a_hole_in_two_halves_is_not_taken_for_fillets() {
        let (mut s, dir) = super::super::datum::tests::plate_of(&fieldcraft_geometry::sample::Plate { hole_halves: true, ..Default::default() });
        let body = s.design.as_ref().unwrap().bodies[0].name.clone();
        let r = s.execute("geometry.defeature.recognise", &json!({"body": body})).unwrap();
        assert!(r["recognised"].as_array().unwrap().iter().all(|x| x["category"] != "fillet"), "{r}");
        std::fs::remove_dir_all(dir).ok();
    }

    /// A block's 6 mm upright round runs into the 2 mm rounds of its bottom edges through corner
    /// blends: all of them are one chain, held while the 6 mm round stays and proposed together
    /// once the threshold takes it too.
    #[test]
    fn a_round_chain_is_proposed_whole_or_not_at_all() {
        let (_d, mut s) = super::super::datum::tests::scripted(json!([
            {"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 40, "width": 30, "height": 20, "body_name": "Block"}},
            {"command": "solid.fillet", "params": {"edges": [[40, 0, 10]], "radius": 6}},
            {"command": "solid.fillet", "params": {"edges": [[20, 0, 0], [40, 15, 0]], "radius": 2}}
        ]));
        let r = s.execute("geometry.defeature.recognise", &json!({"body": "Block", "below": {"fillet_radius": 2.5}})).unwrap();
        let fillets: Vec<&serde_json::Value> = r["recognised"].as_array().unwrap().iter().filter(|x| x["category"] == "fillet").collect();
        assert!(fillets.len() >= 4, "the upright round, two edge rounds and a corner blend: {r}");
        assert!(fillets.iter().all(|x| x["chain"] == fillets[0]["chain"]), "one chain: {r}");
        assert!(fillets.iter().all(|x| x["proposed"] == false), "held by the 6 mm round: {r}");
        assert!(fillets.iter().filter(|x| x["size"].as_f64().unwrap() < 2.5).all(|x| x["held"].is_string()), "{r}");
        let all = s.execute("geometry.defeature.recognise", &json!({"body": "Block", "below": {"fillet_radius": 8}})).unwrap();
        assert!(all["recognised"].as_array().unwrap().iter().filter(|x| x["category"] == "fillet").all(|x| x["proposed"] == true), "{all}");
    }

    /// A block's 2 mm chamfer along one edge is recognised on its geometry, sized by its mean
    /// width 2 × area / perimeter, and its square edges are not.
    #[test]
    fn a_chamfer_is_recognised_by_its_mean_width() {
        let (_dir, mut s) = super::super::datum::tests::scripted(json!([
            {"command": "sketch.create", "params": {"plane": "XY", "name": "Profile"}},
            {"command": "sketch.line", "params": {"points": [[0, 0], [60, 0], [60, 40], [0, 40]], "closed": true}},
            {"command": "sketch.finish", "params": {}},
            {"command": "solid.extrude", "params": {"distance": 20, "body_name": "Block"}},
            {"command": "solid.chamfer", "params": {"edges": [[60, 20, 20]], "distance": 2}}
        ]));
        let r = s.execute("geometry.defeature.recognise", &json!({"body": "Block", "below": {"chamfer": 3}})).unwrap();
        let found = r["recognised"].as_array().unwrap();
        assert_eq!(found.len(), 1, "{r}");
        let c = &found[0];
        // A 2 √2 × 40 strip: 2 A / P = 2 (2 √2 · 40) / (2 (40 + 2 √2)).
        let (w, l) = (2.0 * std::f64::consts::SQRT_2, 40.0);
        let width = 2.0 * w * l / (2.0 * (w + l));
        assert_eq!(c["category"], "chamfer", "{r}");
        assert!((c["size"].as_f64().unwrap() - width).abs() < 1e-3, "{r}");
        assert_eq!(c["proposed"], true, "{r}");
        let before = faces(&s);
        s.execute("geometry.face.absorb", &c["take_out"]["params"]).unwrap();
        assert_eq!(faces(&s), before - 1);
    }

    /// The bracket's 6 mm fillet is proposed below 8 mm, defeatured back to a sharp corner and
    /// meshed; its holes stay.
    /// Without a limit, small fillets on outside edges are proposed at a size from the part,
    /// one in an inside corner is kept and says why; with a limit given it is proposed too, with
    /// a warning.
    #[test]
    fn a_small_fillet_in_an_inside_corner_is_kept_unless_asked() {
        let (_dir, mut s) = super::super::datum::tests::scripted(json!([
            {"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 60, "width": 40, "height": 10, "body_name": "L"}},
            {"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 10, "width": 40, "height": 60, "operation": "join", "targets": ["L"]}},
            {"command": "solid.fillet", "params": {"edges": [[10, 20, 10]], "radius": 0.5}},
            {"command": "solid.fillet", "params": {"edges": [[0, 20, 60]], "radius": 0.5}},
        ]));
        let r = s.execute("geometry.defeature.recognise", &json!({"body": "L"})).unwrap();
        let fillets: Vec<&serde_json::Value> = r["recognised"].as_array().unwrap().iter().filter(|x| x["category"] == "fillet").collect();
        let inside: Vec<_> = fillets.iter().filter(|x| x["inside_corner"] == true).collect();
        let outside: Vec<_> = fillets.iter().filter(|x| x["inside_corner"] == false).collect();
        assert_eq!((inside.len(), outside.len()), (1, 1), "{r}");
        assert!(outside[0]["proposed"] == true && inside[0]["proposed"] == false && inside[0]["kept"].is_string(), "{r}");
        assert!(r["suggested_below"]["fillet_radius"].as_f64().unwrap() > 0.5, "{r}");
        let r = s.execute("geometry.defeature.recognise", &json!({"body": "L", "below": {"fillet_radius": 1}})).unwrap();
        assert_eq!(r["proposal"].as_array().map(Vec::len), Some(2), "{r}");
        assert!(r["warnings"].to_string().contains("inside corner"), "{r}");
    }

    #[test]
    fn a_bracket_is_meshed_with_its_small_fillet_defeatured() {
        let (_dir, mut s) = super::super::datum::tests::scripted(json!([
            {"command": "sketch.create", "params": {"plane": "XY", "name": "Profile"}},
            {"command": "sketch.line", "params": {"points": [[0, 0], [60, 0], [60, 8], [8, 8], [8, 50], [0, 50]], "closed": true}},
            {"command": "sketch.finish", "params": {}},
            {"command": "solid.extrude", "params": {"distance": 40, "body_name": "Bracket"}},
            {"command": "solid.fillet", "params": {"edges": [[8, 8, 20]], "radius": 6}},
            {"command": "solid.hole", "params": {"position": [40, 8, 20], "diameter": 8}},
            {"command": "solid.hole", "params": {"position": [8, 32, 20], "diameter": 8}}
        ]));
        let p = s.execute("geometry.defeature.propose", &json!({"body": "Bracket", "below": {"fillet_radius": 8}})).unwrap();
        let cats: Vec<&str> = p["candidates"].as_array().unwrap().iter().filter_map(|c| c["category"].as_str()).collect();
        assert_eq!(cats, ["fillet", "hole", "hole"], "{p}");
        let fillet = p["proposal"].as_array().unwrap().clone();
        assert_eq!(fillet.len(), 1);
        let before = faces(&s);
        let r = s.execute("geometry.defeature", &json!({"name": "Fillets", "features": fillet})).unwrap();
        assert_eq!(r["suppressed"], json!(fillet), "{r}");
        assert_eq!(faces(&s), before - 1);
        let r = s.execute("mesh.tet.generate", &json!({"body": "Bracket", "size": 4})).unwrap();
        assert!(r["elements"].as_u64().unwrap_or(0) > 0, "{r}");
    }

    /// The faces of `body` on the plane `x[axis] = at`, as set members.
    fn faces_on(s: &Session, body: &str, axis: usize, at: f64) -> Vec<serde_json::Value> {
        let b = s.design.as_ref().unwrap().body(body).unwrap();
        b.faces()
            .iter()
            .zip(b.face_surfaces().unwrap())
            .filter(|(_, surface)| match surface {
                Some(fieldcraft_geometry::FaceSurface::Plane { normal, point }) => normal[axis].abs() > 1.0 - 1e-9 && (point[axis] - at).abs() < 1e-6,
                _ => false,
            })
            .map(|(f, _)| json!({"body": body, "face": f.name}))
            .collect()
    }

    /// One study case: an imported part, how it is held and loaded, the mesh size and the points
    /// probed away from its small features.
    struct Case {
        name: &'static str,
        step: Vec<u8>,
        fixed: (usize, f64),
        loaded: (usize, f64),
        force: [f64; 3],
        size: f64,
        probes: Vec<[f64; 3]>,
    }

    /// Mesh (tet10) and solve `s`'s one body as `case` says; the element count, the worst scaled
    /// Jacobian, mesh and solve seconds, and per probe the displacement magnitude (mm) and von
    /// Mises (MPa).
    fn mesh_and_solve(s: &mut Session, case: &Case) -> (u64, f64, f64, f64, Vec<(f64, f64)>) {
        let body = s.design.as_ref().unwrap().bodies[0].name.clone();
        let t = std::time::Instant::now();
        let m = s.execute("mesh.tet.generate", &json!({"body": body, "size": case.size, "order": "quadratic"})).unwrap();
        let mesh_s = t.elapsed().as_secs_f64();
        let elements = m["elements"].as_u64().unwrap_or(0);
        let q = s.execute("mesh.quality", &json!({})).unwrap();
        let worst = q["metrics"]["scaled_jacobian"]["min"].as_f64().unwrap_or(f64::NAN);
        let fixed = faces_on(s, &body, case.fixed.0, case.fixed.1);
        let loaded = faces_on(s, &body, case.loaded.0, case.loaded.1);
        assert!(!fixed.is_empty() && !loaded.is_empty(), "{}: support or load faces not found", case.name);
        for c in [
            json!({"command": "model.units", "params": {"system": "mm-t-s-N-MPa"}}),
            json!({"command": "model.set.create", "params": {"name": "all", "geometry": [{"body": body}]}}),
            json!({"command": "model.set.create", "params": {"name": "fixed", "geometry": fixed}}),
            json!({"command": "model.set.create", "params": {"name": "loaded", "geometry": loaded}}),
            json!({"command": "model.material.create", "params": {"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}}}),
            json!({"command": "model.section.create", "params": {"name": "Solid", "set": "all", "material": "Steel", "kind": {"type": "solid"}}}),
            json!({"command": "model.boundary_condition.create", "params": {"name": "Fix", "type": "fixed", "target": {"set": "fixed"}}}),
            json!({"command": "model.load.create", "params": {"name": "Pull", "type": "force", "target": {"set": "loaded"}, "vector": case.force}}),
            json!({"command": "model.step.create", "params": {"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": ["Fix"], "loads": ["Pull"]}}),
        ] {
            s.execute(c["command"].as_str().unwrap(), &c["params"]).unwrap();
        }
        let t = std::time::Instant::now();
        s.execute("solve.static", &json!({})).unwrap();
        let solve_s = t.elapsed().as_secs_f64();
        if let Ok(dir) = std::env::var("FC_STUDY_DIR") {
            s.execute("results.contour", &json!({"step": "Load", "field": "von_mises"})).unwrap();
            let file = format!("{dir}/{}-{}.png", case.name.replace(' ', "-"), s.model.face_merges().len());
            s.execute("view.image.save", &json!({"path": file, "size": [1200, 800], "camera": {"yaw": -60, "pitch": 25, "fit": true}})).unwrap();
        }
        let p = s.execute("solve.probe", &json!({"step": "Load", "at": case.probes})).unwrap();
        let at = p["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| {
                let d: Vec<f64> = (0..3).map(|k| n["displacement"][k].as_f64().unwrap()).collect();
                ((d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt(), n["von_mises"].as_f64().unwrap_or(f64::NAN))
            })
            .collect();
        (elements, worst, mesh_s, solve_s, at)
    }

    /// Imported STEP parts meshed and solved as they are and after geometry.check, recognise,
    /// the take-outs of what it proposes, edge collapse and same-surface merges (#1903): the
    /// table of mesh size, worst element, times and the results at points away from the small
    /// features, which change by little (Saint-Venant).
    #[test]
    #[ignore = "heavy: cargo xtask test --heavy (monthly heavy run)"]
    fn simplifying_imported_parts_keeps_the_results_away_from_their_features() {
        let export = |s: &mut Session| {
            let dir = crate::tests::TempDir::new();
            let path = dir.path().join("part.step");
            s.execute("geometry.export.step", &json!({"path": path.to_str().unwrap()})).unwrap();
            std::fs::read(&path).unwrap()
        };
        let (_d1, mut bracket) = super::super::datum::tests::scripted(json!([
            {"command": "sketch.create", "params": {"plane": "XY", "name": "Profile"}},
            {"command": "sketch.line", "params": {"points": [[0, 0], [60, 0], [60, 8], [8, 8], [8, 50], [0, 50]], "closed": true}},
            {"command": "sketch.finish", "params": {}},
            {"command": "solid.extrude", "params": {"distance": 40, "body_name": "Bracket"}},
            {"command": "solid.fillet", "params": {"edges": [[8, 8, 20]], "radius": 1.5}},
            {"command": "solid.chamfer", "params": {"edges": [[30, 0, 40]], "distance": 1}},
            {"command": "solid.hole", "params": {"position": [40, 8, 20], "diameter": 8}},
            {"command": "solid.hole", "params": {"position": [8, 32, 20], "diameter": 8}}
        ]));
        let plate = fieldcraft_geometry::sample::Plate { width: 100.0, depth: 40.0, thickness: 2.0, hole_diameter: 10.0, hole_halves: true };
        let (_d2, path) = crate::tests::design_file(&fieldcraft_geometry::sample::plate_design(&plate).unwrap());
        let mut plate_s = Session::default();
        plate_s.execute("geometry.open", &json!({"path": path})).unwrap();
        let cases = [
            Case {
                name: "bracket",
                step: export(&mut bracket),
                fixed: (1, 50.0),
                loaded: (0, 60.0),
                force: [0.0, -200.0, 0.0],
                size: 3.0,
                probes: vec![[25.0, 0.0, 20.0], [0.0, 25.0, 20.0], [60.0, 0.0, 20.0]],
            },
            Case {
                name: "split-hole plate",
                step: export(&mut plate_s),
                fixed: (0, 0.0),
                loaded: (0, 100.0),
                force: [0.0, 0.0, -20.0],
                size: 6.0,
                probes: vec![[60.0, 20.0, 2.0], [100.0, 20.0, 1.0], [40.0, 0.0, 1.0]],
            },
        ];
        for case in &cases {
            let open = |case: &Case| {
                let dir = crate::tests::TempDir::new();
                let path = dir.path().join("part.step");
                std::fs::write(&path, &case.step).unwrap();
                let mut s = Session::default();
                s.execute("geometry.open", &json!({"path": path.to_str().unwrap()})).unwrap();
                (dir, s)
            };
            let (_a, mut raw) = open(case);
            let faces_raw = raw.design.as_ref().unwrap().bodies[0].faces().len();
            let check = raw.execute("geometry.check", &json!({"size": case.size, "mark": false})).unwrap();
            let before = mesh_and_solve(&mut raw, case);

            let (_b, mut s) = open(case);
            let body = s.design.as_ref().unwrap().bodies[0].name.clone();
            let t = std::time::Instant::now();
            let r = s
                .execute("geometry.defeature.recognise", &json!({"body": body, "below": {"fillet_radius": 2, "chamfer": 2, "hole_diameter": 0}}))
                .unwrap();
            let mut taken = Vec::new();
            for x in r["recognised"].as_array().unwrap().iter().filter(|x| x["proposed"] == true && !x["take_out"].is_null()) {
                let face = x["face"].as_str().unwrap().to_string();
                // The face may be gone with an earlier take-out.
                if s.execute("geometry.face.absorb", &x["take_out"]["params"]).is_ok() {
                    taken.push(x["category"].as_str().unwrap().to_string());
                } else {
                    eprintln!("{}: could not take out {face}", case.name);
                }
            }
            s.execute("geometry.check", &json!({"size": case.size})).unwrap();
            let collapsed =
                s.execute("geometry.edge.collapse", &json!({"from_check": true})).map(|r| r["collapsed"].as_array().map_or(0, Vec::len)).unwrap_or(0);
            let merged = s
                .execute("geometry.faces.merge.same_surface", &json!({"body": body}))
                .map(|r| r["merged"].as_array().map_or(0, Vec::len))
                .unwrap_or(0);
            let prep_s = t.elapsed().as_secs_f64();
            let faces_after = s.design.as_ref().unwrap().bodies[0].faces().len();
            let after = mesh_and_solve(&mut s, case);

            eprintln!("\n## {}", case.name);
            eprintln!("check at {} mm: {}", case.size, check["summary"]);
            eprintln!("recognised: {}", r["summary"]);
            eprintln!("taken out: {taken:?}; edges collapsed: {collapsed}; same-surface merges: {merged}; prep {prep_s:.2} s");
            eprintln!("| | faces | tet10 | worst SJ | mesh s | solve s |");
            eprintln!("|---|---|---|---|---|---|");
            eprintln!("| as imported | {faces_raw} | {} | {:.3} | {:.2} | {:.2} |", before.0, before.1, before.2, before.3);
            eprintln!("| simplified | {faces_after} | {} | {:.3} | {:.2} | {:.2} |", after.0, after.1, after.2, after.3);
            eprintln!("| probe | |u| as imported | |u| simplified | change | von Mises as imported | simplified | change |");
            eprintln!("|---|---|---|---|---|---|---|");
            for (k, ((u0, s0), (u1, s1))) in before.4.iter().zip(&after.4).enumerate() {
                eprintln!(
                    "| {:?} | {u0:.5} | {u1:.5} | {:+.2} % | {s0:.2} | {s1:.2} | {:+.2} % |",
                    case.probes[k],
                    100.0 * (u1 - u0) / u0,
                    100.0 * (s1 - s0) / s0
                );
            }
        }
    }

    /// Simplification round of 29 Dec: four realistic imported parts, from STEP to a tet10 mesh,
    /// through check, recognise and the take-outs; what is found, what can be taken out, what it
    /// costs and how the mesh changes.
    #[test]
    #[ignore = "fork-only simplification round"]
    fn simplification_round() {
        let parts: Vec<(&str, serde_json::Value, f64)> = vec![
            (
                "cast-housing",
                json!([
                    {"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 120, "width": 80, "height": 50, "body_name": "Housing"}},
                    {"command": "solid.fillet", "params": {"edges": [[0, 0, 25], [120, 0, 25], [120, 80, 25], [0, 80, 25]], "radius": 6}},
                    {"command": "solid.fillet", "params": {"edges": [[60, 0, 0], [60, 80, 0], [0, 40, 0], [120, 40, 0]], "radius": 2}},
                    {"command": "solid.shell", "params": {"faces": [[60, 40, 50]], "thickness": 5, "body": "Housing"}},
                    {"command": "solid.cylinder", "params": {"base": [20, 20, 5], "radius": 6, "height": 15, "operation": "join", "targets": ["Housing"]}},
                    {"command": "solid.cylinder", "params": {"base": [100, 60, 5], "radius": 6, "height": 15, "operation": "join", "targets": ["Housing"]}},
                    {"command": "solid.hole", "params": {"position": [20, 20, 20], "diameter": 5}},
                    {"command": "solid.hole", "params": {"position": [100, 60, 20], "diameter": 5}}
                ]),
                5.0,
            ),
            (
                "engraved-plate",
                json!([
                    {"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 100, "width": 60, "height": 8, "body_name": "Plate"}},
                    {"command": "solid.box", "params": {"corner": [10, 10, 7.5], "length": 2, "width": 12, "height": 1, "operation": "cut", "targets": ["Plate"]}},
                    {"command": "solid.box", "params": {"corner": [14, 10, 7.5], "length": 6, "width": 2, "height": 1, "operation": "cut", "targets": ["Plate"]}},
                    {"command": "solid.box", "params": {"corner": [14, 20, 7.5], "length": 6, "width": 2, "height": 1, "operation": "cut", "targets": ["Plate"]}},
                    {"command": "solid.cylinder", "params": {"base": [30, 16, 7.5], "radius": 4, "height": 1, "operation": "cut", "targets": ["Plate"]}},
                    {"command": "solid.box", "params": {"corner": [40, 10, 7.5], "length": 1.5, "width": 12, "height": 1, "operation": "cut", "targets": ["Plate"]}}
                ]),
                4.0,
            ),
            (
                "bracket-threaded-holes",
                json!([
                    {"command": "sketch.create", "params": {"plane": "XY", "name": "Profile"}},
                    {"command": "sketch.line", "params": {"points": [[0, 0], [60, 0], [60, 10], [10, 10], [10, 50], [0, 50]], "closed": true}},
                    {"command": "sketch.finish", "params": {}},
                    {"command": "solid.extrude", "params": {"distance": 40, "body_name": "Bracket"}},
                    {"command": "solid.cylinder", "params": {"base": [40, -1, 20], "radius": 4, "height": 12, "axis": "Y", "operation": "cut", "targets": ["Bracket"]}},
                    {"command": "solid.cylinder", "params": {"base": [40, 2, 20], "radius": 4.6, "height": 0.6, "axis": "Y", "operation": "cut", "targets": ["Bracket"]}},
                    {"command": "solid.cylinder", "params": {"base": [40, 4, 20], "radius": 4.6, "height": 0.6, "axis": "Y", "operation": "cut", "targets": ["Bracket"]}},
                    {"command": "solid.cylinder", "params": {"base": [40, 6, 20], "radius": 4.6, "height": 0.6, "axis": "Y", "operation": "cut", "targets": ["Bracket"]}},
                    {"command": "solid.chamfer", "params": {"edges": [[44, 10, 20]], "distance": 0.5}}
                ]),
                3.0,
            ),
            (
                "slivers-and-steps",
                json!([
                    {"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 60, "width": 40, "height": 20, "body_name": "Block"}},
                    {"command": "solid.box", "params": {"corner": [30, 0, 0], "length": 30, "width": 40, "height": 20.05, "body_name": "Pad"}},
                    {"command": "solid.combine", "params": {"target": "Block", "tools": ["Pad"], "operation": "join"}},
                    {"command": "solid.chamfer", "params": {"edges": [[15, 0, 20]], "distance": 0.2}},
                    {"command": "solid.fillet", "params": {"edges": [[0, 20, 20]], "radius": 0.3}}
                ]),
                3.0,
            ),
        ];
        let only = std::env::var("FC_PART").ok();
        for (name, script, size) in parts {
            if only.as_deref().is_some_and(|o| o != name) {
                continue;
            }
            eprintln!("\n### {name}");
            let (_d, mut native) = super::super::datum::tests::scripted(script);
            let dir = crate::tests::TempDir::new();
            let path = dir.path().join("part.step");
            native.execute("geometry.export.step", &json!({"path": path.to_str().unwrap()})).unwrap();
            let open = || {
                let mut s = Session::default();
                s.execute("geometry.open", &json!({"path": path.to_str().unwrap()})).unwrap();
                s
            };
            let no_mesh = std::env::var("FC_NO_MESH").is_ok();
            let tet = |s: &mut Session| -> String {
                if no_mesh {
                    return "not meshed".into();
                }
                let body = s.design.as_ref().unwrap().bodies[0].name.clone();
                let t = std::time::Instant::now();
                match s.execute("mesh.tet.generate", &json!({"body": body, "size": size, "order": "quadratic"})) {
                    Ok(m) => {
                        let q = s.execute("mesh.quality", &json!({})).unwrap();
                        format!(
                            "{} tet10, SJ min {:.3}, vol {:.1} ({:.1} s)",
                            m["elements"],
                            q["metrics"]["scaled_jacobian"]["min"].as_f64().unwrap_or(f64::NAN),
                            q["volume"].as_f64().unwrap_or(f64::NAN) * 1e9,
                            t.elapsed().as_secs_f64()
                        )
                    }
                    Err(e) => format!("REFUSED {}", e.to_string().chars().take(200).collect::<String>()),
                }
            };
            let hex = |s: &mut Session| -> String {
                if no_mesh {
                    return "not meshed".into();
                }
                match s.execute("mesh.cells", &json!({"default": "auto", "size": size})) {
                    Ok(m) => format!("{} el, {}", m["elements"], m["cells"][0]["method"]),
                    Err(e) => format!("REFUSED {}", e.to_string().chars().take(150).collect::<String>()),
                }
            };
            let mut raw = open();
            let body = raw.design.as_ref().unwrap().bodies[0].name.clone();
            let faces = raw.design.as_ref().unwrap().bodies[0].faces().len();
            let check = raw.execute("geometry.check", &json!({"size": size, "mark": false})).unwrap();
            let mut kinds: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
            for f in check["findings"].as_array().into_iter().flatten() {
                *kinds.entry(f["kind"].as_str().unwrap_or("?").to_string()).or_default() += 1;
            }
            eprintln!("imported: {faces} faces; check: {kinds:?}");
            eprintln!("as imported: {} | auto: {}", tet(&mut raw), hex(&mut open()));
            let mut s = open();
            let r = s
                .execute("geometry.defeature.recognise", &json!({"body": body, "below": {"fillet_radius": 2.5, "chamfer": 2, "hole_diameter": 6}}))
                .unwrap();
            let mut cats: std::collections::BTreeMap<String, (usize, usize)> = std::collections::BTreeMap::new();
            for x in r["recognised"].as_array().into_iter().flatten() {
                let e = cats.entry(x["category"].as_str().unwrap_or("?").to_string()).or_default();
                e.0 += 1;
                e.1 += usize::from(x["proposed"] == true);
            }
            eprintln!("recognised (found, proposed): {cats:?}; summary {}", r["summary"]);
            let (mut taken, mut failed, mut no_take_out) = (0, 0, Vec::new());
            for x in r["recognised"].as_array().into_iter().flatten().filter(|x| x["proposed"] == true) {
                if x["take_out"].is_null() {
                    no_take_out.push(format!("{} {}: {}", x["category"], x["face"], x["reason"].as_str().unwrap_or("")));
                    continue;
                }
                if s.execute("geometry.face.absorb", &x["take_out"]["params"]).is_ok() {
                    taken += 1;
                } else {
                    failed += 1;
                }
            }
            eprintln!("take-outs: {taken} taken, {failed} failed; without one: {no_take_out:?}");
            let _ = s.execute("geometry.check", &json!({"size": size, "mark": true}));
            let absorb = s.execute("geometry.face.absorb", &json!({"from_check": true}));
            eprintln!(
                "face.absorb from check: {}",
                absorb.as_ref().map_or_else(
                    |e| format!("ERR {}", e.to_string().chars().take(400).collect::<String>()),
                    |r| r.to_string().chars().take(400).collect()
                )
            );
            let _ = s.execute("geometry.check", &json!({"size": size, "mark": true}));
            let collapse = s.execute("geometry.edge.collapse", &json!({"from_check": true}));
            eprintln!("edge.collapse: {}", collapse.as_ref().map_or_else(|e| format!("ERR {e}"), |r| r.to_string().chars().take(600).collect()));
            let collapsed = collapse.map(|r| r["collapsed"].as_array().map_or(0, Vec::len)).unwrap_or(0);
            let merge = s.execute("geometry.faces.merge.same_surface", &json!({"body": body}));
            eprintln!("merge.same_surface: {}", merge.as_ref().map_or_else(|e| format!("ERR {e}"), |r| r.to_string().chars().take(600).collect()));
            let merged = merge.map(|r| r["merged"].as_array().map_or(0, Vec::len)).unwrap_or(0);
            let left = s.execute("geometry.check", &json!({"size": size, "mark": false})).unwrap();
            let mut kinds: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
            for f in left["findings"].as_array().into_iter().flatten() {
                *kinds.entry(f["kind"].as_str().unwrap_or("?").to_string()).or_default() += 1;
            }
            eprintln!("edges collapsed {collapsed}, same-surface merges {merged}; check after: {kinds:?}");
            eprintln!("simplified: {} | auto: {}", tet(&mut s), hex(&mut s));
            // The B-rep route, one command: the details at the size and the proposed features
            // (a round chain whole) taken off with Delete Face, detail by detail.
            let pics = std::env::var("FC_PICS").ok();
            let picture = |s: &mut Session, tag: &str| {
                if let Some(dir) = &pics {
                    let path = format!("{dir}/{name}-{tag}.png");
                    let _ = s.execute("view.image.save", &json!({"path": path, "size": [1200, 800], "camera": {"yaw": -60, "pitch": 30}}));
                }
            };
            let mut d = open();
            let _ = d.execute("geometry.check", &json!({"size": size, "mark": true}));
            picture(&mut d, "1-imported-check");
            let found = d.execute("geometry.defeature.details", &json!({"body": body, "size": size})).unwrap();
            eprintln!("details: {}", found["summary"]);
            if !no_mesh && pics.is_some() {
                let _ = d.execute("mesh.tet.generate", &json!({"body": body, "size": size, "order": "quadratic"}));
                picture(&mut d, "2-imported-mesh");
            }
            let mut d = open();
            let t = std::time::Instant::now();
            let r = d
                .execute(
                    "geometry.defeature.remove",
                    &json!({"body": body, "size": size, "details": true, "recognised": true, "below": {"fillet_radius": 2.5, "chamfer": 2, "hole_diameter": 6}}),
                )
                .unwrap();
            let groups = |k: &str| r[k].as_array().map_or(0, Vec::len);
            eprintln!(
                "remove ({:.1} s): {} groups removed, {} refused; volume {:.1} -> {:.1} mm³ ({:+.3} %); faces {} -> {}",
                t.elapsed().as_secs_f64(),
                groups("removed"),
                groups("refused"),
                r["volume"]["before"].as_f64().unwrap_or(f64::NAN),
                r["volume"]["after"].as_f64().unwrap_or(f64::NAN),
                r["volume"]["change_percent"].as_f64().unwrap_or(f64::NAN),
                r["faces"]["before"],
                r["faces"]["after"]
            );
            for x in r["removed"].as_array().into_iter().flatten() {
                eprintln!(
                    "  removed {} ({} faces): {:+.2} mm³",
                    x["category"],
                    x["faces"].as_array().map_or(0, Vec::len),
                    x["volume"].as_f64().unwrap_or(f64::NAN)
                );
            }
            for x in r["refused"].as_array().into_iter().flatten() {
                eprintln!(
                    "  refused {} {} (alone: {}): {}",
                    x["category"],
                    x["faces"],
                    x["alone"],
                    x["reason"].as_str().unwrap_or("").chars().take(220).collect::<String>()
                );
            }
            let left = d.execute("geometry.check", &json!({"size": size, "mark": true})).map(|c| c["summary"].clone()).unwrap_or_default();
            eprintln!("check after: {left}");
            picture(&mut d, "3-removed-check");
            let meshed = tet(&mut d);
            picture(&mut d, "4-removed-mesh");
            eprintln!("B-rep simplified: {meshed} | auto: {}", hex(&mut d));
        }
    }
}
