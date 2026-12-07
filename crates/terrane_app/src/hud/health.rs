//! The health bar above the hotbar: a glass panel the hotbar's width, with the heart, a sharp-bevel red bar inside, and
//! the `current/max` label on the glass beside the bar. The panel is the hotbar's own back panel, so the two match.

use egui::{pos2, vec2, Align2, Area, Color32, Context, Id, Painter, Rect, Sense};

use super::body;
use super::hotbar::{self, back_rect, Look};
use crate::menu::sprite::{Grid, Palette};

/// The label's text colour and the bar's outline colour (the cream and the stroke blue of the shared look).
const LABEL: [u8; 3] = [0xF4, 0xEB, 0xD0];
const OUTLINE: [u8; 3] = [0x7D, 0x82, 0xA8];

/// The panel's full height, glass included. The bar sits inside it with the label beside it.
pub const PANEL_H: f32 = 34.0;
/// The gap between the health panel and the hotbar panel above which it sits.
pub const GAP: f32 = 8.0;
/// The bar's height and its sharp corner cut.
const BAR_H: f32 = 12.0;
const BAR_CUT: f32 = 2.0;
/// The label's width on the right of the glass.
const LABEL_W: f32 = 74.0;
/// The bar's red, and the trough it sits in.
const RED: [u8; 3] = [0xD8, 0x3A, 0x3A];
const RED_HI: [u8; 3] = [0xF0, 0x7A, 0x6A];
const RED_LO: [u8; 3] = [0x7A, 0x14, 0x18];

/// The health panel's rectangle: the hotbar panel's width, sitting above it.
pub fn panel_rect(hotbar_panel: Rect) -> Rect {
    Rect::from_min_max(
        pos2(hotbar_panel.left(), hotbar_panel.top() - GAP - PANEL_H),
        pos2(hotbar_panel.right(), hotbar_panel.top() - GAP),
    )
}

/// What the health panel shows: the value pair, the heart's pixel art and its colours. The caller picks these, so this
/// file only draws.
pub struct Heart {
    pub current: f32,
    pub max: f32,
    pub grid: &'static Grid,
    pub palette: Palette,
}

/// Draws the health panel above the hotbar.
pub fn show(ctx: &Context, hotbar_panel: Rect, heart: Heart, look: &Look) {
    let panel = panel_rect(hotbar_panel);
    let Heart {
        current,
        max,
        grid,
        palette,
    } = heart;
    let max = max.max(0.0);
    let fraction = if max > 0.0 {
        (current / max).clamp(0.0, 1.0)
    } else {
        0.0
    };
    Area::new(Id::new("hud_health"))
        .fixed_pos(panel.min)
        .interactable(false)
        .fade_in(false)
        .show(ctx, |ui| {
            let (_, _) = ui.allocate_exact_size(panel.size(), Sense::hover());
            let p = ui.painter().clone();
            // The same back panel as the hotbar: its rectangle is the bar grown by the hotbar's padding.
            let inner = back_rect_inverse(panel);
            hotbar::back_panel(ui.ctx(), &p, inner, look);
            paint_contents(&p, panel, fraction, current, max, grid, palette);
        });
}

/// The bar rectangle whose back panel is `panel`: `panel` shrunk by the hotbar's padding, which `back_rect` adds.
fn back_rect_inverse(panel: Rect) -> Rect {
    let zero = Rect::from_center_size(panel.center(), vec2(0.0, 0.0));
    let pad = back_rect(zero).size() / 2.0;
    panel.shrink2(pad)
}

#[allow(clippy::too_many_arguments)]
fn paint_contents(
    p: &Painter,
    panel: Rect,
    fraction: f32,
    current: f32,
    max: f32,
    grid: &Grid,
    palette: Palette,
) {
    let inner = panel.shrink2(vec2(14.0, 9.0));
    // The heart, at the same pixel size the tooltips use.
    let heart_x = inner.left();
    let heart_y = inner.center().y - 9.0;
    crate::menu::sprite::draw(p, grid, palette, pos2(heart_x, heart_y), 1.5, false);
    // The bar: a dark sharp-cut trough, the red fill, a light top edge and a dark bottom edge.
    let bar_left = heart_x + 26.0;
    let bar_right = inner.right() - LABEL_W;
    let bar = Rect::from_min_max(
        pos2(bar_left, inner.center().y - BAR_H / 2.0),
        pos2(bar_right, inner.center().y + BAR_H / 2.0),
    );
    crate::menu::plate::fill_bevel(
        p,
        bar,
        BAR_CUT,
        Color32::from_rgb(RED_LO[0], RED_LO[1], RED_LO[2]),
    );
    let fill = Rect::from_min_max(
        bar.min,
        pos2(bar.left() + bar.width() * fraction, bar.bottom()),
    );
    if fill.width() > 0.0 {
        crate::menu::plate::fill_bevel(p, fill, BAR_CUT, Color32::from_rgb(RED[0], RED[1], RED[2]));
        p.line_segment(
            [
                fill.left_top() + vec2(BAR_CUT, 1.0),
                pos2(fill.right() - BAR_CUT, fill.top() + 1.0),
            ],
            egui::Stroke::new(1.0_f32, Color32::from_rgb(RED_HI[0], RED_HI[1], RED_HI[2])),
        );
    }
    crate::menu::plate::stroke_bevel(
        p,
        bar,
        BAR_CUT,
        Color32::from_rgb(OUTLINE[0], OUTLINE[1], OUTLINE[2]),
    );
    // The label sits on the glass, to the right of the bar.
    p.text(
        pos2(inner.right(), inner.center().y),
        Align2::RIGHT_CENTER,
        format!("{current:.0}/{max:.0}"),
        body(13.0),
        Color32::from_rgb(LABEL[0], LABEL[1], LABEL[2]),
    );
}
