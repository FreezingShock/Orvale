//! The gain counter: what just reached the bag, as "+37 Wheat" stacked beside the crosshair. It counts up while a run
//! of pickups goes on (a sweep through a field) and fades when the run stops. The data is the game's gain tally (`Hud::gains`);
//! this file only paints lines it is handed, with colours from its caller, so it names no game look.
use crate::menu::look::{body_font, display_font};
use crate::menu::plate;
use egui::{pos2, Align2, Context, Id, LayerId, Order};

/// An RGB colour, as the game's palette gives them.
pub type Rgb = [u8; 3];

/// Colours and type sizes, filled in by the caller from the game's look.
#[derive(Clone, Copy)]
pub struct Look {
    pub count: Rgb,
    pub name: Rgb,
    pub size: f32,
}

/// One line to draw: the item's name, how many so far and its strength (1 held, 0 gone).
pub struct Line {
    pub name: String,
    pub count: u32,
    pub strength: f32,
    /// 0 to 1: how fresh the last gain is (a short swell as the number grows).
    pub fresh: f32,
}

/// Draws `lines` (newest first) below and to the right of the crosshair. Nothing is drawn for an empty list.
pub fn show(ctx: &Context, lines: &[Line], look: &Look) {
    if lines.is_empty() {
        return;
    }
    let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("gain-feed")));
    let c = ctx.content_rect().center();
    let step = look.size * 1.35;
    for (i, l) in lines.iter().enumerate() {
        let rise = (1.0 - l.strength) * 8.0;
        let swell = 1.0 + 0.22 * l.fresh;
        let y = c.y + 26.0 + step * i as f32 - rise;
        let fade = l.strength * if i == 0 { 1.0 } else { 0.75 };
        let num = format!("+{}", l.count);
        let r = plate::text(
            &painter,
            pos2(c.x + 30.0, y),
            Align2::LEFT_CENTER,
            &num,
            display_font(look.size * swell),
            look.count,
            fade,
        );
        plate::text(
            &painter,
            pos2(r.right() + 6.0, y),
            Align2::LEFT_CENTER,
            &l.name,
            body_font(look.size * 0.9),
            look.name,
            fade,
        );
    }
}
