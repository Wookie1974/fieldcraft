//! Renders (`results.render.save`, `results.render.delete`) and `results.export.animation`: how
//! a saved view becomes a clip, kept in the file's view state ([`fieldcraft_io::views::Render`]),
//! and the clip written as numbered PNG pictures with the ffmpeg command line that encodes them
//! (FieldCraft bundles no video encoder).
//!
//! Each picture is drawn offscreen as the MCP `screenshot` tool draws one ([`crate::view`]: the
//! host's GPU pipeline when it registered one, [`crate::view::register_drawer`], else the CPU
//! rasterizer), with the view's camera and results display at one frame, and a caption bar under
//! it: the caption, the contour legend with its range and unit, and the frame's time.

use fieldcraft_io::roots::Access;
use fieldcraft_io::views::{Frames, Hold, Render, RenderFormat};
use fieldcraft_render::Rgb;
use fieldcraft_render::caption::{Bar, Colors, Legend};
use serde_json::{Value, json};

use super::{file_param, req};
use crate::requirement::Requirement;
use crate::results::{Kind, Quantity, unit_of};
use crate::view::{Aim, Palette};
use crate::{CommandKind, CommandSpec, EngineError, Result, Session};

pub const SAVE: CommandSpec = CommandSpec {
    id: "results.render.save",
    label: "Save Render",
    params: r#"{"name": "Airflow clip", "view": "Cutaway", "step"?: "Flow", "frames"?: "all" | [from, to], "fps"?: 12, "hold"?: {"each": 2, "last": 16}, "size"?: [1280, 720], "caption"?: "AIO radiator · fan air", "legend"?: true, "time_label"?: true, "format"?: "png-sequence" | "gif"} — keeps how a saved view becomes a clip, saved with the model (a render of that name is replaced): the step whose frames it plays (the view's by default), which frames (from 0, inclusive), the frame rate, how many clip frames each picture and the last one show, the picture size in pixels (the caption bar adds its height under it), a caption, the contour legend and the frame's time under the picture; `format` is png-sequence, numbered PNG pictures with the ffmpeg command line that encodes them (FieldCraft bundles no video encoder), or gif, one animated GIF that plays in a browser, a slide or a mail (fork prototype). A clip whose legend follows the field keeps one legend, the field's smallest and largest over its frames, so a colour means the same value in every picture. View state, outside the definition"#,
    form: Some(super::forms::RENDER_SAVE),
    kind: CommandKind::Session,
    requires: &[],
    run: save,
};

pub const DELETE: CommandSpec = CommandSpec {
    id: "results.render.delete",
    label: "Delete Render",
    params: r#"{"name": "Airflow clip"} — deletes a saved render"#,
    form: Some(super::forms::RENDER_NAME),
    kind: CommandKind::Session,
    requires: &[],
    run: delete,
};

pub const EXPORT: CommandSpec = CommandSpec {
    id: "results.export.animation",
    label: "Export Animation",
    params: r#"{"render": "Airflow clip", "path": "clip.mp4"} — draws a saved render offscreen, picture by picture: its view's camera and results display at each frame, with the caption, the legend and the time under it, and writes them as numbered PNG pictures beside `path` (`clip_00000.png`, `clip_00001.png`, …; each picture repeated for its hold, so the sequence plays at the render's frame rate). FieldCraft bundles no video encoder: the reply's `ffmpeg` is the command line that encodes the sequence as `path` (an .mp4 or .gif; `<stem>.mp4` otherwise). The session's own display and camera are left as they were. Replies {render, pictures, files, first, size, fps, renderer, ffmpeg}"#,
    form: Some(super::forms::EXPORT_ANIMATION),
    kind: CommandKind::Session,
    requires: &[Requirement::Result],
    run: export,
};

/// Most pictures one clip draws, and most files it writes (holds count).
pub const MAX_PICTURES: usize = 100_000;
pub const MAX_FILES: usize = 1_000_000;

fn save(s: &mut Session, p: &Value) -> Result<Value> {
    let mut params = p.clone();
    // The defaults fill in what is left out (`Render`'s own): the file reads the same.
    if let Some(o) = params.as_object_mut() {
        o.retain(|_, v| !v.is_null());
    }
    let render: Render = serde_json::from_value(params).map_err(|e| EngineError::Params(format!("render: {e}")))?;
    render.check().map_err(|e| EngineError::Params(e.to_string()))?;
    if s.view.saved(&render.view).is_none() {
        return Err(EngineError::Params(format!("no saved view `{}` (view.save keeps one)", render.view)));
    }
    let replaced = match s.view.renders.iter_mut().find(|r| r.name == render.name) {
        Some(r) => {
            *r = render.clone();
            true
        }
        None => {
            if s.view.renders.len() >= fieldcraft_io::views::MAX_VIEWS {
                return Err(EngineError::Params(format!("a model keeps at most {} renders", fieldcraft_io::views::MAX_VIEWS)));
            }
            s.view.renders.push(render.clone());
            false
        }
    };
    Ok(json!({"render": render, "replaced": replaced}))
}

fn delete(s: &mut Session, p: &Value) -> Result<Value> {
    let name = super::name(p)?.to_string();
    let before = s.view.renders.len();
    s.view.renders.retain(|r| r.name != name);
    if s.view.renders.len() == before {
        return Err(EngineError::Params(format!("no render `{}`", name.chars().take(80).collect::<String>())));
    }
    Ok(json!({"renders": s.view.renders.iter().map(|r| &r.name).collect::<Vec<_>>()}))
}

/// The bar's colours: the picture's dark end with light text.
pub(super) const BAR: Colors = Colors { background: Rgb(0x1e, 0x22, 0x28), text: Rgb(0xf2, 0xf4, 0xf7), dim: Rgb(0xb8, 0xbf, 0xc9) };

/// A number of a legend or label: four significant figures, no trailing zeros.
pub(crate) fn number(v: f64) -> String {
    if !v.is_finite() {
        return "–".into();
    }
    let digits = if v == 0.0 { 0 } else { (3 - libm::log10(v.abs()).floor() as i32).clamp(0, 12) as usize };
    let text = format!("{v:.digits$}");
    let text = if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_string() } else { text };
    if text == "-0" { "0".into() } else { text }
}

/// The caption bar of a picture showing `report` (the results display's reply).
/// The colour key of the contour `report` shows (a results report), or of its beam diagrams, as a
/// caption bar draws it.
pub(super) fn contour_legend(s: &Session, report: &Value) -> Option<Legend> {
    report.get("contour").or_else(|| report.get("beams")).and_then(|c| {
        let unit = c["unit"].as_str().map(|u| format!(" {u}")).unwrap_or_default();
        // The legend's clamp where it has one, else the field's range.
        let end = |k: &str| c["legend"][k].as_f64().or_else(|| c["range"][k]["value"].as_f64());
        let (low, high) = (end("min")?, end("max")?);
        let bands = s.results_view.as_ref().map_or(crate::results::DEFAULT_BANDS, |v| v.bands);
        let palette = Palette::LIGHT;
        let stops = s.drawn_contour_scheme().stops(palette.contour);
        let colors = (0..bands).map(|k| fieldcraft_render::contour::band_color(&stops, k, bands)).collect();
        let title = c["label"].as_str().map(|l| format!("{l}  ")).unwrap_or_default();
        Some(Legend { low: format!("{title}{}{unit}", number(low)), high: format!("{}{unit}", number(high)), bands: colors })
    })
}

fn bar(s: &Session, render: &Render, report: &Value) -> Bar {
    let display = s.units();
    let legend = if render.legend { contour_legend(s, report) } else { None };
    let detail = if render.time_label {
        match (
            report.get("time").and_then(Value::as_f64),
            report.get("frequency").and_then(Value::as_f64),
            report.get("load_factor").and_then(Value::as_f64),
        ) {
            (Some(t), _, _) => Some(format!("t = {}{}", number(t), unit_of(Quantity::Time, display).map(|u| format!(" {u}")).unwrap_or_default())),
            // The report's frequency is in the display unit; an `auto` one takes its own prefix.
            (None, Some(f), _) => {
                let shown = display.to_si(Quantity::Frequency, f).and_then(|si| display.shown(Quantity::Frequency, si));
                Some(match shown {
                    Ok((v, u)) => format!("f = {} {}", number(v), u.symbol()),
                    Err(_) => format!("f = {}{}", number(f), unit_of(Quantity::Frequency, display).map(|u| format!(" {u}")).unwrap_or_default()),
                })
            }
            (None, None, Some(f)) => Some(format!("load factor {}", number(f))),
            _ => None,
        }
    } else {
        None
    };
    Bar { caption: render.caption.clone(), legend, detail, keys: Vec::new() }
}

/// `path` with `_NNNNN` before its extension, and its folder and stem: the pictures' names.
fn picture_path(path: &str, n: usize) -> String {
    let p = std::path::Path::new(path);
    let stem = p.file_stem().map_or_else(|| "clip".into(), |s| s.to_string_lossy().into_owned());
    p.with_file_name(format!("{stem}_{n:05}.png")).to_string_lossy().into_owned()
}

/// A path quoted for a POSIX shell.
fn quoted(path: &str) -> String {
    format!("'{}'", path.replace('\'', r"'\''"))
}

/// The ffmpeg command line that encodes the pictures beside `path` at `fps` as `path` (an .mp4 or
/// .gif), or as `<stem>.mp4`.
fn ffmpeg(path: &str, fps: u32) -> String {
    let p = std::path::Path::new(path);
    let pattern = picture_path(path, 0).replace("_00000.png", "_%05d.png");
    let out = match p.extension().and_then(|e| e.to_str()) {
        Some("mp4" | "gif" | "webm" | "mov" | "mkv") => path.to_string(),
        _ => p.with_extension("mp4").to_string_lossy().into_owned(),
    };
    let codec = if out.ends_with(".gif") {
        String::new()
    } else {
        // Even sides, as yuv420p needs.
        " -vf 'pad=ceil(iw/2)*2:ceil(ih/2)*2' -c:v libx264 -pix_fmt yuv420p -movflags +faststart".to_string()
    };
    format!("ffmpeg -framerate {fps} -i {}{codec} {}", quoted(&pattern), quoted(&out))
}

fn export(s: &mut Session, p: &Value) -> Result<Value> {
    let name: String = req(p, "render")?;
    let render = s.view.render(&name).cloned().ok_or_else(|| {
        let names: Vec<&str> = s.view.renders.iter().map(|r| r.name.as_str()).collect();
        EngineError::Params(format!(
            "no render `{}` (renders: {})",
            name.chars().take(80).collect::<String>(),
            if names.is_empty() { "none: results.render.save keeps one".into() } else { names.join(", ") }
        ))
    })?;
    let path = file_param(s, p, "path", Access::Write)?;
    // What the session shows is put back afterwards: exporting is not looking.
    let kept = (s.results_view.clone(), s.camera.clone(), s.view.current.clone(), s.pending_view.clone(), s.camera_requests);
    let out = draw_clip(s, &render, &path);
    (s.results_view, s.camera, s.view.current, s.pending_view, s.camera_requests) = kept;
    out
}

fn draw_clip(s: &mut Session, render: &Render, path: &str) -> Result<Value> {
    let shown_view = super::views::show(s, &render.view)?;
    if shown_view["pending"] == true {
        return Err(EngineError::Params(format!("view `{}` shows a step that has no result yet: solve it first", render.view)));
    }
    let step = match (&render.step, s.view.saved(&render.view).and_then(|v| v.results.as_ref())) {
        (Some(step), _) => step.clone(),
        (None, Some(r)) => r.step.clone(),
        (None, None) => s
            .results_view
            .as_ref()
            .map(|v| v.step.clone())
            .ok_or_else(|| EngineError::Params(format!("view `{}` shows no results: give the render a `step`", render.view)))?,
    };
    // The step's frames (one still when it has none).
    let count = match s.latest_result(&step).map(|(r, _)| r.kind()) {
        None => return Err(EngineError::Params(format!("step `{step}` has no result: solve it first"))),
        Some(Kind::Explicit(e)) => e.frames.len(),
        Some(Kind::Fluid(f)) => f.frames.len(),
        Some(Kind::FluidFv(f)) => f.frames.len(),
        Some(Kind::Static(r)) => r.nonlinear.as_ref().map_or(0, |h| h.frames.len()),
        Some(Kind::Harmonic(h)) => h.frames.len(),
        Some(Kind::Frequency(_) | Kind::Buckling(_) | Kind::Heat(_) | Kind::Cavity(_) | Kind::Magnetostatic(_) | Kind::Driven(_)) => 0,
    };
    // A still is drawn as the view shows it: refused when the view shows another step, rather
    // than drawing that step under the render's name.
    let shown = s.results_view.as_ref().map(|v| v.step.clone());
    if count == 0 && shown.as_deref() != Some(step.as_str()) {
        return Err(EngineError::Params(format!(
            "render `{}`: step `{step}` has one state, drawn as view `{}` shows it, and that view shows {}; save a view of step `{step}` or leave out `step`",
            render.name,
            render.view,
            shown.map_or_else(|| "no results".to_string(), |v| format!("step `{v}`"))
        )));
    }
    let units = s.units().clone();
    let frames: Vec<Option<usize>> = if count == 0 {
        vec![None]
    } else {
        let (from, to) = match render.frames {
            Frames::All => (0, count - 1),
            Frames::Range([a, b]) => {
                let (a, b) = (usize::try_from(a).unwrap_or(usize::MAX), usize::try_from(b).unwrap_or(usize::MAX));
                if b >= count {
                    return Err(EngineError::Params(format!("render `{}`: step `{step}` has frames 0 to {}", render.name, count - 1)));
                }
                (a, b)
            }
        };
        (from..=to).map(Some).collect()
    };
    let Hold { each, last } = render.hold;
    let files = frames.len().saturating_sub(1).saturating_mul(each as usize).saturating_add(last as usize);
    if frames.len() > MAX_PICTURES || files > MAX_FILES {
        return Err(EngineError::Params(format!(
            "render `{}` would draw {} pictures into {files} files (at most {MAX_PICTURES} and {MAX_FILES})",
            render.name,
            frames.len()
        )));
    }
    let gif = render.format == RenderFormat::Gif;
    let [w, h] = render.size;
    // An animated GIF holds its frames until the end: bounded by the pixels it may hold.
    if gif && frames.len().saturating_mul(w as usize * (h as usize + 64)) > fieldcraft_render::gif::MAX_PIXELS {
        return Err(EngineError::Params(format!(
            "render `{}`: {} pictures of {w} × {h} are too many for one animated GIF; draw fewer frames, a smaller size, or a PNG sequence",
            render.name,
            frames.len()
        )));
    }
    let mut held: Vec<(Vec<u8>, usize, u16)> = Vec::new();
    // The frame rate as a GIF's hundredths of a second a clip frame.
    let tick = |repeat: u32| u16::try_from((100 * u64::from(repeat)).div_ceil(u64::from(render.fps.max(1)))).unwrap_or(u16::MAX).max(2);
    let aim = s
        .camera
        .as_ref()
        .map_or_else(|| Aim::new(fieldcraft_render::Orientation::of(fieldcraft_render::StandardView::Iso)).targeted(), Aim::targeted);
    // One legend for the whole clip, so a colour means the same value in every frame: the field's
    // smallest and largest over the frames drawn, where the view lets the legend follow the field.
    let follows = s.results_view.as_ref().filter(|v| v.range_min.is_none() && v.range_max.is_none()).and_then(|v| v.contour).map(|f| f.id());
    if let Some(field) = follows.filter(|_| frames.len() > 1) {
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for k in frames.iter().flatten() {
            let report = super::views::run_in(s, "results.frame", &json!({"step": step, "frame": k}), &units)?;
            let value = |end: &str| report.pointer(&format!("/contour/range/{end}/value")).and_then(Value::as_f64).filter(|v| v.is_finite());
            if let (Some(a), Some(b)) = (value("min"), value("max")) {
                (lo, hi) = (lo.min(a), hi.max(b));
            }
        }
        if lo < hi {
            super::views::run_in(s, "results.contour", &json!({"step": step, "field": field, "range": {"min": lo, "max": hi}}), &units)?;
        }
    }
    let mut written = 0usize;
    let mut size = [w, h];
    let mut renderer = String::new();
    for (i, k) in frames.iter().enumerate() {
        let report = match k {
            Some(k) => super::views::run_in(s, "results.frame", &json!({"step": step, "frame": k}), &units)?,
            None => s.results_report(),
        };
        let framed = crate::view::frame_at(s, &aim, w as usize, h as usize, &Palette::LIGHT, None)?;
        let (rgba, drawn_by) = crate::view::draw_rgba(&framed, w, h)?;
        renderer = drawn_by;
        let (pixels, total) = fieldcraft_render::caption::under(rgba, w as usize, h as usize, &bar(s, render, &report), &BAR);
        size = [w, u32::try_from(total).unwrap_or(u32::MAX)];
        let repeat = if i + 1 == frames.len() { last } else { each };
        if gif {
            held.push((pixels, total, tick(repeat)));
            continue;
        }
        let png = fieldcraft_render::png(w as usize, total, &pixels)
            .ok_or_else(|| EngineError::Params("render: the picture could not be encoded".into()))?;
        for _ in 0..repeat {
            fieldcraft_io::fs::write_output(std::path::Path::new(&picture_path(path, written)), &png)?;
            written += 1;
        }
    }
    if gif {
        let clip: Vec<fieldcraft_render::gif::Frame<'_>> = held
            .iter()
            .map(|(px, total, delay)| fieldcraft_render::gif::Frame { width: w as usize, height: *total, rgba: px, delay: *delay })
            .collect();
        let bytes = fieldcraft_render::gif::encode(&clip).ok_or_else(|| EngineError::Params("render: the animation could not be encoded".into()))?;
        let file = gif_path(path);
        fieldcraft_io::fs::write_output(std::path::Path::new(&file), &bytes)?;
        return Ok(json!({
            "render": render.name,
            "pictures": frames.len(),
            "files": 1,
            "first": file,
            "size": size,
            "fps": render.fps,
            "renderer": renderer,
        }));
    }
    Ok(json!({
        "render": render.name,
        "pictures": frames.len(),
        "files": written,
        "first": picture_path(path, 0),
        "size": size,
        "fps": render.fps,
        "renderer": renderer,
        "ffmpeg": ffmpeg(path, render.fps),
    }))
}

/// The animated GIF's file: `path` with the extension .gif.
fn gif_path(path: &str) -> String {
    std::path::Path::new(path).with_extension("gif").to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn dir(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("fieldcraft-render-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// The size of a PNG.
    fn png_size(bytes: &[u8]) -> (u32, u32) {
        let d = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap();
        (d.info().width, d.info().height)
    }

    /// A step with one state is drawn as the render's view shows it: a render naming another
    /// step than the view's is refused and writes nothing; naming the view's step draws it.
    #[test]
    fn a_still_of_another_step_than_its_view_is_refused() {
        let d = dir("still");
        let mut s = Session::default();
        crate::cmd::solve::tests::cantilever(&mut s);
        s.execute("solve.static", &json!({})).unwrap();
        s.execute("solve.frequency", &json!({})).unwrap();
        s.execute("results.deformed", &json!({"step": "Bend"})).unwrap();
        s.execute("view.save", &json!({"name": "Shape", "camera": {"yaw": -70, "pitch": 18, "fit": true}})).unwrap();
        let path = d.join("still.mp4");
        s.execute("results.render.save", &json!({"name": "Modes", "view": "Shape", "step": "Modes", "size": [32, 32]})).unwrap();
        let e = s.execute("results.export.animation", &json!({"render": "Modes", "path": path})).unwrap_err().to_string();
        assert!(e.contains("view `Shape` shows it, and that view shows step `Bend`"), "{e}");
        assert!(std::fs::metadata(picture_path(&path.to_string_lossy(), 0)).is_err(), "nothing is written");
        s.execute("results.render.save", &json!({"name": "Bend", "view": "Shape", "step": "Bend", "size": [32, 32]})).unwrap();
        let r = s.execute("results.export.animation", &json!({"render": "Bend", "path": path})).unwrap();
        assert_eq!(r["pictures"], 1, "{r}");
    }

    /// #646: a saved render draws its view at every frame, with the caption bar, as numbered
    /// pictures held as it says, and the ffmpeg line that encodes them; the session's own display
    /// stays; the render is saved with the model.
    #[test]
    fn a_render_writes_an_animated_gif() {
        let d = dir("gif");
        let mut s = crate::cmd::views::tests::cutaway();
        s.execute("view.save", &json!({"name": "Cutaway", "camera": {"yaw": -70, "pitch": 18, "fit": true}})).unwrap();
        s.execute(
            "results.render.save",
            &json!({"name": "Clip", "view": "Cutaway", "hold": {"each": 2, "last": 3}, "size": [96, 64], "format": "gif", "fps": 10}),
        )
        .unwrap();
        s.execute("results.frame", &json!({"frame": 0})).unwrap();
        let before = s.results_view.clone();
        let r = s.execute("results.export.animation", &json!({"render": "Clip", "path": d.join("clip.mp4")})).unwrap();
        // One file, the .gif beside the path given, five pictures in it.
        assert_eq!((r["pictures"].as_u64(), r["files"].as_u64()), (Some(5), Some(1)), "{r}");
        let bytes = std::fs::read(d.join("clip.gif")).unwrap();
        assert_eq!(&bytes[..6], b"GIF89a");
        let height = 64 + fieldcraft_render::caption::height(64) as u16;
        assert_eq!((u16::from_le_bytes([bytes[6], bytes[7]]), u16::from_le_bytes([bytes[8], bytes[9]])), (96, height));
        // Each picture's graphic control block: held two clip frames at 10 fps (20 hundredths),
        // the last three (30).
        let delays: Vec<u16> = bytes
            .windows(4)
            .enumerate()
            .filter(|(_, w)| w[..3] == [0x21, 0xF9, 0x04])
            .map(|(i, _)| u16::from_le_bytes([bytes[i + 4], bytes[i + 5]]))
            .collect();
        assert_eq!(delays, [20, 20, 20, 20, 30]);
        assert!(!d.join("clip_00000.png").exists());
        // What the session shows is as it was: the clip's one legend was the export's only.
        assert_eq!(s.results_view, before);
    }

    #[test]
    fn a_render_writes_its_clip_as_a_png_sequence() {
        let d = dir("clip");
        let mut s = crate::cmd::views::tests::cutaway();
        s.execute("view.save", &json!({"name": "Cutaway", "camera": {"yaw": -70, "pitch": 18, "fit": true}})).unwrap();
        let r = s
            .execute(
                "results.render.save",
                &json!({"name": "Clip", "view": "Cutaway", "hold": {"each": 2, "last": 3}, "size": [96, 64], "caption": "Couette gap · heated wall"}),
            )
            .unwrap();
        assert_eq!(r["render"]["fps"], 12);
        s.execute("results.frame", &json!({"frame": 0})).unwrap();
        let before = (s.results_view.clone(), s.camera.clone(), s.camera_requests());
        let path = d.join("clip.mp4");
        let r = s.execute("results.export.animation", &json!({"render": "Clip", "path": path})).unwrap();
        assert_eq!((r["pictures"].as_u64(), r["files"].as_u64()), (Some(5), Some(4 * 2 + 3)), "{r}");
        let height = 64 + fieldcraft_render::caption::height(64) as u32;
        assert_eq!(r["size"], json!([96, height]));
        let ffmpeg = r["ffmpeg"].as_str().unwrap();
        assert!(ffmpeg.starts_with("ffmpeg -framerate 12 -i ") && ffmpeg.contains("clip_%05d.png") && ffmpeg.ends_with("clip.mp4'"), "{ffmpeg}");
        let file = |n: usize| std::fs::read(d.join(format!("clip_{n:05}.png"))).unwrap();
        assert_eq!(png_size(&file(0)), (96, height));
        assert_eq!(file(0), file(1), "each picture held for two frames");
        assert_ne!(file(1), file(2), "the next frame");
        assert_eq!(file(8), file(10), "the last held for three");
        assert!(!d.join("clip_00011.png").exists());
        assert_eq!((s.results_view.clone(), s.camera.clone(), s.camera_requests()), before, "exporting is not looking");

        // Saved with the model, it draws the same from the file.
        let model = d.join("couette.fieldcraft");
        s.execute("file.save_as", &json!({"path": model})).unwrap();
        let mut t = Session::default();
        t.execute("file.open", &json!({"path": model})).unwrap();
        assert_eq!(t.view.renders, s.view.renders);
        let again = d.join("again.mp4");
        t.execute("results.export.animation", &json!({"render": "Clip", "path": again})).unwrap();
        assert_eq!(std::fs::read(d.join("again_00010.png")).unwrap(), file(10));
        // A view a render starts from is not deleted.
        assert!(t.execute("view.delete", &json!({"name": "Cutaway"})).unwrap_err().to_string().contains("render `Clip`"));
        t.execute("results.render.delete", &json!({"name": "Clip"})).unwrap();
        t.execute("view.delete", &json!({"name": "Cutaway"})).unwrap();
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn hostile_render_params_change_nothing() {
        let d = dir("hostile");
        let mut s = crate::cmd::views::tests::cutaway();
        s.execute("view.save", &json!({"name": "V"})).unwrap();
        for p in [
            json!({}),
            json!({"name": "R"}),
            json!({"name": "R", "view": "Nope"}),
            json!({"name": "R", "view": "V", "fps": 0}),
            json!({"name": "R", "view": "V", "fps": 1e300}),
            json!({"name": "R", "view": "V", "size": [1, 1]}),
            json!({"name": "R", "view": "V", "size": [100000, 64]}),
            json!({"name": "R", "view": "V", "hold": {"each": 0, "last": 1}}),
            json!({"name": "R", "view": "V", "frames": [3, 1]}),
            json!({"name": "R", "view": "V", "frames": "some"}),
            json!({"name": "R", "view": "V", "format": "mp4"}),
            json!({"name": "R", "view": "V", "caption": "a\nb"}),
            json!({"name": "R", "view": "V", "step": "1x"}),
        ] {
            assert!(s.execute("results.render.save", &p).is_err(), "{p}");
        }
        assert!(s.view.renders.is_empty());
        s.execute("results.render.save", &json!({"name": "Far", "view": "V", "frames": [0, 99], "size": [32, 32]})).unwrap();
        let path = d.join("x.mp4");
        for p in [
            json!({"render": "Nope", "path": path}),
            json!({"render": "Far", "path": path}),
            json!({"render": "Far"}),
            json!({"render": "Far", "path": ""}),
        ] {
            assert!(s.execute("results.export.animation", &p).is_err(), "{p}");
        }
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 0, "nothing written");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn labels_and_command_lines_read_well() {
        assert_eq!(number(0.25), "0.25");
        assert_eq!(number(45.0), "45");
        assert_eq!(number(12345.678), "12346");
        assert_eq!(number(-0.0001234), "-0.0001234");
        assert_eq!(number(f64::NAN), "–");
        assert_eq!(picture_path("/a/b/clip.mp4", 7), "/a/b/clip_00007.png");
        assert_eq!(ffmpeg("/a/it's.gif", 10), "ffmpeg -framerate 10 -i '/a/it'\\''s_%05d.png' '/a/it'\\''s.gif'");
        assert!(ffmpeg("/a/clip.png", 12).ends_with("'/a/clip.mp4'"));
    }
}
