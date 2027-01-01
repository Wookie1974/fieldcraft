//! `view.image.save`: a picture of the viewport written as a PNG, in any workspace and with no
//! solved step (the window's equivalent of the MCP `screenshot` tool).
//!
//! The picture is drawn offscreen as a render's pictures are ([`super::render`]): the host's GPU
//! pipeline when it registered one ([`crate::view::register_drawer`]), else the CPU rasterizer,
//! with the session's camera (the app's viewport, or the last MCP picture's; a `camera` given
//! here instead) and what the results display shows, in the desktop app's light palette.

use fieldcraft_io::roots::Access;
use fieldcraft_io::views::{MAX_SIDE, MIN_SIDE};
use serde_json::{Value, json};

use super::{file_param, opt};
use crate::view::{Aim, Palette};
use crate::{CommandKind, CommandSpec, EngineError, Result, Session};

pub const SAVE: CommandSpec = CommandSpec {
    id: "view.image.save",
    label: "Save Image",
    params: r#"{"path": "view.png", "size"?: [1600, 1000], "camera"?: {"yaw": -70, "pitch": 18, "distance"?: 300, "target"?: [x, y, z] | {"center_of": "mass" | "bbox", "bodies"?}, "fit"?: true, "fov"?: 0, "roll"?: 0}} — writes a PNG picture of the model as the viewport shows it: the geometry or mesh, the analysis symbols and the results display, with the session's camera (the app's viewport, or the last MCP picture's; `camera` takes ui.camera's parameters instead, in the display units). `size` is [width, height] in pixels, each 16 to 4096. Needs no solved step. Replies {path, size, renderer}"#,
    form: Some(super::forms::IMAGE_SAVE),
    kind: CommandKind::Session,
    requires: &[],
    run: save,
};

/// The picture's size when none is given, in pixels.
pub const DEFAULT_SIZE: [u32; 2] = [1600, 1000];

/// The viewport's camera `aim` narrowed to what the free part `part` of a viewport of `aspect`
/// shows, filling a picture of `picture` (width over height): the target moved to the free part's
/// centre and the distance scaled so all of it fits. The panels over the viewport's edges leave
/// the part off their middle and smaller than the window, so the viewport's camera alone frames
/// the model small and off centre in a picture without them. Lengths stay in the aim's units:
/// the move and the scale are linear in them.
fn free_part_aim(aim: &Aim, aspect: f64, part: [f64; 4], picture: f64) -> Aim {
    let [x0, y0, x1, y1] = part;
    let (pw, ph) = (x1 - x0, y1 - y0);
    let (Some(distance), Some(crate::view::Target::Point(target))) = (aim.at.distance, aim.target.as_ref()) else { return aim.clone() };
    if !(pw > 0.0 && ph > 0.0 && aspect > 0.0 && picture > 0.0 && pw <= 1.0 && ph <= 1.0) {
        return aim.clone();
    }
    let cam = fieldcraft_render::Camera {
        target: *target,
        yaw: aim.at.yaw.to_radians(),
        pitch: aim.at.pitch.to_radians(),
        roll: aim.roll.to_radians(),
        distance,
        fov: aim.fov.unwrap_or(0.0).to_radians(),
    };
    let (right, up, _) = cam.basis();
    let half = cam.half_height();
    // The free part's centre in the viewport's normalised coordinates (y up).
    let (cx, cy) = (x0 + x1 - 1.0, 1.0 - (y0 + y1));
    let moved = *target + right * (cx * half * aspect) + up * (cy * half);
    // As tall as the part, and wide enough for its width at the picture's shape.
    let scale = ph.max(pw * aspect / picture);
    let mut out = aim.clone();
    out.at.distance = Some(distance * scale);
    out.target = Some(crate::view::Target::Point(moved));
    out
}

fn save(s: &mut Session, p: &Value) -> Result<Value> {
    let [w, h] = opt::<[u32; 2]>(p, "size")?.unwrap_or(DEFAULT_SIZE);
    if [w, h].iter().any(|side| !(MIN_SIDE..=MAX_SIDE).contains(side)) {
        return Err(EngineError::invalid("size", format!("[width, height], each {MIN_SIDE} to {MAX_SIDE} pixels")));
    }
    let aim = match super::views::camera_param(s, p)? {
        Some(aim) => aim,
        None => {
            let aim = s
                .camera
                .as_ref()
                .map_or_else(|| Aim::new(fieldcraft_render::Orientation::of(fieldcraft_render::StandardView::Iso)).targeted(), Aim::targeted);
            match s.view_part {
                Some((aspect, part)) => free_part_aim(&aim, aspect, part, f64::from(w) / f64::from(h)),
                None => aim,
            }
        }
    };
    let path = file_param(s, p, "path", Access::Write)?;
    let framed = crate::view::frame_at(s, &aim, w as usize, h as usize, &Palette::LIGHT, None)?;
    let (rgba, renderer) = crate::view::draw_rgba(&framed, w, h)?;
    let png = fieldcraft_render::png(w as usize, h as usize, &rgba)
        .ok_or_else(|| EngineError::Params("view.image.save: the picture could not be encoded".into()))?;
    fieldcraft_io::fs::write_output(std::path::Path::new(&path), &png)?;
    Ok(json!({"path": path, "size": [w, h], "renderer": renderer}))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::Session;

    fn dir(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("fieldcraft-image-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn png_size(bytes: &[u8]) -> (u32, u32) {
        let d = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap();
        (d.info().width, d.info().height)
    }

    /// A picture from the viewport's camera shows what the panels leave free: the whole viewport
    /// of the picture's shape is the camera as it is; a free part half as tall in the middle halves
    /// the distance; one off to the right moves the target right.
    #[test]
    fn a_picture_frames_the_free_part_of_the_viewport() {
        use crate::view::{Aim, Target};
        let mut aim = Aim::new(fieldcraft_render::Orientation { yaw: 0.0, pitch: 0.0, distance: Some(100.0) });
        aim.target = Some(Target::Point(fieldcraft_render::Vec3::ZERO));
        let same = super::free_part_aim(&aim, 1.6, [0.0, 0.0, 1.0, 1.0], 1.6);
        assert_eq!(same.at.distance, Some(100.0));
        let half = super::free_part_aim(&aim, 1.6, [0.25, 0.25, 0.75, 0.75], 1.6);
        assert!((half.at.distance.unwrap() - 50.0).abs() < 1e-9, "{:?}", half.at.distance);
        let Some(Target::Point(p)) = half.target else { panic!("a point") };
        assert!(p.len() < 1e-9, "centred: {p:?}");
        let right = super::free_part_aim(&aim, 1.6, [0.5, 0.0, 1.0, 1.0], 1.6);
        let Some(Target::Point(q)) = right.target else { panic!("a point") };
        assert!(q.len() > 1.0, "moved: {q:?}");
        // No distance (a camera to fit) or a bad part: as it was.
        assert_eq!(super::free_part_aim(&aim, 1.6, [0.5, 0.5, 0.5, 1.0], 1.6).at.distance, Some(100.0));
    }

    /// A1-13: a picture of an unsolved model, at the size asked, from the session's camera or
    /// the one given; the session's camera is left as it was.
    #[test]
    fn saves_a_picture_of_an_unsolved_model() {
        let d = dir("model");
        let mut s = Session::default();
        s.run_script(&crate::sample::cantilever_mesh()).unwrap();
        let before = (s.camera.clone(), s.camera_requests());
        let path = d.join("view.png");
        let r = s.execute("view.image.save", &json!({"path": path, "size": [96, 64]})).unwrap();
        assert_eq!(r["size"], json!([96, 64]), "{r}");
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(png_size(&bytes), (96, 64));
        let top = d.join("top.png");
        s.execute("view.image.save", &json!({"path": top, "size": [96, 64], "camera": {"yaw": 0, "pitch": 89, "fit": true}})).unwrap();
        assert_ne!(std::fs::read(&top).unwrap(), bytes, "another camera, another picture");
        assert_eq!((s.camera.clone(), s.camera_requests()), before, "saving a picture moves no camera");
        // The default size.
        let full = d.join("full.png");
        s.execute("view.image.save", &json!({"path": full})).unwrap();
        assert_eq!(png_size(&std::fs::read(&full).unwrap()), (super::DEFAULT_SIZE[0], super::DEFAULT_SIZE[1]));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// ux1 J1: the camera's distance and target are lengths of the form, so they may carry their
    /// own unit, and a bare one is in the display units, as a typed widget gives them.
    #[test]
    fn a_camera_length_may_carry_its_unit() {
        use fieldcraft_model::units::Quantity;
        let d = dir("units");
        let mut s = Session::default();
        s.run_script(&crate::sample::cantilever_mesh()).unwrap();
        let shown = s.units().symbol(Quantity::Length).to_string();
        let (distance, target) = (400.0, [10.0, 0.0, 5.0]);
        let metres = |x: f64| s.units().to_si(Quantity::Length, x).unwrap();
        let (distance_m, target_m) = (metres(distance), target.map(metres));
        let picture = |s: &mut Session, name: &str, camera: serde_json::Value| {
            let path = d.join(name);
            s.execute("view.image.save", &json!({"path": path, "size": [64, 48], "camera": camera})).unwrap();
            std::fs::read(&path).unwrap()
        };
        let bare = picture(&mut s, "bare.png", json!({"yaw": 30, "pitch": 20, "distance": distance, "target": target}));
        let with_units = picture(
            &mut s,
            "units.png",
            json!({"yaw": 30, "pitch": 20, "distance": format!("{distance_m} m"), "target": target_m.map(|x| json!({"value": x, "unit": "m"}))}),
        );
        assert_eq!(bare, with_units, "the same camera ({shown} bare, metres with their unit)");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn hostile_image_params_write_nothing() {
        let d = dir("hostile");
        let mut s = Session::default();
        let path = d.join("x.png");
        for p in [
            json!({}),
            json!({"path": ""}),
            json!({"path": path, "size": [1, 1]}),
            json!({"path": path, "size": [100_000, 64]}),
            json!({"path": path, "size": [64]}),
            json!({"path": path, "size": [-5, 64]}),
            json!({"path": path, "size": "big"}),
            json!({"path": path, "camera": {"yaw": "x"}}),
            json!({"path": path, "camera": {"zoom": 2}}),
            json!({"path": path, "camera": {"yaw": 1e300, "pitch": 0, "fov": 1e9}}),
        ] {
            assert!(s.execute("view.image.save", &p).is_err(), "{p}");
        }
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 0, "nothing written");
        let _ = std::fs::remove_dir_all(&d);
    }
}
