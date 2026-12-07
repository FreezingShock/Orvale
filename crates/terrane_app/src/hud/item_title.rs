//! The equipped-item title: when the selected hotbar key changes, the name of the item in it shows in a sharp plate
//! just above the hotbar, fades in, and fades out after a short hold. While it shows, the sprint bar lifts out of
//! its way (`lift`), and settles back when the title goes.
//!
//! The file takes names and colours from its callers, so it names no game look and needs no game crate. The caller
//! reads the item name and passes it to `update`. The plate is the shared sharp style (`menu/plate.rs`).
use crate::menu::look::display_font;
use crate::menu::plate;
use egui::{pos2, Align2, Context, Id, LayerId, Order, Pos2, Rect, Stroke, Vec2};
use terrane_ui::motion;

/// An RGB colour, as the game's palette gives them.
pub type Rgb = [u8; 3];

/// How long the title stays at full strength, in seconds, before it starts to fade.
const HOLD: f32 = 1.6;
/// How fast the title fades in and out. A higher number settles sooner.
const FADE_RATE: f32 = 9.0;
/// How fast the sprint bar eases out of the way and back. Smooth, without lagging the change.
const LIFT_RATE: f32 = 12.0;
/// Height of the hotbar's top edge above the bottom of the screen, in egui points: its bottom margin (12) and its
/// height (64). The selected slot sits at this height, so the bars above it measure from here.
pub const HOTBAR_RISE: f32 = crate::hud::hotbar::PANEL_RISE;
/// Gap between the sprint bar and the hotbar's top edge, in points.
pub const BAR_GAP: f32 = 16.0;
/// Height from the bottom of the screen to the bottom of the title, in points: the hotbar's top plus a gap.
pub const ABOVE_HOTBAR: f32 = HOTBAR_RISE + 10.0;
/// How far the sprint bar moves up while the title shows, in points: the title's height plus a gap.
pub const LIFT: f32 = H + 10.0;
/// Height of the title's plate, in points.
const H: f32 = 30.0;
/// Padding either side of the item name, in points.
const PAD: f32 = 22.0;
/// How far the title rises into place as it appears, in points. It eases out, so it arrives fast and settles.
const DROP: f32 = 10.0;
/// The gold accent rules either side of the name: their length and their inset from the plate's edge, in points.
const RULE_LEN: f32 = 10.0;
const RULE_INSET: f32 = 6.0;

/// The colours and type size the title is drawn with. The caller fills them in from the game's look.
#[derive(Clone, Copy)]
pub struct Look {
    /// The item's name.
    pub text: Rgb,
    /// The gold accent rules either side of the name.
    pub accent: Rgb,
    /// Size of the name, in points. The display face.
    pub size: f32,
}

/// The title's state, kept between frames.
#[derive(Default)]
pub struct ItemTitle {
    /// The hotbar key last seen, and the item name in it. The title shows when either changes.
    slot: usize,
    name: Option<String>,
    /// The last name that was shown. It stays put while the title fades out, after the slot is emptied.
    shown: String,
    /// Seconds since the last change. Starts past the hold, so nothing shows at launch.
    age: f32,
    primed: bool,
    /// Held on for the capture: the title stays up while set.
    pinned: bool,
    /// 0 to 1: how far the title is in view.
    show: f32,
    /// 0 to 1: how far the sprint bar has lifted out of the way.
    lift: f32,
    /// A capture holds the title at this share of its rise, `None` in play.
    held: Option<f32>,
}

impl ItemTitle {
    /// Advance by `dt` seconds. `selected` is the hotbar key now chosen, and `name` the item in it, if any.
    pub fn update(&mut self, dt: f32, selected: usize, name: Option<&str>) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        if !self.primed {
            self.primed = true;
            self.slot = selected;
            self.name = name.map(str::to_owned);
            self.age = HOLD;
        } else if selected != self.slot || name != self.name.as_deref() {
            self.slot = selected;
            self.name = name.map(str::to_owned);
            self.age = 0.0;
        }
        if let Some(n) = name {
            if self.shown != n {
                self.shown = n.to_owned();
            }
        }
        self.age += dt;
        let live = self.name.is_some() && (self.age < HOLD || self.pinned);
        let target = if live { 1.0 } else { 0.0 };
        self.show += (target - self.show) * (1.0 - (-dt * FADE_RATE).exp());
        self.lift += (target - self.lift) * (1.0 - (-dt * LIFT_RATE).exp());
        self.show = self.show.clamp(0.0, 1.0);
        self.lift = self.lift.clamp(0.0, 1.0);
        if let Some(h) = self.held {
            self.show = h.clamp(0.0, 1.0);
            self.lift = h.clamp(0.0, 1.0);
        }
    }

    /// Holds the title at `at` (0 to 1) for a capture that shows the rise mid-way. `None` lets it play again.
    pub fn hold(&mut self, at: Option<f32>) {
        self.held = at;
    }

    /// Keep the title up (`on`), for a capture shot. Off again, it fades after its hold.
    pub fn pin(&mut self, on: bool) {
        self.pinned = on;
    }

    /// How far the sprint bar has lifted out of the way: 0 when the title is away, 1 when it is fully up.
    pub fn lift(&self) -> f32 {
        self.lift
    }
}

/// Draw the title for this frame, centred above the hotbar. Nothing is drawn while it is out of view.
pub fn show(ctx: &Context, title: &ItemTitle, look: &Look) {
    if title.show < 0.01 || title.shown.is_empty() {
        return;
    }
    let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("item-title")));
    let font = display_font(look.size);
    let text_w = plate::measure(&painter, &title.shown, font.clone());
    let w = text_w + PAD * 2.0;
    let screen = ctx.content_rect();
    let fade = title.show;
    // The rise eases out: most of the move happens early, so the title lands crisply.
    let bottom = screen.bottom() - ABOVE_HOTBAR + (1.0 - motion::out_cubic(fade)) * DROP;
    let r = Rect::from_min_size(
        Pos2::new(screen.center().x - w * 0.5, bottom - H),
        Vec2::new(w, H),
    );
    plate::panel(&painter, r, fade);
    // Gold accent rules inside the plate, either side of the name. They fade with it.
    let mid = r.center().y;
    let gold = plate::col(look.accent, fade);
    for x0 in [r.left() + RULE_INSET, r.right() - RULE_INSET - RULE_LEN] {
        painter.line_segment(
            [pos2(x0, mid), pos2(x0 + RULE_LEN, mid)],
            Stroke::new(1.0_f32, gold),
        );
    }
    plate::text(
        &painter,
        r.center(),
        Align2::CENTER_CENTER,
        &title.shown,
        font,
        look.text,
        fade,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_shows_at_launch() {
        let mut t = ItemTitle::default();
        t.update(0.1, 0, Some("Axe"));
        t.update(0.1, 0, Some("Axe"));
        assert!(t.show < 0.01);
        assert!(t.lift() < 0.01);
    }

    #[test]
    fn a_new_slot_shows_its_item_then_fades_out() {
        let mut t = ItemTitle::default();
        t.update(0.1, 0, None);
        t.update(0.1, 2, Some("Axe"));
        for _ in 0..30 {
            t.update(1.0 / 60.0, 2, Some("Axe"));
        }
        assert!(t.show > 0.95, "show was {}", t.show);
        assert!(t.lift() > 0.95, "lift was {}", t.lift());
        // Well past the hold, the title is gone and the bar has settled back.
        for _ in 0..600 {
            t.update(1.0 / 60.0, 2, Some("Axe"));
        }
        assert!(t.show < 0.01, "show was {}", t.show);
        assert!(t.lift() < 0.01, "lift was {}", t.lift());
    }

    #[test]
    fn an_empty_slot_hides_the_title() {
        let mut t = ItemTitle::default();
        t.update(0.1, 0, Some("Axe"));
        t.update(0.1, 1, None);
        for _ in 0..60 {
            t.update(1.0 / 60.0, 1, None);
        }
        assert!(t.show < 0.01);
    }

    #[test]
    fn a_pinned_title_stays_up() {
        let mut t = ItemTitle::default();
        t.update(0.1, 0, None);
        t.update(0.1, 2, Some("Axe"));
        t.pin(true);
        for _ in 0..600 {
            t.update(1.0 / 60.0, 2, Some("Axe"));
        }
        assert!(t.show > 0.95);
        t.pin(false);
        for _ in 0..600 {
            t.update(1.0 / 60.0, 2, Some("Axe"));
        }
        assert!(t.show < 0.01);
    }

    #[test]
    fn a_bad_step_is_ignored() {
        let mut t = ItemTitle::default();
        t.update(0.1, 0, None);
        t.update(f32::NAN, 1, Some("Axe"));
        assert!(t.show.is_finite() && t.lift().is_finite());
    }
}
