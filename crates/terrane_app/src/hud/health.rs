//! The vitals row above the hotbar: three glass panels across the hotbar's width. On the left, a bar at 40% of the
//! width (health, red); in the middle, a counter with no bar for the value that is left over (defence, green); on the
//! right, a bar at 40%, aligned to the hotbar's right edge (mana, aqua). Each panel is the hotbar's own back panel, so
//! the three match it.
//!
//! This file only draws. The caller reads the numbers and picks each icon and colour.

use egui::{pos2, vec2, Align2, Area, Color32, Context, Id, Painter, Rect, Sense};

use super::body;
use super::hotbar::{self, back_rect, Look};
use crate::menu::sprite::{draw_mono, Grid};

/// The row's full height, glass included. The bars sit inside it with the label beside them.
pub const PANEL_H: f32 = 34.0;
/// The gap between the vitals row and the hotbar panel it sits above, and between its panels.
pub const GAP: f32 = 8.0;
/// Each bar panel's share of the hotbar's width (before the gap it gives up to the counter).
const BAR_SHARE: f32 = 0.40;
/// The middle counter's share of the width.
const MID_SHARE: f32 = 0.20;
/// The bar's height and its sharp corner cut.
const BAR_H: f32 = 12.0;
const BAR_CUT: f32 = 2.0;
/// The label's width on the right of a bar panel.
const LABEL_W: f32 = 74.0;
/// The label's text colour and the bar's outline colour (the cream and the stroke blue of the shared look).
const LABEL: [u8; 3] = [0xF4, 0xEB, 0xD0];
const OUTLINE: [u8; 3] = [0x7D, 0x82, 0xA8];
/// The icon's pixel scale, and the counter's number size.
const ICON_PX: f32 = 1.5;
const COUNT_SIZE: f32 = 15.0;

/// A bar with its value, icon and colours: the fill, its lighter top edge, and the dark trough it sits in.
pub struct Bar {
    pub current: f32,
    pub max: f32,
    pub icon: &'static Grid,
    pub fill: [u8; 3],
    pub fill_hi: [u8; 3],
    pub trough: [u8; 3],
}

/// A value shown as a number with its icon and no bar, in one colour.
pub struct Counter {
    pub value: f32,
    pub icon: &'static Grid,
    pub colour: [u8; 3],
}

/// The vitals row's three rectangles above the hotbar: the left bar, the middle counter and the right bar.
pub fn row_rects(hotbar_panel: Rect) -> [Rect; 3] {
    let top = hotbar_panel.top() - GAP - PANEL_H;
    let bottom = hotbar_panel.top() - GAP;
    let width = hotbar_panel.width();
    // The counter is exactly its share of the width; the two gaps come out of the bars, so the row still spans the
    // hotbar with 40% on each side.
    let mid_w = width * MID_SHARE;
    let bar_w = width * BAR_SHARE - GAP;
    let left = Rect::from_min_max(
        pos2(hotbar_panel.left(), top),
        pos2(hotbar_panel.left() + bar_w, bottom),
    );
    let mid_left = left.right() + GAP;
    let middle = Rect::from_min_max(pos2(mid_left, top), pos2(mid_left + mid_w, bottom));
    let right = Rect::from_min_max(
        pos2(hotbar_panel.right() - bar_w, top),
        pos2(hotbar_panel.right(), bottom),
    );
    [left, middle, right]
}

/// Draws the vitals row above the hotbar: `left` and `right` are bars, `middle` is a counter.
pub fn show(
    ctx: &Context,
    hotbar_panel: Rect,
    left: Bar,
    middle: Counter,
    right: Bar,
    look: &Look,
) {
    let [lr, mr, rr] = row_rects(hotbar_panel);
    let area = Rect::from_min_max(lr.min, rr.max);
    Area::new(Id::new("hud_vitals"))
        .fixed_pos(area.min)
        .interactable(false)
        .fade_in(false)
        .show(ctx, |ui| {
            let (_, _) = ui.allocate_exact_size(area.size(), Sense::hover());
            let p = ui.painter().clone();
            for panel in [lr, mr, rr] {
                hotbar::back_panel(ui.ctx(), &p, back_rect_inverse(panel), look);
            }
            paint_bar(&p, lr, &left);
            paint_counter(&p, mr, &middle);
            paint_bar(&p, rr, &right);
        });
}

/// The bar rectangle whose back panel is `panel`: `panel` shrunk by the hotbar's padding, which `back_rect` adds.
fn back_rect_inverse(panel: Rect) -> Rect {
    let zero = Rect::from_center_size(panel.center(), vec2(0.0, 0.0));
    let pad = back_rect(zero).size() / 2.0;
    panel.shrink2(pad)
}

fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// A bar panel: the icon on the left, the bar, and `current/max` on the glass to the right.
fn paint_bar(p: &Painter, panel: Rect, bar: &Bar) {
    let fraction = if bar.max > 0.0 {
        (bar.current / bar.max).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let inner = panel.shrink2(vec2(14.0, 9.0));
    draw_mono(
        p,
        bar.icon,
        bar.fill,
        pos2(inner.left(), inner.center().y - 6.0 * ICON_PX),
        ICON_PX,
    );
    let bar_left = inner.left() + 26.0;
    let bar_right = inner.right() - LABEL_W;
    let rect = Rect::from_min_max(
        pos2(bar_left, inner.center().y - BAR_H / 2.0),
        pos2(bar_right, inner.center().y + BAR_H / 2.0),
    );
    // The trough, the fill, its light top edge, then the outline.
    crate::menu::plate::fill_bevel(p, rect, BAR_CUT, rgb(bar.trough));
    let fill = Rect::from_min_max(
        rect.min,
        pos2(rect.left() + rect.width() * fraction, rect.bottom()),
    );
    if fill.width() > 0.0 {
        crate::menu::plate::fill_bevel(p, fill, BAR_CUT, rgb(bar.fill));
        p.line_segment(
            [
                fill.left_top() + vec2(BAR_CUT, 1.0),
                pos2(fill.right() - BAR_CUT, fill.top() + 1.0),
            ],
            egui::Stroke::new(1.0_f32, rgb(bar.fill_hi)),
        );
    }
    crate::menu::plate::stroke_bevel(p, rect, BAR_CUT, rgb(OUTLINE));
    p.text(
        pos2(inner.right(), inner.center().y),
        Align2::RIGHT_CENTER,
        format!("{:.0}/{:.0}", bar.current, bar.max),
        body(13.0),
        rgb(LABEL),
    );
}

/// A counter panel: the icon and the value, centred on the glass, in the counter's colour. No bar.
fn paint_counter(p: &Painter, panel: Rect, counter: &Counter) {
    let inner = panel.shrink2(vec2(6.0, 9.0));
    let c = inner.center();
    let icon_w = 12.0 * ICON_PX;
    let gap = 6.0;
    let text = format!("{:.0}", counter.value);
    let text_w = p
        .layout_no_wrap(text.clone(), body(COUNT_SIZE), Color32::WHITE)
        .size()
        .x;
    let x0 = c.x - (icon_w + gap + text_w) / 2.0;
    draw_mono(
        p,
        counter.icon,
        counter.colour,
        pos2(x0, c.y - 6.0 * ICON_PX),
        ICON_PX,
    );
    p.text(
        pos2(x0 + icon_w + gap, c.y),
        Align2::LEFT_CENTER,
        text,
        body(COUNT_SIZE),
        rgb(counter.colour),
    );
}
