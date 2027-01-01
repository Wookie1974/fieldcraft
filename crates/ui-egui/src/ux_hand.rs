//! Fork-only: a course exercise done with the mouse and the keyboard: every step clicks on words that the
//! window shows, types, or clicks on the model, through the whole app's frames. No form is filled in code.
use crate::ModelApp;
use crate::capture::CaptureSize;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, pos2, vec2};
use fieldcraft_engine::Session;
use serde_json::{Value, json};

const SIZE: egui::Vec2 = vec2(1500.0, 940.0);
/// The forms' column.
const FORM: f32 = 290.0;

struct Hand {
    app: ModelApp,
    ctx: egui::Context,
    texts: Vec<(String, Rect)>,
    time: f64,
    mods: Modifiers,
    right: bool,
}

fn words(shape: &egui::Shape, clip: Rect, out: &mut Vec<(String, Rect)>) {
    match shape {
        egui::Shape::Text(t) => {
            let r = t.visual_bounding_rect();
            if r.intersects(clip) && clip.contains(r.center()) {
                out.push((t.galley.text().trim().to_string(), r));
            }
        }
        egui::Shape::Vec(v) => v.iter().for_each(|s| words(s, clip, out)),
        _ => {}
    }
}

impl Hand {
    fn frame(&mut self, mut events: Vec<Event>) {
        events.insert(0, Event::ModifiersChanged(self.mods));
        self.time += 0.05;
        let mut raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SIZE)),
            time: Some(self.time),
            events,
            focused: true,
            ..Default::default()
        };
        let ctx = self.ctx.clone();
        self.app.raw_input_hook(&ctx, &mut raw);
        let app = &mut self.app;
        let mut out = ctx.run_ui(raw, |ui| {
            app.logic(ui.ctx());
            app.ui(ui);
        });
        out.textures_delta.clear();
        self.texts.clear();
        for s in &out.shapes {
            words(&s.shape, s.clip_rect, &mut self.texts);
        }
    }
    fn settle(&mut self) {
        for _ in 0..8 {
            self.frame(vec![]);
        }
        for _ in 0..4000 {
            if self.app.loading.is_none() {
                break;
            }
            self.frame(vec![]);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        self.frame(vec![]);
        self.frame(vec![]);
    }
    fn click_at(&mut self, at: Pos2) {
        let button = if self.right { PointerButton::Secondary } else { PointerButton::Primary };
        let b = |pressed, modifiers| Event::PointerButton { pos: at, button, pressed, modifiers };
        let m = self.mods;
        self.frame(vec![Event::PointerMoved(at)]);
        self.frame(vec![b(true, m)]);
        self.frame(vec![b(false, m)]);
        // Past the time of a double click.
        self.time += 0.6;
        self.settle();
    }
    fn key(&mut self, key: Key, modifiers: Modifiers) {
        for pressed in [true, false] {
            self.frame(vec![Event::Key { key, physical_key: None, pressed, repeat: false, modifiers }]);
        }
    }
    fn find(&self, what: &str, inside: Rect, nth: usize) -> Option<Rect> {
        let hits: Vec<Rect> = self
            .texts
            .iter()
            .filter(|(t, r)| t.replace('\n', " ").trim_end_matches(" *") == what && inside.contains(r.center()))
            .map(|(_, r)| *r)
            .collect();
        hits.get(nth).copied()
    }
    fn wheel(&mut self, d: f32) {
        self.wheel_at(d, pos2(150.0, 600.0));
    }
    fn wheel_at(&mut self, d: f32, at: Pos2) {
        self.frame(vec![
            Event::PointerMoved(at),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0.0, d),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: Modifiers::NONE,
            },
        ]);
        self.settle();
        self.settle();
    }
    /// The words, turning the wheel over the form (or its open list) until they show; `last`: the last of them.
    fn look(&mut self, what: &str, inside: Rect, nth: usize, last: bool) -> Option<Rect> {
        for turn in 0..14 {
            let n = self.texts.iter().filter(|(t, r)| t.replace('\n', " ").trim_end_matches(" *") == what && inside.contains(r.center())).count();
            let nth = if last { n.saturating_sub(1) } else { nth };
            if let Some(r) = self.find(what, inside, nth).filter(|r| r.center().y < 822.0 || r.center().x > FORM || r.center().y > 840.0) {
                return Some(r);
            }
            if inside.left() > FORM || inside.top() < 100.0 && inside.bottom() < 200.0 {
                return None;
            }
            self.wheel(if turn == 6 { 3000.0 } else { -160.0 });
        }
        None
    }
    fn dump(&self, inside: Rect) -> String {
        self.texts
            .iter()
            .filter(|(_, r)| inside.contains(r.center()))
            .map(|(t, r)| format!("{}@{:.0},{:.0}", t.replace("\n", " "), r.center().x, r.center().y))
            .collect::<Vec<_>>()
            .join(" | ")
    }
    fn write(&mut self, text: &str) {
        self.key(Key::A, Modifiers::COMMAND);
        if text.is_empty() {
            self.key(Key::Backspace, Modifiers::NONE);
        } else {
            self.frame(vec![Event::Text(text.into())]);
        }
        self.key(Key::Tab, Modifiers::NONE);
        self.settle();
    }
}

fn all() -> Rect {
    Rect::from_min_size(Pos2::ZERO, SIZE)
}

#[test]
#[ignore = "fork-only walkthrough"]
fn hand() {
    let (Ok(dir), Ok(file)) = (std::env::var("FC_UX_DIR"), std::env::var("FC_UX_FILE")) else { return };
    let tag = std::path::Path::new(&file).file_stem().unwrap().to_string_lossy().to_string();
    let steps: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    let mut h =
        Hand { app: ModelApp::new(Session::default()), ctx: egui::Context::default(), texts: vec![], time: 0.0, mods: Modifiers::NONE, right: false };
    h.settle();
    for (k, s) in steps.iter().enumerate() {
        let area = match s["in"].as_str() {
            Some("form") => Rect::from_min_max(pos2(0.0, 160.0), pos2(FORM, SIZE.y)),
            Some("right") => Rect::from_min_max(pos2(1230.0, 160.0), SIZE.to_pos2()),
            Some("browser") => Rect::from_min_max(pos2(0.0, 160.0), pos2(240.0, SIZE.y)),
            Some("top") => Rect::from_min_max(Pos2::ZERO, pos2(SIZE.x, 160.0)),
            _ => all(),
        };
        let nth = s["nth"].as_u64().unwrap_or(0) as usize;
        let mut fail = None;
        h.right = s["right"] == json!(true);
        if let Some(what) = s["click"].as_str() {
            match h.look(what, area, nth, s["last"] == json!(true)) {
                Some(r) => h.click_at(r.center()),
                None => fail = Some(format!("no `{what}` to click; the window shows: {}", h.dump(area))),
            }
        } else if let Some(label) = s["field"].as_str() {
            // The box beside the label, `row` lines below it, or at `x`.
            let form = Rect::from_min_max(pos2(0.0, 160.0), pos2(FORM, SIZE.y));
            match h.look(label, form, nth, s["last"] == json!(true)) {
                Some(r) => {
                    let at = pos2(s["x"].as_f64().unwrap_or(205.0) as f32, r.center().y + 31.0 * s["row"].as_f64().unwrap_or(0.0) as f32);
                    h.click_at(at);
                    if let Some(t) = s["text"].as_str() {
                        h.write(t);
                    } else if let Some(o) = s["choose"].as_str() {
                        // The list opens over the form: the last one drawn.
                        match h.look(o, all(), 0, true) {
                            Some(r) => h.click_at(r.center()),
                            None => fail = Some(format!("no choice `{o}`: {}", h.dump(all()))),
                        }
                    }
                }
                None => fail = Some(format!("no field `{label}`: {}", h.dump(form))),
            }
        } else if let Some(p) = s["pick"].as_array() {
            let v: Vec<f64> = p.iter().map(|x| x.as_f64().unwrap() * 1e-3).collect();
            if s["shift"] == json!(true) {
                h.mods = Modifiers::SHIFT;
            }
            match crate::viewport::to_screen(&h.app, fieldcraft_render::Vec3 { x: v[0], y: v[1], z: v[2] }) {
                Some(at) => h.click_at(at),
                None => fail = Some("not on the screen".into()),
            }
            h.mods = Modifiers::NONE;
        } else if let Some(p) = s["at"].as_array() {
            h.click_at(pos2(p[0].as_f64().unwrap() as f32, p[1].as_f64().unwrap() as f32));
        } else if let Some(t) = s["type"].as_str() {
            h.frame(vec![Event::Text(t.into())]);
            h.settle();
        } else if s["enter"].is_number() {
            h.key(Key::Enter, Modifiers::NONE);
            h.settle();
        } else if let (Some(d), Some(p)) = (s["scroll"].as_f64(), s["over"].as_array()) {
            h.wheel_at(d as f32, pos2(p[0].as_f64().unwrap() as f32, p[1].as_f64().unwrap() as f32));
        } else if let Some(d) = s["scroll"].as_f64() {
            h.wheel(d as f32);
        } else if s["shot"].is_string() {
            let size = CaptureSize { width: SIZE.x, height: SIZE.y, scale: 1.0 };
            let name = s["shot"].as_str().unwrap();
            crate::control::capture_to(&mut h.app, size, Some(&format!("{dir}/{tag}-{name}.png")));
        } else if let Some(n) = s["save"].as_str() {
            let r = h.app.session.execute("file.save", &json!({"path": format!("{dir}/{n}")}));
            eprintln!("SAVE {r:?}");
        } else if s["layout"].is_number() {
            let mut keys: Vec<_> = h
                .app
                .layout
                .iter()
                .filter(|(k, _)| k.contains("study") || k.contains("context"))
                .map(|(k, r)| format!("{k}={:.0},{:.0}..{:.0},{:.0}", r.min.x, r.min.y, r.max.x, r.max.y))
                .collect();
            keys.sort();
            eprintln!("LAYOUT {}", keys.join(" | "));
        } else if s["read"].is_string() {
            eprintln!("READ: {}", h.dump(area));
        }
        let status = h.app.status.as_ref().map(|s| s.text.clone()).unwrap_or_default();
        eprintln!("{k:03} {s} -> {status}");
        if let Some(f) = fail {
            let size = CaptureSize { width: SIZE.x, height: SIZE.y, scale: 1.0 };
            crate::control::capture_to(&mut h.app, size, Some(&format!("{dir}/{tag}-stuck.png")));
            panic!("STUCK at {k}: {f}");
        }
    }
}

#[test]
#[ignore = "fork-only helper"]
fn make_step() {
    let (Ok(dir), Ok(name), Ok(script)) = (std::env::var("FC_UX_DIR"), std::env::var("FC_NAME"), std::env::var("FC_SCRIPT")) else { return };
    let design = format!("{dir}/{name}.solidcraft");
    std::fs::write(
        &design,
        fieldcraft_geometry::script_design(&json!({"commands": serde_json::from_str::<Value>(&script).unwrap()}).to_string()).unwrap(),
    )
    .unwrap();
    let mut s = Session::default();
    s.execute("geometry.open", &json!({"path": design})).unwrap();
    s.execute("geometry.export.step", &json!({"path": format!("{dir}/{name}.step")})).unwrap();
}

/// One animation cycle of a sample as an animated GIF, as the window plays it (the legend with
/// it): FC_OUT the file, FC_SAMPLE the sample (cantilever), FC_MODE a mode of its Modes step
/// (none: the Load step's von Mises stress on the deformed shape), FC_SIZE "640x400".
#[test]
#[ignore = "fork-only helper"]
fn make_cycle_gif() {
    let Ok(out) = std::env::var("FC_OUT") else { return };
    let sample = std::env::var("FC_SAMPLE").unwrap_or_else(|_| "cantilever".into());
    let (w, h) = std::env::var("FC_SIZE")
        .ok()
        .and_then(|s| s.split_once('x').and_then(|(a, b)| Some((a.parse::<f32>().ok()?, b.parse::<f32>().ok()?))))
        .unwrap_or((640.0, 400.0));
    let mut app = ModelApp::new(Session::default());
    app.run("file.sample", json!({"name": sample})).unwrap();
    app.run("solve.run", json!({})).unwrap();
    match std::env::var("FC_MODE").ok().and_then(|m| m.parse::<u64>().ok()) {
        Some(mode) => {
            app.run("results.modes", json!({"step": "Modes", "mode": mode})).unwrap();
            app.run("results.contour", json!({"step": "Modes", "field": "displacement"})).unwrap();
        }
        None => {
            app.run("results.contour", json!({"step": "Load", "field": "von_mises"})).unwrap();
            app.run("results.deformed", json!({"step": "Load"})).unwrap();
        }
    }
    app.run("results.animate", json!({})).unwrap();
    let frames = crate::results::FRAMES;
    let mut pictures: Vec<(usize, usize, Vec<u8>)> = Vec::new();
    // One camera for the clip, framed at the peak beside the legend: the first capture lays the
    // legend out, the second frames the part in the room it leaves.
    let size = CaptureSize { width: w, height: h, scale: 1.0 };
    app.clean = true;
    app.now = crate::results::PERIOD / 4.0;
    for _ in 0..2 {
        app.reframe = Some(crate::framing::Reframe::Fit);
        app.capture(size).unwrap();
    }
    for k in 0..frames {
        app.now = crate::results::PERIOD * k as f64 / frames as f64;
        app.reframe = None;
        let image = app.capture(size).unwrap();
        let [iw, ih] = image.resolution();
        let rgba: Vec<u8> = image.pixels().iter().flat_map(|c| c.to_array()).collect();
        pictures.push((iw, ih, rgba));
    }
    let delay = (100.0 * crate::results::PERIOD / frames as f64).round() as u16;
    let clip: Vec<fieldcraft_render::gif::Frame<'_>> =
        pictures.iter().map(|(w, h, px)| fieldcraft_render::gif::Frame { width: *w, height: *h, rgba: px, delay }).collect();
    std::fs::write(&out, fieldcraft_render::gif::encode(&clip).unwrap()).unwrap();
    eprintln!("wrote {out}: {} frames", clip.len());
}
