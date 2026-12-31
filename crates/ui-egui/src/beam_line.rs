//! The open Beam Line form drawn over the scene (fork prototype): the line through its points and,
//! on each span of a beam, the profile's outline as it will stand (an I, its web along the
//! profile height the form asks for), so a beam lying on its side shows before it is made. A span
//! running along the height is drawn in the warning colour, labelled.

use fieldcraft_engine::cmd::member_line::width_for;
use fieldcraft_model::units::{DisplaySystem, Quantity};
use fieldcraft_render::{Aabb3, Rgb, Scene, SceneLabel, SceneLine, Vec3};
use serde_json::Value;

/// The Beam Line command.
pub const COMMAND: &str = "mesh.member.line";

/// What the form says, in SI: its points, the profile height and whether it makes beams.
pub struct Line {
    pub points: Vec<Vec3>,
    pub height: [f64; 3],
    pub beam: bool,
}

/// The form's text read as a [`Line`]: the points it has so far (a row not yet a number is
/// left out).
pub fn read(text: &str, units: &DisplaySystem) -> Option<Line> {
    let v: Value = serde_json::from_str(text).ok()?;
    let si = |x: &Value| x.as_f64().and_then(|x| units.to_si(Quantity::Length, x).ok());
    let points = v
        .get("points")?
        .as_array()?
        .iter()
        .filter_map(|p| match p.as_array()?.as_slice() {
            [x, y, z] => Some(Vec3::new(si(x)?, si(y)?, si(z)?)),
            _ => None,
        })
        .take(fieldcraft_engine::cmd::member_line::MAX_POINTS)
        .collect();
    let height = match v.get("height").and_then(Value::as_array).map(Vec::as_slice) {
        Some([x, y, z]) => [x.as_f64()?, y.as_f64()?, z.as_f64()?],
        _ => [0.0, 0.0, 1.0],
    };
    let beam = v.get("kind").and_then(Value::as_str).is_none_or(|k| k == "beam2");
    Some(Line { points, height, beam })
}

/// Draw `line` into `s`: the line in `color`, the profiles in `color`, a span along the height
/// in `warn` with its label in `ink`. The bounds of what is drawn.
pub fn draw(s: &mut Scene, line: &Line, color: Rgb, warn: Rgb, ink: Rgb) -> Aabb3 {
    let mut bounds = Aabb3::EMPTY;
    line.points.iter().for_each(|p| bounds.add(*p));
    let size = bounds.diagonal();
    for w in line.points.windows(2) {
        let (a, b) = (w[0], w[1]);
        let y = width_for(arr(a), arr(b), line.height);
        let bad = line.beam && y.is_none();
        s.lines.push(SceneLine { a, b, color: if bad { warn } else { color }, width: 3.0 });
        let middle = (a + b) * 0.5;
        if bad {
            s.labels.push(SceneLabel { p: middle, text: "Profile height along the beam: choose another".into(), color: ink });
            continue;
        }
        let (Some(y), true) = (y, line.beam) else { continue };
        let Some(x) = (b - a).normalized() else { continue };
        let y = Vec3::from(y);
        let z = x.cross(y);
        // An I as tall as a twelfth of the line (at most a third of its span), half as wide.
        let h = (size / 12.0).min(a.dist(b) / 3.0);
        for (p, q) in outline(h, 0.5 * h) {
            let at = |(u, v): (f64, f64)| middle + y * u + z * v;
            s.lines.push(SceneLine { a: at(p), b: at(q), color, width: 2.0 });
        }
    }
    if let Some(w) = line.points.windows(2).find(|w| line.beam && width_for(arr(w[0]), arr(w[1]), line.height).is_some()) {
        let x = (w[1] - w[0]).normalized().unwrap_or(Vec3::new(1.0, 0.0, 0.0));
        if let Some(y) = width_for(arr(w[0]), arr(w[1]), line.height) {
            let top = (w[0] + w[1]) * 0.5 + x.cross(Vec3::from(y)) * ((size / 12.0).min(w[0].dist(w[1]) / 3.0) * 0.75);
            s.labels.push(SceneLabel { p: top, text: "Profile height".into(), color: ink });
        }
    }
    bounds
}

fn arr(v: Vec3) -> [f64; 3] {
    [v.x, v.y, v.z]
}

/// An I outline `h` tall and `b` wide around its centre, in (width, height) coordinates, as the
/// edges of its twelve corners: flanges a tenth of the height, the web a tenth of the width.
fn outline(h: f64, b: f64) -> Vec<((f64, f64), (f64, f64))> {
    let (hh, hb, tf, tw) = (h / 2.0, b / 2.0, h / 10.0, b / 10.0);
    let c = [
        (-hb, -hh),
        (hb, -hh),
        (hb, -hh + tf),
        (tw, -hh + tf),
        (tw, hh - tf),
        (hb, hh - tf),
        (hb, hh),
        (-hb, hh),
        (-hb, hh - tf),
        (-tw, hh - tf),
        (-tw, -hh + tf),
        (-hb, -hh + tf),
    ];
    (0..c.len()).map(|i| (c[i], c[(i + 1) % c.len()])).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A horizontal beam with the height up: its profile stands, taller than wide, in the vertical
    /// plane across the beam; a column with the height up is drawn as a warning.
    #[test]
    fn the_profile_stands_as_the_height_says() {
        // The default display units are millimetres.
        let units = DisplaySystem::default();
        let line = read(r#"{"points": [[0, 0, 0], [6000, 0, 0]], "kind": "beam2"}"#, &units).unwrap();
        let mut s = Scene::default();
        let b = draw(&mut s, &line, Rgb(0, 0, 255), Rgb(255, 0, 0), Rgb(0, 0, 0));
        assert!(b.diagonal() > 5.9);
        let profile: Vec<&SceneLine> = s.lines.iter().filter(|l| l.width == 2.0).collect();
        assert_eq!(profile.len(), 12);
        let (mut ys, mut zs) = (Aabb3::EMPTY, Aabb3::EMPTY);
        for l in &profile {
            ys.add(Vec3::new(0.0, l.a.y, 0.0));
            zs.add(Vec3::new(0.0, 0.0, l.a.z));
            assert!((l.a.x - 3.0).abs() < 1e-12, "across the beam: {:?}", l.a);
        }
        assert!(zs.max.z - zs.min.z > 1.9 * (ys.max.y - ys.min.y), "taller than wide: {zs:?} {ys:?}");
        assert!(s.labels.iter().any(|l| l.text == "Profile height"));

        let column = read(r#"{"points": [[0, 0, 0], [0, 0, 3000]], "kind": "beam2", "height": [0, 0, 1]}"#, &units).unwrap();
        let mut s = Scene::default();
        draw(&mut s, &column, Rgb(0, 0, 255), Rgb(255, 0, 0), Rgb(0, 0, 0));
        assert_eq!(s.lines.len(), 1);
        assert_eq!(s.lines[0].color, Rgb(255, 0, 0));
        assert!(s.labels.iter().any(|l| l.text.starts_with("Profile height along")));
    }
}
