//! The vitals row above the hotbar: three glass panels across the hotbar's width. On the left, a bar at 40% of the
//! width (health, red); in the middle, a counter with no bar for the value that is left over (defence, green); on the
//! right, a bar at 40%, aligned to the hotbar's right edge (mana, aqua). Each panel is the hotbar's own back panel, so
//! the three match it.
//!
//! This file only draws. The caller reads the numbers and picks each icon and colour.

use egui::{pos2, vec2, Align2, Area, Color32, Context, Id, Painter, Rect, Sense};

use super::hotbar::{self, back_rect, Look};
use crate::menu::sprite::{draw_mono, Mono};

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
/// The frame's width around the trough, and the gap between the bar and its value label.
const BAR_EDGE: f32 = 1.5;
const LABEL_GAP: f32 = 8.0;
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
    pub icon: &'static Mono,
    pub fill: [u8; 3],
    pub fill_hi: [u8; 3],
    pub fill_lo: [u8; 3],
    pub trough: [u8; 3],
    /// 0 to 1: how much the fill is lit toward white (a hit just landed).
    pub flash: f32,
}

/// A value shown as a number with its icon and no bar, in one colour.
pub struct Counter {
    pub value: f32,
    pub icon: &'static Mono,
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
    Area::new(Id::unique("hud_vitals"))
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

/// The breath bar: one bar panel of its own, at `panel` (`stack::breath`).
pub fn show_breath(ctx: &Context, panel: Rect, bar: Bar, look: &Look) {
    Area::new(Id::unique("hud_breath"))
        .fixed_pos(panel.min)
        .interactable(false)
        .fade_in(false)
        .show(ctx, |ui| {
            let (_, _) = ui.allocate_exact_size(panel.size(), Sense::hover());
            let p = ui.painter().clone();
            hotbar::back_panel(ui.ctx(), &p, back_rect_inverse(panel), look);
            paint_bar(&p, panel, &bar);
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

/// A bar panel, drawn as the sprint bar is: a sharp bevelled frame, a dark trough, a lit top band, a body, a shaded
/// foot and a bright tip at the fill's end, with quarter dividers as inset gaps. The value label sits just past the
/// bar, so the bar runs close to its number.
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
        lit(bar.fill, bar.flash),
        pos2(
            inner.left(),
            inner.center().y - bar.icon.len() as f32 * 0.5 * ICON_PX,
        ),
        ICON_PX,
    );
    let label = format!("{:.0}/{:.0}", bar.current, bar.max);
    let label_w = crate::menu::look::digits_width(p, &label, 13.0, rgb(LABEL));
    let bar_left = inner.left() + 26.0;
    let bar_right = inner.right() - label_w - LABEL_GAP;
    let rect = Rect::from_min_max(
        pos2(bar_left, inner.center().y - BAR_H / 2.0),
        pos2(bar_right, inner.center().y + BAR_H / 2.0),
    );
    // A drop shadow under the frame, then the frame, then the trough inside it.
    let frame = rect.expand(BAR_EDGE);
    crate::menu::plate::fill_bevel(
        p,
        frame.translate(vec2(0.0, 2.0)),
        BAR_CUT + 1.0,
        Color32::from_rgba_unmultiplied(0x08, 0x06, 0x10, 0x90),
    );
    crate::menu::plate::fill_bevel(p, frame, BAR_CUT + 1.0, rgb(OUTLINE));
    crate::menu::plate::fill_bevel(p, rect, BAR_CUT, rgb(bar.trough));
    // The fill: a lit top band, the body, a shaded foot and a bright tip where it ends.
    let fill_w = rect.width() * fraction;
    if fill_w > 0.5 {
        let fill = Rect::from_min_max(rect.min, pos2(rect.left() + fill_w, rect.bottom()));
        crate::menu::plate::fill_bevel(p, fill, BAR_CUT, rgb(bar.fill));
        let band = Rect::from_min_max(fill.min, pos2(fill.right(), fill.top() + BAR_H * 0.3));
        p.rect_filled(band, 0.0, rgb(bar.fill_hi).gamma_multiply(0.8));
        let foot = Rect::from_min_max(pos2(fill.left(), fill.top() + BAR_H * 0.78), fill.max);
        p.rect_filled(foot, 0.0, rgb(bar.fill_lo));
        let tip = Rect::from_min_max(pos2(fill.right() - 2.0, fill.top()), fill.max);
        p.rect_filled(tip, 0.0, rgb(bar.fill_hi));
    }
    // Quarter dividers: short inset gaps in the trough, not full-height lines.
    for q in [0.25, 0.5, 0.75] {
        let x = rect.left() + rect.width() * q;
        let gap = Rect::from_min_max(
            pos2(x - 0.75, rect.top() + 2.5),
            pos2(x + 0.75, rect.bottom() - 2.5),
        );
        p.rect_filled(gap, 0.0, rgb(bar.trough).gamma_multiply(0.9));
    }
    crate::menu::look::paint_digits(
        p,
        pos2(bar_right + LABEL_GAP, inner.center().y),
        Align2::LEFT_CENTER,
        &label,
        13.0,
        rgb(LABEL),
    );
}

/// A counter panel: the icon and the value, centred on the glass, in the counter's colour. No bar.
fn paint_counter(p: &Painter, panel: Rect, counter: &Counter) {
    let inner = panel.shrink2(vec2(6.0, 9.0));
    let c = inner.center();
    let icon_w = counter.icon.len() as f32 * ICON_PX;
    let gap = 6.0;
    let text = format!("{:.0}", counter.value);
    let text_w = crate::menu::look::digits_width(p, &text, COUNT_SIZE, Color32::WHITE);
    let x0 = c.x - (icon_w + gap + text_w) / 2.0;
    draw_mono(
        p,
        counter.icon,
        counter.colour,
        pos2(x0, c.y - counter.icon.len() as f32 * 0.5 * ICON_PX),
        ICON_PX,
    );
    crate::menu::look::paint_digits(
        p,
        pos2(x0 + icon_w + gap, c.y),
        Align2::LEFT_CENTER,
        &text,
        COUNT_SIZE,
        rgb(counter.colour),
    );
}

/// The fill colour lifted toward white by `flash` (0 keeps it, 1 is half white).
fn lit(c: [u8; 3], flash: f32) -> [u8; 3] {
    let k = flash.clamp(0.0, 1.0) * 0.5;
    c.map(|v| (v as f32 + (255.0 - v as f32) * k).round() as u8)
}
