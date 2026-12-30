//! The key of the colour-by-section view ([`fieldcraft_engine::section_colors`]): one row per
//! section (its colour, name and what it is) and the elements without a section in the warning
//! colour, bottom left over the viewport.

use egui::{Align2, Color32, FontId, Rect, pos2, vec2};
use fieldcraft_engine::section_colors::{ColorBy, SectionColors};

use crate::ModelApp;
use crate::theme::Tokens;

const PAD: f32 = 10.0;
const SWATCH: f32 = 12.0;
const LINE: f32 = 20.0;
/// Rows shown before "… n more".
const MAX_ROWS: usize = 12;

/// The colours the viewport paints by, when it paints by section (no results plot shown).
pub fn colors(app: &ModelApp, t: &Tokens) -> Option<SectionColors> {
    (app.session.color_by == ColorBy::Section && app.plot.1.is_none() && !app.session.model.elements().is_empty())
        .then(|| fieldcraft_engine::section_colors::section_colors(&app.session, &app.display.1, &t.palette()))
}

fn color(c: fieldcraft_render::Rgb) -> Color32 {
    Color32::from_rgb(c.0, c.1, c.2)
}

/// The key's lines: (colour, text, count).
fn lines(c: &SectionColors) -> Vec<(Color32, String, String)> {
    let mut out: Vec<(Color32, String, String)> = c
        .rows
        .iter()
        .take(MAX_ROWS)
        .map(|r| (color(r.color), format!("{} · {}", r.name, r.what), fieldcraft_engine::thousands(r.elements)))
        .collect();
    if c.rows.len() > MAX_ROWS {
        out.push((Color32::TRANSPARENT, format!("… {} more", c.rows.len() - MAX_ROWS), String::new()));
    }
    if c.missing > 0 {
        out.push((color(c.missing_color), "No section".into(), fieldcraft_engine::thousands(c.missing)));
    }
    out
}

/// Where the key goes in `content` (bottom left), as `painter` lays its text out.
pub fn rect(app: &ModelApp, painter: &egui::Painter, content: Rect, t: &Tokens) -> Option<Rect> {
    let c = colors(app, t)?;
    Some(layout(&c, painter, content))
}

fn layout(c: &SectionColors, painter: &egui::Painter, content: Rect) -> Rect {
    let k = solidcraft_theme::Tokens::get();
    let font = FontId::proportional(k.font_body);
    let rows = lines(c);
    let widest = rows
        .iter()
        .map(|(_, text, n)| {
            painter.layout_no_wrap(text.clone(), font.clone(), Color32::WHITE).size().x
                + painter.layout_no_wrap(n.clone(), font.clone(), Color32::WHITE).size().x
        })
        .fold(painter.layout_no_wrap("Sections".into(), FontId::proportional(k.font_heading), Color32::WHITE).size().x, f32::max);
    let size = vec2(PAD * 3.0 + SWATCH + widest + PAD, PAD * 2.0 + LINE * (rows.len() as f32 + 1.0));
    Rect::from_min_size(pos2(content.left() + PAD, content.bottom() - PAD - size.y), size)
}

/// Draw the key over `content`.
pub fn show(app: &ModelApp, painter: &egui::Painter, content: Rect, t: &Tokens) {
    let Some(c) = colors(app, t) else { return };
    let k = solidcraft_theme::Tokens::get();
    let frame = layout(&c, painter, content);
    painter.rect_filled(frame, k.radius_sm, t.overlay);
    let font = FontId::proportional(k.font_body);
    painter.text(frame.left_top() + vec2(PAD, PAD), Align2::LEFT_TOP, "Sections", FontId::proportional(k.font_heading), t.overlay_text);
    for (i, (swatch, text, n)) in lines(&c).into_iter().enumerate() {
        let y = frame.top() + PAD + LINE * (i as f32 + 1.0) + LINE * 0.5;
        let x = frame.left() + PAD;
        if swatch != Color32::TRANSPARENT {
            painter.rect_filled(Rect::from_center_size(pos2(x + SWATCH * 0.5, y), vec2(SWATCH, SWATCH)), 2.0, swatch);
        }
        let missing = text == "No section";
        painter.text(pos2(x + SWATCH + PAD, y), Align2::LEFT_CENTER, text, font.clone(), if missing { t.error } else { t.overlay_text });
        painter.text(pos2(frame.right() - PAD, y), Align2::RIGHT_CENTER, n, font.clone(), t.text_dim);
    }
}
