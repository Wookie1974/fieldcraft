//! Shell sections from a midsurface in one step (`model.section.midsurface`), and whether a part
//! just opened is thin-walled enough that a midsurface is worth suggesting ([`thin_walled`]).
//!
//! Both read what `geometry.midsurface` and its proposal already measure
//! ([`fieldcraft_geometry::midsurface`]): each wall's thickness, thinnest, thickest and draft, and
//! each wall's span over its thickness. Nothing here changes how a midsurface is built.
//!
//! A wall is taken as thin, for the suggestion, when its span is at least [`THIN_ASPECT`] times its
//! thickness: the range where plate theory's thin-plate assumptions hold (Ventsel & Krauthammer,
//! *Thin Plates and Shells*, Marcel Dekker 2001, §1.1: thin plates have a span-to-thickness ratio
//! from about 8–10 up; below that, transverse shear and thickness stresses matter and the plate is
//! thick). The upper end of that boundary is taken, so a suggestion is made only where shells
//! clearly fit.

use fieldcraft_geometry::midsurface::Sheet;
use fieldcraft_model::units::Quantity;
use serde_json::{Value, json};

use crate::requirement::Requirement;
use crate::{CommandKind, CommandSpec, EngineError, Result, Session};

pub const SECTIONS: CommandSpec = CommandSpec {
    id: "model.section.midsurface",
    label: "Midsurface Sections",
    params: r#"{"midsurface"?: "Mid" (default: the model's only midsurface), "material"?: "Steel" (default: the model's only material)} — one set and one shell section for each wall thickness the midsurface measured, named after the midsurface and the thickness (`Mid_t4mm`), the thickness the measured one. A drafted (tapered) wall takes its mean thickness and is named in `warnings` with its thinnest and thickest. A wall whose thickness varies without a draft is not guessed: its faces get a set of their own (`Mid_unsure_1`) and no section, named in `unsure` and `warnings`. Replies `sections` ([{name, set, thickness, walls, faces}]), `unsure` ([{set, thinnest, thickest, walls}]) and `warnings`. Replaces the sets and sections of those names. One undo step"#,
    form: Some(super::forms::SHELL_SECTIONS),
    kind: CommandKind::Model,
    requires: &[Requirement::Midsurface, Requirement::Material],
    run: sections,
};

/// Span over thickness from which a wall counts as thin for the suggestion (Ventsel &
/// Krauthammer 2001, §1.1; see the module docs).
pub const THIN_ASPECT: f64 = 10.0;
/// Two thicknesses are the same within this fraction (as `geometry.midsurface`'s own grouping).
const SAME_THICKNESS: f64 = 1e-6; // unit-factors: relative to the thickness
/// Bodies looked at for the suggestion: opening an assembly suggests nothing.
const MAX_BODIES: usize = 4;
/// Faces a warning names before "and n more".
const MAX_NAMED: usize = 8;
/// Significant digits of a thickness in a name or a summary: what a drawing gives.
const NAME_DIGITS: f64 = 3.0;

fn one_of(what: &str, given: Option<String>, names: Vec<&str>, missing: &str) -> Result<String> {
    match given {
        Some(n) if names.contains(&n.as_str()) => Ok(n),
        Some(n) => {
            Err(EngineError::Params(format!("no {what} `{n}` (there are: {})", if names.is_empty() { "none".into() } else { names.join(", ") })))
        }
        None => match names.as_slice() {
            [one] => Ok((*one).to_string()),
            [] => Err(EngineError::Params(missing.to_string())),
            _ => Err(EngineError::Params(format!("the model has {} {what}s ({}): name the one to use", names.len(), names.join(", ")))),
        },
    }
}

/// A thickness (mm) as a message shows it, in the display units: `4 mm`.
fn thickness_name(s: &Session, mm: f64) -> String {
    crate::units::shown_length(s, mm)
}

/// A thickness (mm) to [`NAME_DIGITS`] significant digits in the display units, as a summary
/// says it: `4 mm` for a drafted wall's mean of 3.99993 mm.
fn thickness_short(s: &Session, mm: f64) -> String {
    let shown = crate::units::geometry().to_si(Quantity::Length, mm).and_then(|si| s.units().express(Quantity::Length, si));
    match shown {
        Ok(v) if v.is_finite() && v > 0.0 => {
            let step = libm::pow(10.0, libm::floor(libm::log10(v)) - (NAME_DIGITS - 1.0));
            format!("{} {}", fieldcraft_model::units::format_number(libm::round(v / step) * step), s.units().symbol(Quantity::Length))
        }
        _ => thickness_name(s, mm),
    }
}

/// A thickness (mm) as a set or section name may hold it: `4mm`, `2_5mm` (names take letters,
/// digits, `_` and `-`).
fn thickness_tag(s: &Session, mm: f64) -> String {
    thickness_short(s, mm)
        .chars()
        .filter_map(|c| match c {
            '.' | ',' => Some('_'),
            c if c.is_ascii_alphanumeric() || c == '-' => Some(c),
            _ => None,
        })
        .collect()
}

fn sections(s: &mut Session, p: &Value) -> Result<Value> {
    let mids: Vec<&str> = s.model.midsurfaces().iter().map(|m| m.name.as_str()).collect();
    let name = one_of("midsurface", super::opt(p, "midsurface")?, mids, "the model has no midsurface: Midsurface makes one")?;
    let materials: Vec<&str> = s.model.materials().keys().map(String::as_str).collect();
    let material = one_of("material", super::opt(p, "material")?, materials, "the model has no material: make one first")?;
    let m = s.model.midsurfaces().iter().find(|m| m.name == name).ok_or_else(|| EngineError::Params(format!("no midsurface `{name}`")))?;
    let made = format!("{}/{name}", m.body);
    let design = s.design.as_deref().ok_or_else(|| EngineError::Params("no design is open".into()))?;
    let report = design
        .midsurfaces()
        .iter()
        .find(|r| r.body == made)
        .ok_or_else(|| EngineError::Params(format!("midsurface `{name}` is not built: the design's errors say why")))?
        .clone();
    // Each sheet: sure (one thickness, or drafted with its mean) or unsure (varying, no draft).
    let mut sure: Vec<(f64, Vec<&Sheet>, bool)> = Vec::new();
    let mut unsure: Vec<&Sheet> = Vec::new();
    let mut sorted: Vec<&Sheet> = report.sheets.iter().collect();
    sorted.sort_by(|a, b| a.thickness.total_cmp(&b.thickness));
    let mut warnings = Vec::new();
    for sheet in sorted {
        let spread = sheet.thickest - sheet.thinnest;
        let varies = !(spread <= SAME_THICKNESS * sheet.thickness);
        if varies && !(sheet.draft > 0.0) {
            unsure.push(sheet);
            continue;
        }
        if varies {
            let [a, b] = &sheet.wall;
            warnings.push(format!(
                "the wall between `{a}` and `{b}` tapers from {} to {} ({:.3}° draft): its section takes the mean, {}; model it with sections of their own where the thickness matters",
                thickness_name(s, sheet.thinnest),
                thickness_name(s, sheet.thickest),
                sheet.draft,
                thickness_name(s, sheet.thickness)
            ));
        }
        match sure.last_mut() {
            Some((t, group, false)) if !varies && sheet.thickness - *t <= SAME_THICKNESS * *t => group.push(sheet),
            _ => sure.push((sheet.thickness, vec![sheet], varies)),
        }
    }
    let to_si = |mm: f64| crate::units::geometry().to_si(Quantity::Length, mm).map_err(|e| EngineError::Params(e.to_string()));
    let faces_of =
        |group: &[&Sheet]| -> Vec<Value> { group.iter().flat_map(|sh| sh.faces.iter()).map(|f| json!({"body": report.body, "face": f})).collect() };
    let walls_of = |group: &[&Sheet]| -> Vec<Value> { group.iter().map(|sh| json!(sh.wall)).collect() };
    let set_create = crate::find_command("model.set.create").ok_or_else(|| EngineError::Params("no model.set.create".into()))?;
    let section_create = crate::find_command("model.section.create").ok_or_else(|| EngineError::Params("no model.section.create".into()))?;
    let mut made_sections = Vec::new();
    let mut used = std::collections::BTreeSet::new();
    for (thickness, group, tapered) in &sure {
        let stem = format!("{name}_t{}{}", thickness_tag(s, *thickness), if *tapered { "_tapered" } else { "" });
        let mut label = stem.clone();
        // Two drafted walls whose means show alike keep apart.
        let mut k = 2;
        while used.contains(&label) {
            label = format!("{stem}_{k}");
            k += 1;
        }
        used.insert(label.clone());
        let faces = faces_of(group);
        // A run before made these: replaced, not doubled.
        if s.model.sections().contains_key(&label) {
            s.model.remove_section(&label)?;
        }
        if s.model.sets().contains_key(&label) {
            s.model.remove_set(&label)?;
        }
        (set_create.run)(s, &json!({"name": label, "geometry": faces}))?;
        (section_create.run)(
            s,
            &json!({"name": label, "set": label, "material": material, "kind": {"type": "shell", "thickness": to_si(*thickness)?}}),
        )?;
        made_sections.push(
            json!({"name": label, "set": label, "thickness": to_si(*thickness)?, "tapered": tapered, "walls": walls_of(group), "faces": faces.len()}),
        );
    }
    let mut made_unsure = Vec::new();
    for (i, sheet) in unsure.iter().enumerate() {
        let label = format!("{name}_unsure_{}", i + 1);
        let group = [*sheet];
        if s.model.sets().contains_key(&label) {
            s.model.remove_set(&label)?;
        }
        (set_create.run)(s, &json!({"name": label, "geometry": faces_of(&group)}))?;
        let [a, b] = &sheet.wall;
        warnings.push(format!(
            "the wall between `{a}` and `{b}` is {} to {} thick with no draft to take a mean over: set `{label}` holds its faces and has no section; give it one with the thickness that stands for it",
            thickness_name(s, sheet.thinnest),
            thickness_name(s, sheet.thickest)
        ));
        made_unsure.push(json!({"set": label, "thinnest": to_si(sheet.thinnest)?, "thickest": to_si(sheet.thickest)?, "walls": [sheet.wall]}));
    }
    // Faces of the solid no surface stands for: no shell, so no section, carries them.
    if !report.uncovered.is_empty() {
        let faces: Vec<&str> = report.uncovered.iter().take(MAX_NAMED).map(|u| u.face.as_str()).collect();
        let more = report.uncovered.len().saturating_sub(faces.len());
        warnings.push(format!(
            "{} of `{}` {} in no surface ({}{}): the shells, and these sections, leave that part of the solid out",
            if report.uncovered.len() == 1 { "1 face".to_string() } else { format!("{} faces", report.uncovered.len()) },
            report.source,
            if report.uncovered.len() == 1 { "is" } else { "are" },
            faces.join(", "),
            if more > 0 { format!(" and {more} more") } else { String::new() }
        ));
    }
    Ok(json!({"midsurface": name, "material": material, "sections": made_sections, "unsure": made_unsure, "warnings": warnings}))
}

/// A body that is mostly thin walls, so a midsurface (and shells) would suit it: its name, its
/// walls' thickness range (mm) and the share of its surface they cover.
#[derive(Clone, Debug, PartialEq)]
pub struct ThinPart {
    pub body: String,
    pub thinnest: f64,
    pub thickest: f64,
    pub share: f64,
    pub aspect: f64,
}

/// The body of the open design that is thin-walled: at most [`MAX_BODIES`] solids, none of them
/// a midsurface already, and at least half of the body's surface on the two faces of clear walls
/// whose span is at least [`THIN_ASPECT`] times their thickness. Every solid of the design must
/// be thin: one chunky part among them (a base plate under posts) makes it a solid model, where
/// shells for one part are an expert's choice, not the next step. `None` for chunky parts,
/// assemblies and surface designs.
pub fn thin_walled(s: &Session) -> Option<ThinPart> {
    let design = s.design.as_deref()?;
    if design.bodies.is_empty() || design.bodies.len() > MAX_BODIES || !s.model.midsurfaces().is_empty() {
        return None;
    }
    let mut best: Option<ThinPart> = None;
    for body in &design.bodies {
        if !super::hex::has_volume(body) {
            continue;
        }
        let Ok(measure) = body.measure() else { return None };
        let area = measure.area;
        // Cheap first: walls covering most of the surface make the mean thickness (twice the
        // volume over the area) about theirs, so a part whose mean thickness is not
        // THIN_ASPECT times below its size has none to look for.
        let Ok(size) = body.size() else { return None };
        if !(2.0 * measure.volume.abs() / area * THIN_ASPECT <= size) {
            return None;
        }
        // No wall thicker than a tenth of the body's size can be THIN_ASPECT times wider than
        // thick, so the search stops there.
        let Ok(found) = design.walls(&body.name, Some(size / THIN_ASPECT)) else { return None };
        let thin: Vec<_> = found.walls.iter().filter(|w| w.clear && w.aspect >= THIN_ASPECT).collect();
        let covered: f64 = thin.iter().map(|w| 2.0 * w.area).sum();
        let share = if area > 0.0 { covered / area } else { 0.0 };
        // Half or more: most of the part is walls a shell stands for.
        if thin.is_empty() || !(share >= 0.5) {
            return None;
        }
        let thinnest = thin.iter().map(|w| w.thickness).fold(f64::INFINITY, f64::min);
        let thickest = thin.iter().map(|w| w.thickness).fold(0.0, f64::max);
        let aspect = thin.iter().map(|w| w.aspect).fold(f64::INFINITY, f64::min);
        let part = ThinPart { body: body.name.clone(), thinnest, thickest, share: share.min(1.0), aspect };
        if best.as_ref().is_none_or(|b| part.share > b.share) {
            best = Some(part);
        }
    }
    best
}

/// The suggestion's one sentence, in the display units.
pub fn thin_reason(s: &Session, t: &ThinPart) -> String {
    let (thin, thick) = (thickness_short(s, t.thinnest), thickness_short(s, t.thickest));
    let range = if thin == thick { thin } else { format!("{thin} to {thick}") };
    format!(
        "{} is mostly thin walls ({range}, each at least {}× wider than thick): Midsurface turns them into shells, far fewer elements than a solid mesh",
        t.body,
        libm::floor(t.aspect)
    )
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::datum::tests::scripted;

    fn ribbed_panel() -> serde_json::Value {
        let mut script =
            vec![json!({"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 200, "width": 150, "height": 4, "body_name": "Panel"}})];
        for y in [35.0, 73.5, 112.0] {
            script.push(json!({"command": "solid.box", "params": {"corner": [0.0, y, 4.0], "length": 200, "width": 3, "height": 30, "operation": "join", "targets": ["Panel"]}}));
        }
        serde_json::Value::Array(script)
    }

    /// The ribbed panel: two thicknesses, two sets and sections, every shell element in one, the
    /// shells' volume within the junction overlap of the solid's.
    #[test]
    fn a_ribbed_panel_gets_a_section_per_thickness() {
        let (_dir, mut s) = scripted(ribbed_panel());
        s.execute("model.units", &json!({"system": "mm-t-s-N-MPa"})).unwrap();
        let solid = s.design.as_deref().unwrap().bodies[0].measure().unwrap().volume;
        let thin = super::thin_walled(&s).expect("thin-walled");
        assert_eq!((thin.body.as_str(), thin.thinnest, thin.thickest), ("Panel", 3.0, 4.0), "{thin:?}");
        s.execute("geometry.midsurface", &json!({"name": "Mid", "body": "Panel"})).unwrap();
        assert_eq!(super::thin_walled(&s), None, "no suggestion once there is a midsurface");
        s.execute("mesh.shell", &json!({"size": 6, "kind": "quad4"})).unwrap();
        s.execute("model.material.create", &json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}})).unwrap();
        let r = s.execute("model.section.midsurface", &json!({})).unwrap();
        let names: Vec<&str> = r["sections"].as_array().unwrap().iter().map(|x| x["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["Mid_t3mm", "Mid_t4mm"], "{r}");
        assert_eq!(r["warnings"], json!([]), "{r}");
        assert_eq!(r["unsure"], json!([]), "{r}");
        let (volume, missing) = super::tests_support::shell_volume(&s);
        assert_eq!(missing, 0, "every element has a section");
        // The ribs reach down to the plate's midplane: each overlaps the plate by half the plate's
        // thickness times its own, over its length (3 × 200 × 3 × 2 mm³ = 3600 mm³).
        let overlap = 3.0 * 200.0 * 3.0 * 2.0;
        assert!(((volume * 1e9) - (solid + overlap)).abs() < 1e-6 * solid, "{} vs {} + {overlap}", volume * 1e9, solid);
        // Again: replaced, not doubled.
        s.execute("model.section.midsurface", &json!({"material": "Steel"})).unwrap();
        assert_eq!(s.model.sections().len(), 2);
    }

    /// A thin plate under a chunky post is a solid model: no suggestion for the plate.
    #[test]
    fn a_plate_under_a_post_gets_no_suggestion() {
        let plate = json!({"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 400, "width": 300, "height": 10, "body_name": "Base"}});
        let (_dir, s) = scripted(json!([plate.clone()]));
        assert!(super::thin_walled(&s).is_some(), "the plate alone is thin");
        let post =
            json!({"command": "solid.box", "params": {"corner": [150, 100, 10], "length": 100, "width": 100, "height": 300, "body_name": "Post"}});
        let (_dir, s) = scripted(json!([plate, post]));
        assert_eq!(super::thin_walled(&s), None);
    }

    /// A block is no thin part.
    #[test]
    fn a_block_gets_no_suggestion() {
        let (_dir, s) = scripted(
            json!([{"command": "solid.box", "params": {"corner": [0, 0, 0], "length": 100, "width": 60, "height": 40, "body_name": "Block"}}]),
        );
        assert_eq!(super::thin_walled(&s), None);
    }
}

/// Shared by the tests here and the fork's census.
#[cfg(test)]
pub(crate) mod tests_support {
    use fieldcraft_model::ElementKind;

    /// The shells' volume (m³: area times its section's thickness) and how many shell elements
    /// have no section.
    pub fn shell_volume(s: &crate::Session) -> (f64, usize) {
        let m = &s.model;
        let mut thickness = std::collections::BTreeMap::new();
        for sec in m.sections().values() {
            let fieldcraft_model::SectionKind::Shell { thickness: t, .. } = sec.kind else { continue };
            if let Ok(r) = m.resolve_set(&sec.set) {
                for e in r.elements {
                    thickness.insert(e, t);
                }
            }
        }
        let (mut volume, mut missing) = (0.0, 0);
        for (label, e) in m.elements() {
            if !matches!(e.kind, ElementKind::Quad4 | ElementKind::Tri3) {
                continue;
            }
            let p: Vec<[f64; 3]> = e.nodes.iter().filter_map(|n| m.node(*n).map(|n| n.xyz)).collect();
            let area = match p.as_slice() {
                [a, b, c] => tri(a, b, c),
                [a, b, c, d] => tri(a, b, c) + tri(a, c, d),
                _ => 0.0,
            };
            match thickness.get(label) {
                Some(t) => volume += area * t,
                None => missing += 1,
            }
        }
        (volume, missing)
    }

    fn tri(a: &[f64; 3], b: &[f64; 3], c: &[f64; 3]) -> f64 {
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let x = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        0.5 * (x[0] * x[0] + x[1] * x[1] + x[2] * x[2]).sqrt()
    }
}
