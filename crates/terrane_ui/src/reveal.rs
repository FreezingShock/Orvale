//! Reveals: how each element of a surface comes in when it opens, and how each word of its text does.
//!
//! One rule for every menu, panel, inventory and book page. A surface has a progress value `p` (0 hidden to 1
//! shown), taken from its `motion::Tween` or spring. Each element in it is a `Beat` at its own place in the order:
//! it fades in (`alpha`) and rises a few pixels into place (`rise`), on the stagger from `motion::stagger`. Text is
//! revealed word by word with the same rule (`words`), so a heading or a label comes in as it is read.
//!
//! The pieces:
//! - `Beat` and `beat`: one element's alpha and rise at progress `p`, for item `index` of `count`.
//! - `Cascade`: the same, for a whole list, so a page takes `p` once and asks for each item by index.
//! - `element`: runs a block of egui widgets with a `Beat` applied. The rise is a visual transform, so the layout does
//!   not move while it plays (the widgets keep their places; only what is painted shifts).
//! - `words`: paints a line of text one word at a time, each with its own `Beat`.
//!
//! Pure drawing helpers over egui. No game names, no game text: the caller passes the text and the progress.
//! At rest (`p` = 1) every beat is `Beat::SHOWN`, so a settled surface costs nothing extra beyond the transform
//! check, and nothing here asks for a repaint: the caller does that only while its progress is moving.

use egui::emath::TSTransform;
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Ui, Vec2};
use std::sync::Arc;

use crate::motion;

/// How far, in points, an element rises into place as it fades in. Small on purpose: a lift, not a slide.
pub const RISE: f32 = 8.0;

/// How far a line of text rises into place. Text moves less than boxes, so it lifts a little less.
pub const TEXT_RISE: f32 = 5.0;

/// One element's place in a reveal: how opaque it is (0 to 1) and how far below its place it still is, in points
/// (0 when it has arrived).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beat {
    pub alpha: f32,
    pub rise: f32,
}

impl Beat {
    /// The element at rest: fully shown, in place.
    pub const SHOWN: Beat = Beat {
        alpha: 1.0,
        rise: 0.0,
    };

    /// The same beat, for an element that should be drawn with `alpha` times its own opacity.
    pub fn times(self, alpha: f32) -> Beat {
        Beat {
            alpha: self.alpha * alpha.clamp(0.0, 1.0),
            rise: self.rise,
        }
    }
}

/// Item `index` of `count`, at progress `p` (0 to 1), rising `rise` points. The stagger in `motion` means each item
/// starts a little after the one before it and every item lands exactly when `p` reaches 1.
pub fn beat(p: f32, index: usize, count: usize, rise: f32) -> Beat {
    let e = motion::stagger(index, count, p.clamp(0.0, 1.0));
    Beat {
        alpha: e,
        rise: (1.0 - e) * rise,
    }
}

/// A list of items sharing one progress, so a surface asks for each item by its index.
#[derive(Clone, Copy, Debug)]
pub struct Cascade {
    p: f32,
    count: usize,
    rise: f32,
}

impl Cascade {
    /// `count` items at progress `p`, each rising `rise` points.
    pub fn new(p: f32, count: usize, rise: f32) -> Cascade {
        Cascade {
            p: p.clamp(0.0, 1.0),
            count: count.max(1),
            rise,
        }
    }

    /// The beat for item `index`. An index past the count shares the last item's beat, so a list that is longer
    /// than it was counted still lands together at the end and never sticks half-shown.
    pub fn at(&self, index: usize) -> Beat {
        beat(self.p, index.min(self.count - 1), self.count, self.rise)
    }

    /// True while some item is still on its way in: the caller asks for a repaint only then.
    pub fn moving(&self) -> bool {
        self.p > 0.0 && self.p < 1.0
    }
}

/// Run `add` with `b` applied to everything it paints: the content fades by `b.alpha` and shifts down by `b.rise`.
/// The shift is visual only (`with_visual_transform`), so the layout around it does not change while it plays.
pub fn element<R>(ui: &mut Ui, b: Beat, add: impl FnOnce(&mut Ui) -> R) -> R {
    if b == Beat::SHOWN {
        return add(ui);
    }
    ui.with_visual_transform(
        TSTransform::from_translation(Vec2::new(0.0, b.rise)),
        |ui| {
            ui.multiply_opacity(b.alpha);
            add(ui)
        },
    )
    .inner
}

/// Paint `text` as one line, anchored at `at` with `anchor`, one word at a time. Word `i` of `n` comes in on its own
/// beat of `p` (see `beat`) and rises `TEXT_RISE` points. The words keep their spacing whatever their progress, so
/// the line does not reflow while it plays. Returns the rectangle of the whole line at rest.
pub fn words(
    painter: &Painter,
    at: Pos2,
    anchor: Align2,
    text: &str,
    font: FontId,
    color: Color32,
    p: f32,
) -> Rect {
    let parts: Vec<&str> = text.split_whitespace().collect();
    let galleys: Vec<Arc<egui::Galley>> = parts
        .iter()
        .map(|w| painter.layout_no_wrap((*w).to_owned(), font.clone(), color))
        .collect();
    if galleys.is_empty() {
        return Rect::from_min_size(at, Vec2::ZERO);
    }
    let space = painter.layout_no_wrap(" ".to_owned(), font, color).size().x;
    let n = galleys.len();
    let width: f32 = galleys.iter().map(|g| g.size().x).sum::<f32>() + space * (n as f32 - 1.0);
    let height = galleys.iter().map(|g| g.size().y).fold(0.0_f32, f32::max);
    let rect = anchor.anchor_size(at, Vec2::new(width, height));
    let mut x = rect.left();
    for (i, g) in galleys.into_iter().enumerate() {
        let b = beat(p, i, n, TEXT_RISE);
        let w = g.size().x;
        let mut painter = painter.clone();
        painter.multiply_opacity(b.alpha);
        painter.galley(Pos2::new(x, rect.top() + b.rise), g, color);
        x += w + space;
    }
    rect
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_settled_surface_has_no_offset_or_fade() {
        for i in 0..12 {
            assert_eq!(beat(1.0, i, 12, RISE), Beat::SHOWN, "item {i}");
        }
    }

    #[test]
    fn a_hidden_surface_is_faded_and_lowered_for_every_item() {
        for i in 0..12 {
            let b = beat(0.0, i, 12, RISE);
            assert!(b.alpha.abs() < 1e-6, "item {i} visible at 0");
            assert!((b.rise - RISE).abs() < 1e-6, "item {i} not lowered at 0");
        }
    }

    #[test]
    fn items_come_in_in_order_and_rise_less_as_they_arrive() {
        let p = 0.4;
        let mut last = f32::MAX;
        for i in 0..8 {
            let b = beat(p, i, 8, RISE);
            assert!(b.alpha <= last + 1e-6, "item {i} ahead of the one before");
            assert!(b.rise >= 0.0 && b.rise <= RISE);
            last = b.alpha;
        }
    }

    #[test]
    fn a_cascade_reports_motion_only_between_its_ends() {
        assert!(!Cascade::new(0.0, 4, RISE).moving());
        assert!(!Cascade::new(1.0, 4, RISE).moving());
        assert!(Cascade::new(0.5, 4, RISE).moving());
    }

    #[test]
    fn an_index_past_the_count_lands_with_the_last_item() {
        let c = Cascade::new(1.0, 3, RISE);
        assert_eq!(c.at(7), Beat::SHOWN);
        let early = Cascade::new(0.1, 3, RISE);
        assert_eq!(
            early.at(9),
            early.at(2),
            "a long list must not stick half shown"
        );
    }

    #[test]
    fn times_multiplies_the_fade_and_keeps_the_rise() {
        let b = Beat {
            alpha: 0.5,
            rise: 3.0,
        }
        .times(0.5);
        assert!((b.alpha - 0.25).abs() < 1e-6);
        assert_eq!(b.rise, 3.0);
    }
}
