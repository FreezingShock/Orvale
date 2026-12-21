//! The strip above the hotbar, in one place: the vitals row (health, defence, mana), the shift bar (sprint stamina),
//! and the equipped item's title.
//!
//! Each piece used to measure its own offset from the hotbar, so the title and the vitals row sat on top of each
//! other. Every height and side now comes from this file. Positions are egui points, and the frame's own quads (the
//! shift bar) convert them with `pixels_per_point`, so the two painters cannot disagree.
//!
//! The shift bar has two places (`Placement`), picked in Options > Interface > Shift bar. `Stack` is the default;
//! `hud_shift_beside` captures the other.

use std::sync::atomic::{AtomicU8, Ordering};

use egui::{pos2, Rect};

use super::health;

/// The gap between the vitals row and the hotbar, and between the rows of the stack.
pub const GAP: f32 = health::GAP;
/// The shift bar's outer thickness, its border included (the chip is this square).
pub const SLOT: f32 = 16.0;
/// The shift bar's inner length: across the stack, and up the side when it sits beside the hotbar.
pub const STACK_LEN: f32 = 260.0;
pub const SIDE_LEN: f32 = 120.0;
/// The gap between a side bar and the hotbar's left edge.
pub const SIDE_GAP: f32 = 14.0;

/// Where the shift bar sits.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Placement {
    /// A bar in the strip, between the vitals row and the item title. The title moves up to make room.
    Stack = 0,
    /// A tall bar at the hotbar's left end, filling up from the bottom.
    Beside = 1,
}

/// The placement a new install gets (Options > Interface > Shift bar).
pub const DEFAULT: Placement = Placement::Stack;

static PLACEMENT: AtomicU8 = AtomicU8::new(0);

/// Sets the placement the frame draws now. The capture sets it for each preset it runs.
pub fn set_placement(p: Placement) {
    PLACEMENT.store(p as u8, Ordering::Relaxed);
}

/// The placement in use this frame.
pub fn placement() -> Placement {
    match PLACEMENT.load(Ordering::Relaxed) {
        1 => Placement::Beside,
        _ => Placement::Stack,
    }
}

/// The placement the setting names: 0 is `Stack`, 1 is `Beside`.
pub fn from_setting(v: u8) -> Placement {
    if v == 1 {
        Placement::Beside
    } else {
        Placement::Stack
    }
}

/// The placement a capture preset asks for, or `None` for a preset that does not show the shift bar on its own.
pub fn preset_placement(name: &str) -> Option<Placement> {
    match name {
        "hud_shift_stack" | "hud_stack_all" => Some(Placement::Stack),
        "hud_shift_beside" => Some(Placement::Beside),
        _ => None,
    }
}

/// The top edge of the vitals row.
pub fn vitals_top(hotbar: Rect) -> f32 {
    hotbar.top() - GAP - health::PANEL_H
}

/// The vitals row: the three rectangles `health::row_rects` lays out above the hotbar.
pub fn vitals(hotbar: Rect) -> [Rect; 3] {
    health::row_rects(hotbar)
}

/// The breath panel: above the mana panel, at the hotbar's right edge, starting just past the shift bar's slot so
/// the two never cross.
pub fn breath(hotbar: Rect) -> Rect {
    let bottom = vitals_top(hotbar) - GAP;
    let left = hotbar.center().x + (STACK_LEN + 24.0) * 0.5 + GAP;
    Rect::from_min_max(
        pos2(left, bottom - health::PANEL_H),
        pos2(hotbar.right(), bottom),
    )
}

/// The shift bar's slot in the stack, as a rectangle. Only `Stack` reserves one.
pub fn stack_slot(hotbar: Rect, p: Placement) -> Option<Rect> {
    if p != Placement::Stack {
        return None;
    }
    let bottom = vitals_top(hotbar) - GAP;
    let half = (STACK_LEN + 24.0) * 0.5;
    Some(Rect::from_min_max(
        pos2(hotbar.center().x - half, bottom - SLOT),
        pos2(hotbar.center().x + half, bottom),
    ))
}

/// The bottom edge of the item title, in points from the top of the screen. The title sits just above the strip: above
/// the shift bar's slot when the bar is in the stack, and above the vitals row otherwise.
pub fn title_bottom(hotbar: Rect, p: Placement) -> f32 {
    match stack_slot(hotbar, p) {
        Some(slot) => slot.top() - GAP,
        None => vitals_top(hotbar) - GAP,
    }
}

/// The shift bar's own axis for a placement, or `None` for the ring, which is not a bar.
pub fn bar_axis(hotbar: Rect, p: Placement) -> Option<Axis> {
    match p {
        Placement::Stack => {
            // Along the axis the chip sits at -22..-6 and the frame at -2..len+2, so the whole span is centred on
            // the hotbar and the chip's left edge is at a = -22.
            let span = STACK_LEN + 24.0;
            let slot = stack_slot(hotbar, p)?;
            Some(Axis {
                vertical: false,
                a0: hotbar.center().x - span * 0.5 + 22.0,
                c0: slot.top() + 2.0,
            })
        }
        Placement::Beside => {
            // Along the axis the frame's bottom edge is at a = -2, so the bar's bottom edge lines up with the hotbar's
            // bottom edge and the bar rises from there, beside the hotbar's left end.
            Some(Axis {
                vertical: true,
                a0: hotbar.bottom() - 2.0,
                c0: hotbar.left() - SIDE_GAP - SLOT + 2.0,
            })
        }
    }
}

/// The length of the bar's inner trough for a placement.
pub fn bar_len(p: Placement) -> f32 {
    match p {
        Placement::Beside => SIDE_LEN,
        _ => STACK_LEN,
    }
}

/// A bar's own axis, in points. `a` runs along the bar from its start: a horizontal bar starts at its left end and runs
/// right; a vertical bar starts at its bottom and runs up. `c` runs across the bar, downwards or rightwards.
#[derive(Clone, Copy, Debug)]
pub struct Axis {
    pub vertical: bool,
    /// The point where `a` is 0, on the bar's axis (x for horizontal, y for vertical).
    pub a0: f32,
    /// The point where `c` is 0, across it (y for horizontal, x for vertical).
    pub c0: f32,
}

impl Axis {
    /// The point at (`a`, `c`), in points.
    pub fn pt(&self, a: f32, c: f32) -> [f32; 2] {
        if self.vertical {
            [self.c0 + c, self.a0 - a]
        } else {
            [self.a0 + a, self.c0 + c]
        }
    }

    /// The rectangle between `a0..a1` and `c0..c1`, as min and max corners in pixels (points times `ppp`).
    pub fn px_rect(&self, ppp: f32, a0: f32, a1: f32, c0: f32, c1: f32) -> ([f32; 2], [f32; 2]) {
        let p = self.pt(a0, c0);
        let q = self.pt(a1, c1);
        (
            [p[0].min(q[0]) * ppp, p[1].min(q[1]) * ppp],
            [p[0].max(q[0]) * ppp, p[1].max(q[1]) * ppp],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;

    /// The hotbar on a 1280 by 720 screen, in points: centred, 620 wide, 64 tall.
    fn hotbar720() -> Rect {
        Rect::from_min_size(pos2(330.0, 600.0), egui::vec2(620.0, 64.0))
    }

    fn title(hotbar: Rect, p: Placement) -> Rect {
        let bottom = title_bottom(hotbar, p);
        Rect::from_min_max(pos2(400.0, bottom - 30.0), pos2(880.0, bottom))
    }

    #[test]
    fn the_stack_has_one_gap_between_each_row_and_no_overlap() {
        let hb = hotbar720();
        let [left, mid, right] = vitals(hb);
        let slot = stack_slot(hb, Placement::Stack).expect("the stack reserves a slot");
        let t = title(hb, Placement::Stack);
        assert!((left.bottom() - (hb.top() - GAP)).abs() < 1e-4);
        assert!((slot.bottom() - (left.top() - GAP)).abs() < 1e-4);
        assert!((t.bottom() - (slot.top() - GAP)).abs() < 1e-4);
        for r in [left, mid, right] {
            assert!(!r.intersects(slot), "the shift bar overlaps the vitals row");
            assert!(!r.intersects(t), "the title overlaps the vitals row");
        }
        assert!(!t.intersects(slot));
    }

    #[test]
    fn the_breath_panel_clears_the_vitals_row_and_the_shift_bar() {
        let hb = hotbar720();
        let b = breath(hb);
        let slot = stack_slot(hb, Placement::Stack).expect("the stack reserves a slot");
        assert!(!b.intersects(slot));
        for r in vitals(hb) {
            assert!(!b.intersects(r));
        }
        assert!(b.width() > 120.0, "room for the icon, bar and number");
    }

    #[test]
    fn without_a_stack_slot_the_title_sits_on_the_vitals_row() {
        let hb = hotbar720();
        let [left, _, _] = vitals(hb);
        {
            let p = Placement::Beside;
            assert!(stack_slot(hb, p).is_none());
            assert!((title_bottom(hb, p) - (left.top() - GAP)).abs() < 1e-4);
        }
    }

    #[test]
    fn a_side_bar_stays_clear_of_the_hotbar_and_its_row() {
        let hb = hotbar720();
        let axis = bar_axis(hb, Placement::Beside).expect("a side bar has an axis");
        assert!(axis.vertical);
        let (min, max) = axis.px_rect(1.0, -2.0, bar_len(Placement::Beside) + 22.0, -2.0, 14.0);
        let side = Rect::from_min_max(pos2(min[0], min[1]), pos2(max[0], max[1]));
        assert!(side.right() <= hb.left() - SIDE_GAP + 1e-3);
        assert!(
            side.top() >= 0.0 && side.bottom() <= hb.bottom() + 1e-3,
            "{side:?}"
        );
        for r in vitals(hb) {
            assert!(!r.intersects(side));
        }
    }
}
