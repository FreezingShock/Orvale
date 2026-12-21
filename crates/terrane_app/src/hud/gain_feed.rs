//! The gain counter: what just reached the bag, as "+37 [icon]" stacked beside the crosshair. The number takes the item's
//! own colour and rolls up while a run of pickups goes on (a sweep through a field); the item's icon stands where its
//! name used to, hops on every gain and fades when the run stops. The data is the game's gain tally (`Hud::gains`);
//! this file only paints lines it is handed, with colours from its caller, so it names no game look.
use crate::menu::look::{digits_width, paint_digits};
use egui::{pos2, vec2, Align2, Color32, Context, Id, LayerId, Order, Rect, TextureHandle};

/// An RGB colour, as the game's palette gives them.
pub type Rgb = [u8; 3];

/// Colours and type sizes, filled in by the caller from the game's look.
#[derive(Clone, Copy)]
pub struct Look {
    pub size: f32,
}

/// One line to draw: the item's icon, the count to show now, its strength (1 held, 0 gone).
pub struct Line {
    /// The item's icon, baked by the caller.
    pub icon: TextureHandle,
    /// The number's colour: the item's rarity colour. Its outline is a darker shade of it.
    pub rarity: Rgb,
    /// The count on screen now (rolls up toward the real one).
    pub count: u32,
    pub strength: f32,
    /// 0 to 1: how fresh the last gain is (a short hop as the number grows).
    pub fresh: f32,
}

/// The outline's colour: the rarity colour darkened (never black, so it keeps its hue).
fn outline_colour(c: Rgb) -> Rgb {
    [
        (c[0] as f32 * 0.3) as u8,
        (c[1] as f32 * 0.3) as u8,
        (c[2] as f32 * 0.3) as u8,
    ]
}

/// A number in the pixel number face with a hard outline one font pixel thick: the outline colour eight times round,
/// then the fill on top.
fn stroked(p: &egui::Painter, at: egui::Pos2, text: &str, size: f32, fill: Rgb, fade: f32) -> f32 {
    let col = |c: Rgb, a: f32| Color32::from_rgba_unmultiplied(c[0], c[1], c[2], (a * 255.0) as u8);
    let width = digits_width(p, text, size, Color32::WHITE);
    // Two points at the usual size: twice the number face's font pixel, so the outline holds on bright ground.
    let t = (size / crate::menu::look::NUMBER_PIXEL_EM).round().max(1.0) * 2.0;
    let dark = col(outline_colour(fill), fade);
    for (dx, dy) in [
        (-1.0, -1.0),
        (0.0, -1.0),
        (1.0, -1.0),
        (-1.0, 0.0),
        (1.0, 0.0),
        (-1.0, 1.0),
        (0.0, 1.0),
        (1.0, 1.0),
    ] {
        paint_digits(
            p,
            at + vec2(dx * t, dy * t),
            Align2::LEFT_CENTER,
            text,
            size,
            dark,
        );
    }
    paint_digits(p, at, Align2::LEFT_CENTER, text, size, col(fill, fade));
    width
}

/// Draws `lines` (newest first) below and to the right of the crosshair. Nothing is drawn for an empty list.
pub fn show(ctx: &Context, lines: &[Line], look: &Look) {
    if lines.is_empty() {
        return;
    }
    let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("gain-feed")));
    let c = ctx.content_rect().center();
    let step = look.size * 1.4;
    for (i, l) in lines.iter().enumerate() {
        let rise = (1.0 - l.strength) * 8.0;
        let rank = if i == 0 { 1.0 } else { 0.85 };
        let y = c.y + 26.0 + step * i as f32 - rise;
        let fade = l.strength * if i == 0 { 1.0 } else { 0.75 };
        let num = format!("+{}", l.count);
        // The pixel face snaps to multiples of 11: 22 for the newest line, 22 for older ones too (they only fade).
        let size = 22.0;
        let hopy = 3.0 * l.fresh;
        let w = stroked(
            &painter,
            pos2(c.x + 30.0, y - hopy),
            &num,
            size,
            l.rarity,
            fade,
        );
        let r = Rect::from_min_size(pos2(c.x + 30.0, y - 8.0), vec2(w, 16.0));
        // The icon hops up as a gain lands and settles back.
        let side = look.size * 1.45 * rank * (1.0 + 0.15 * l.fresh);
        let hop = 4.0 * l.fresh;
        let rect = Rect::from_center_size(
            pos2(r.right() + 6.0 + side / 2.0, y - hop),
            vec2(side, side),
        );
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        let a = (fade * 255.0).round() as u8;
        // A hard dark shadow, then the icon: it reads on any sky.
        painter.image(
            l.icon.id(),
            rect.translate(vec2(1.5, 1.5)),
            uv,
            Color32::from_rgba_unmultiplied(20, 10, 40, (a as f32 * 0.55) as u8),
        );
        painter.image(l.icon.id(), rect, uv, Color32::from_white_alpha(a));
    }
}
