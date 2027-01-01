//! Framing: when the view frames the model, and the part of the viewport it frames it in.
//!
//! One rule for every fit: the model as drawn (the deformed shape when results show one, and the
//! setup's symbols) is framed with [`fieldcraft_render::Camera::fit_in`] in the part of the
//! viewport the overlays (results legend, selection bar, orientation gizmo, navigation bar) leave
//! free, with a margin, keeping the direction of view. The view frames itself
//! ([`Reframe`]) when another model, sample or design is opened ([`fieldcraft_engine::Session::opened`];
//! the same design opened again after an edit keeps the camera) and when the first model content
//! appears (home view), and when results come up, another step or mode is shown or the viewport
//! is resized with part of the model out of the free part (a resize only when the model was
//! framed before it).
//! Fit, home and the standard views frame on request.

use egui::Rect;
use fieldcraft_render::StandardView;

use crate::scene::Style;

/// The view a finite-volume result opens in: looking along its slab's normal from the normal's side, with the element
/// edges off (a one-cell-deep mesh's edges draw over its two faces). `None` for a 3D result, which keeps its view.
pub fn opening_view(normal: Option<[f64; 3]>) -> Option<(StandardView, Style)> {
    let [x, y, z] = normal?;
    let view = if z.abs() >= x.abs() && z.abs() >= y.abs() {
        if z >= 0.0 { StandardView::Top } else { StandardView::Bottom }
    } else if x.abs() >= y.abs() {
        if x >= 0.0 { StandardView::Right } else { StandardView::Left }
    } else if y >= 0.0 {
        StandardView::Back
    } else {
        StandardView::Front
    };
    Some((view, Style::Shaded))
}

/// A framing the viewport does when it next draws, once it knows its size and its overlays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reframe {
    /// Frame the model only if part of it is out of the free part (results coming up).
    IfOffscreen,
    /// Frame the model, keeping the direction of view.
    Fit,
    /// The home view: isometric, framed (a model opened).
    Home,
}

impl Reframe {
    /// Two requests make the stronger one.
    pub fn merge(a: Option<Reframe>, b: Reframe) -> Option<Reframe> {
        Some(a.map_or(b, |a| a.max(b)))
    }
}

/// After a resize or another step or mode shown, the frames in which the view checks again that
/// the model is not cut off: the overlays (legend, selection bar) take their new size a frame or
/// two later.
pub const RECHECK_FRAMES: u8 = 3;

/// The free part of `view`, as fractions `[x0, y0, x1, y1]` of the view's width and height: of
/// the rectangles no overlay covers (their sides on the view's and the overlays' edges), the one
/// that holds the largest box shaped like the view itself, so a part framed there is as large as
/// the panels allow (fork prototype: the earlier pick cut overlays one by one, largest first, and a
/// widened legend beside a tall panel left a thin strip at the bottom). Overlays outside the view
/// are ignored; at most [`MAX_OVERLAYS`] are looked at, the largest.
pub fn free_part(view: Rect, overlays: &[Rect]) -> [f64; 4] {
    if !(view.width() > 1.0 && view.height() > 1.0) {
        return fieldcraft_render::FULL_VIEW;
    }
    let mut sorted: Vec<Rect> = overlays.iter().map(|o| o.intersect(view)).filter(|o| o.is_positive()).collect();
    sorted.sort_by(|a, b| b.area().total_cmp(&a.area()));
    sorted.truncate(MAX_OVERLAYS);
    let mut xs: Vec<f32> = vec![view.left(), view.right()];
    let mut ys: Vec<f32> = vec![view.top(), view.bottom()];
    for o in &sorted {
        xs.extend([o.left(), o.right()]);
        ys.extend([o.top(), o.bottom()]);
    }
    xs.sort_by(f32::total_cmp);
    xs.dedup();
    ys.sort_by(f32::total_cmp);
    ys.dedup();
    let aspect = view.width() / view.height();
    // The height of the largest box of the view's shape that fits.
    let fits = |r: &Rect| (r.width() / aspect).min(r.height());
    let mut free = view;
    let mut best = -1.0f32;
    for (i, &x0) in xs.iter().enumerate() {
        for &x1 in xs.iter().skip(i + 1) {
            for (j, &y0) in ys.iter().enumerate() {
                for &y1 in ys.iter().skip(j + 1) {
                    let r = Rect::from_min_max(egui::pos2(x0, y0), egui::pos2(x1, y1));
                    let size = fits(&r);
                    if size <= best || sorted.iter().any(|o| o.intersect(r).is_positive()) {
                        continue;
                    }
                    (best, free) = (size, r);
                }
            }
        }
    }
    let (w, h) = (f64::from(view.width()), f64::from(view.height()));
    [
        f64::from(free.left() - view.left()) / w,
        f64::from(free.top() - view.top()) / h,
        f64::from(free.right() - view.left()) / w,
        f64::from(free.bottom() - view.top()) / h,
    ]
}

/// The overlays [`free_part`] looks at, the largest: the viewport's cards, bars and legend are about
/// ten.
const MAX_OVERLAYS: usize = 16;

#[cfg(test)]
mod tests {
    /// A one-cell-deep result opens looking along its normal with the edges off; a 3D result keeps its view.
    #[test]
    fn a_slab_opens_along_its_normal_without_edges() {
        assert_eq!(opening_view(Some([0.0, 0.0, 1.0])), Some((StandardView::Top, Style::Shaded)));
        assert_eq!(opening_view(Some([0.0, 0.0, -1.0])), Some((StandardView::Bottom, Style::Shaded)));
        assert_eq!(opening_view(Some([0.0, -1.0, 0.0])), Some((StandardView::Front, Style::Shaded)));
        assert_eq!(opening_view(None), None);
    }

    use egui::{pos2, vec2};

    use super::*;

    fn close(a: [f64; 4], b: [f64; 4]) -> bool {
        a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-6)
    }

    #[test]
    fn overlays_are_cut_off_along_their_cheapest_side() {
        let view = Rect::from_min_size(pos2(250.0, 126.0), vec2(1000.0, 600.0));
        assert!(close(free_part(view, &[]), fieldcraft_render::FULL_VIEW));
        // A legend column on the left: the free part is right of it.
        let legend = Rect::from_min_size(pos2(262.0, 138.0), vec2(170.0, 295.0));
        let f = free_part(view, &[legend]);
        assert!(close(f, [0.182, 0.0, 1.0, 1.0]), "{f:?}");
        // With the navigation bar (bottom centre) and the gizmo (top right) too.
        let nav = Rect::from_center_size(pos2(750.0, 704.0), vec2(220.0, 30.0));
        let gizmo = Rect::from_center_size(pos2(1182.0, 194.0), vec2(116.0, 116.0));
        let f = free_part(view, &[legend, nav, gizmo]);
        let at = |f: [f64; 4]| {
            Rect::from_min_max(
                pos2(250.0 + 1000.0 * f[0] as f32, 126.0 + 600.0 * f[1] as f32),
                pos2(250.0 + 1000.0 * f[2] as f32, 126.0 + 600.0 * f[3] as f32),
            )
        };
        let r = at(f).shrink(0.01);
        assert!([legend, nav, gizmo].iter().all(|o| !o.intersect(r).is_positive()), "{f:?}");
        assert!(f[0] >= 0.182 - 1e-9, "right of the legend: {f:?}");
        // A widened legend beside a tall panel on the right: the free part stays beside the
        // legend, not a thin strip under everything (what a mode's legend did).
        // The window's overlays with a mode shown (measured, a 1500 × 940 window).
        let window = Rect::from_min_max(pos2(0.0, 34.0), pos2(1500.0, 940.0));
        let r = |x0: f32, y0: f32, x1: f32, y1: f32| Rect::from_min_max(pos2(x0, y0), pos2(x1, y1));
        let shown = [
            r(1100.0, 175.0, 1216.0, 291.0),
            r(584.0, 837.0, 916.0, 877.0),
            r(7.0, 41.0, 95.0, 158.0),
            r(102.0, 41.0, 1493.0, 158.0),
            r(7.0, 165.0, 227.0, 513.0),
            r(1233.0, 165.0, 1493.0, 837.0),
            r(7.0, 891.0, 1493.0, 933.0),
            r(246.0, 177.0, 519.8, 473.0),
            r(557.0, 175.0, 943.3, 211.0),
        ];
        let f = free_part(window, &shown);
        assert!(f[0] > 0.34 && f[1] < 0.3 && f[3] > 0.88, "beside the legend, the full free height: {f:?}");
        // An overlay outside the view, or an empty view, changes nothing.
        assert!(close(free_part(view, &[Rect::from_min_size(pos2(0.0, 0.0), vec2(100.0, 100.0))]), fieldcraft_render::FULL_VIEW));
        assert!(close(free_part(Rect::NOTHING, &[legend]), fieldcraft_render::FULL_VIEW));
    }

    #[test]
    fn the_stronger_request_wins() {
        assert_eq!(Reframe::merge(None, Reframe::IfOffscreen), Some(Reframe::IfOffscreen));
        assert_eq!(Reframe::merge(Some(Reframe::Home), Reframe::IfOffscreen), Some(Reframe::Home));
        assert_eq!(Reframe::merge(Some(Reframe::Fit), Reframe::Home), Some(Reframe::Home));
    }
}
