//! The gain counter: what just reached the bag, as "+37 [icon]" stacked beside the crosshair. The number takes the item's
//! own colour and rolls up while a run of pickups goes on (a sweep through a field); the item's icon stands where its
//! name used to, hops on every gain and fades when the run stops. The data is the game's gain tally (`Hud::gains`);
//! this file only paints lines it is handed, with colours from its caller, so it names no game look.
use crate::menu::look::display_font;
use crate::menu::plate;
use egui::{pos2, vec2, Align2, Color32, Context, Id, LayerId, Order, Rect, TextureHandle};

/// An RGB colour, as the game's palette gives them.
pub type Rgb = [u8; 3];

/// Colours and type sizes, filled in by the caller from the game's look.
#[derive(Clone, Copy)]
pub struct Look {
    /// The number's colour when a line has no colour of its own.
    pub count: Rgb,
    /// What a line's own colour is blended toward, so a dark item still reads on the sky (0 to 1).
    pub lift: f32,
    pub lift_to: Rgb,
    pub size: f32,
}

/// One line to draw: the item's icon, the count to show now, its strength (1 held, 0 gone).
pub struct Line {
    /// The item's icon, baked by the caller.
    pub icon: TextureHandle,
    /// The item's own colour, for the number.
    pub tint: Option<Rgb>,
    /// The count on screen now (rolls up toward the real one).
    pub count: u32,
    pub strength: f32,
    /// 0 to 1: how fresh the last gain is (a short swell as the number grows).
    pub fresh: f32,
}

/// The number's colour: the item's own, lifted toward `look.lift_to`.
fn number_colour(l: &Line, look: &Look) -> Rgb {
    match l.tint {
        None => look.count,
        Some(t) => {
            let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * look.lift).round() as u8;
            [
                mix(t[0], look.lift_to[0]),
                mix(t[1], look.lift_to[1]),
                mix(t[2], look.lift_to[2]),
            ]
        }
    }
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
        let swell = 1.0 + 0.22 * l.fresh;
        let rank = if i == 0 { 1.0 } else { 0.85 };
        let y = c.y + 26.0 + step * i as f32 - rise;
        let fade = l.strength * if i == 0 { 1.0 } else { 0.75 };
        let num = format!("+{}", l.count);
        let r = plate::text(
            &painter,
            pos2(c.x + 30.0, y),
            Align2::LEFT_CENTER,
            &num,
            display_font(look.size * swell * rank),
            number_colour(l, look),
            fade,
        );
        // The icon hops up as a gain lands and settles back.
        let side = look.size * 1.35 * rank * (1.0 + 0.15 * l.fresh);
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
