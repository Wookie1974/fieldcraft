//! Colour by section (`view.color` `{"by": "section"}`): each section's elements in a colour of
//! their own, the elements no section covers in the warning colour, and a key naming each
//! section with what it is (`shell 3 mm`), so a section forgotten or assigned to the wrong part
//! shows at a glance. The colours are the palette's body colours, in turn.

use std::collections::BTreeMap;

use fieldcraft_model::SectionKind;
use fieldcraft_model::units::Quantity;
use fieldcraft_render::{DisplayMesh, Rgb, Scene};
use serde::{Deserialize, Serialize};

use crate::Session;
use crate::view::Palette;

/// What the model's element faces are coloured by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorBy {
    /// Their element type (hex, tet, shell…): the default.
    #[default]
    Type,
    /// Their section, the elements without one standing out.
    Section,
}

/// One row of the key.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyRow {
    /// The section's name.
    pub name: String,
    /// What it is, in the display units: `shell 3 mm`, `solid`, `beam`.
    pub what: String,
    pub color: Rgb,
    /// How many elements it covers.
    pub elements: usize,
}

/// The colours of the elements by section, and the key.
#[derive(Clone, Debug, PartialEq)]
pub struct SectionColors {
    pub by_element: BTreeMap<u32, Rgb>,
    pub rows: Vec<KeyRow>,
    /// Elements drawn with a face that no section covers.
    pub missing: usize,
    /// The colour those are drawn in.
    pub missing_color: Rgb,
}

/// What a section is, in the display units of `s`.
fn what(s: &Session, kind: &SectionKind) -> String {
    let length = |m: f64| {
        s.units()
            .express(Quantity::Length, m)
            .map(|v| format!("{} {}", fieldcraft_model::units::format_number(v), s.units().symbol(Quantity::Length)))
            .unwrap_or_default()
    };
    match kind {
        SectionKind::Solid {} => "solid".into(),
        SectionKind::Shell { thickness, .. } => format!("shell {}", length(*thickness)),
        SectionKind::AxisymmetricShell { thickness } => format!("axisymmetric shell {}", length(*thickness)),
        SectionKind::PlaneStress { thickness } => format!("plane stress {}", length(*thickness)),
        SectionKind::PlaneStrain { .. } => "plane strain".into(),
        SectionKind::GeneralizedPlaneStrain { .. } => "generalized plane strain".into(),
        SectionKind::Axisymmetric { .. } => "axisymmetric".into(),
        SectionKind::Beam { .. } => "beam".into(),
        SectionKind::Rod { .. } => "rod".into(),
    }
}

/// The 64-bit FNV-1a hash of `name` (Fowler, Noll and Vo): the same on every platform.
fn fnv1a(name: &str) -> u64 {
    name.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

/// The section colours of the elements `display` draws, in the colours of `p`.
pub fn section_colors(s: &Session, display: &DisplayMesh, p: &Palette) -> SectionColors {
    let m = &s.model;
    let mut by_element = BTreeMap::new();
    let mut rows = Vec::new();
    // Each section keeps its colour when others come or go: the one its name picks (FNV-1a), or
    // the next one not taken yet.
    let mut taken = vec![false; p.bodies.len()];
    for (name, section) in m.sections() {
        let n = p.bodies.len().max(1);
        let picked = (fnv1a(name) % n as u64) as usize;
        let slot = (0..n).map(|k| (picked + k) % n).find(|&k| !taken.get(k).copied().unwrap_or(true)).unwrap_or(picked);
        if let Some(t) = taken.get_mut(slot) {
            *t = true;
        }
        if taken.iter().all(|t| *t) {
            taken.iter_mut().for_each(|t| *t = false);
        }
        let color = p.bodies.get(slot).copied().unwrap_or(p.shell);
        let mut count = 0;
        if let Ok(r) = m.resolve_set(&section.set) {
            for e in r.elements {
                // An element two sections claim keeps the first (the model check names it).
                if let std::collections::btree_map::Entry::Vacant(v) = by_element.entry(e) {
                    v.insert(color);
                    count += 1;
                }
            }
        }
        rows.push(KeyRow { name: name.clone(), what: what(s, &section.kind), color, elements: count });
    }
    let drawn: std::collections::BTreeSet<u32> = display.tris.iter().chain(&display.beam_tris).map(|t| t.element).collect();
    let missing = drawn.iter().filter(|e| !by_element.contains_key(e)).count();
    SectionColors { by_element, rows, missing, missing_color: p.marked }
}

/// Colour the element faces of `scene` (built from `display` as [`crate::view::build`] builds
/// it: the element faces first, less the wireframe bodies', then the beam sections') by
/// `colors`.
pub fn paint(scene: &mut Scene, display: &DisplayMesh, colors: &SectionColors) {
    let faces = display.tris.iter().filter(|d| !d.wire).chain(&display.beam_tris);
    for (t, d) in scene.tris.iter_mut().zip(faces) {
        t.color = colors.by_element.get(&d.element).copied().unwrap_or(colors.missing_color);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::Session;
    use crate::view::Palette;

    /// Two shell sections on two halves of a plate, a third half left without: each section's
    /// elements in its colour, the rest in the warning colour, and the key says what each is.
    #[test]
    fn sections_get_colours_and_the_rest_stands_out() {
        let mut s = Session::default();
        for (label, x, y) in
            [(1, 0.0, 0.0), (2, 0.01, 0.0), (3, 0.02, 0.0), (4, 0.03, 0.0), (5, 0.0, 0.01), (6, 0.01, 0.01), (7, 0.02, 0.01), (8, 0.03, 0.01)]
        {
            s.model.set_node(label, [x, y, 0.0]).unwrap();
        }
        for (label, nodes) in [(1, vec![1, 2, 6, 5]), (2, vec![2, 3, 7, 6]), (3, vec![3, 4, 8, 7])] {
            s.model.set_element(label, fieldcraft_model::ElementKind::Quad4, nodes).unwrap();
        }
        s.run_script(&json!([
            {"command": "model.units", "params": {"system": "mm-t-s-N-MPa"}},
            {"command": "model.material.create", "params": {"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}}},
            {"command": "model.set.create", "params": {"name": "A", "elements": [1]}},
            {"command": "model.set.create", "params": {"name": "B", "elements": [2]}},
            {"command": "model.section.create", "params": {"name": "Thin", "set": "A", "material": "Steel", "kind": {"type": "shell", "thickness": 2}}},
            {"command": "model.section.create", "params": {"name": "Thick", "set": "B", "material": "Steel", "kind": {"type": "shell", "thickness": 5}}},
        ]))
        .unwrap();
        let display = fieldcraft_render::DisplayMesh::from_model(&s.model);
        let p = Palette::LIGHT;
        let c = super::section_colors(&s, &display, &p);
        let rows: Vec<(&str, &str, usize)> = c.rows.iter().map(|r| (r.name.as_str(), r.what.as_str(), r.elements)).collect();
        assert_eq!(rows, [("Thick", "shell 5 mm", 1), ("Thin", "shell 2 mm", 1)]);
        assert_eq!(c.missing, 1);
        assert_ne!(c.by_element[&1], c.by_element[&2]);
        // A section keeps its colour when another goes.
        let mut fewer = Session { model: s.model.clone(), ..Session::default() };
        fewer.model.remove_section("Thin").unwrap();
        let after = super::section_colors(&fewer, &display, &p);
        assert_eq!(after.by_element[&2], c.by_element[&2]);
        let mut scene = crate::view::build(&display, crate::view::Style::Shaded, crate::view::Show::DEFAULT, &p);
        super::paint(&mut scene, &display, &c);
        let colors: std::collections::BTreeSet<_> = scene.tris.iter().map(|t| (t.color.0, t.color.1, t.color.2)).collect();
        assert!(colors.contains(&(p.marked.0, p.marked.1, p.marked.2)) && colors.len() == 3, "{colors:?}");
    }
}
