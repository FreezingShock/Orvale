//! The launch splash: the first thing on screen after Play, while the game gets to its title. Drawn in the Orvale
//! palette: a night-to-dusk sky, the cairn mark, the wordmark in Marcellus, the tagline, and a small eased ring
//! that turns until the splash fades. The window stays hidden until this first frame is drawn (see
//! `terrane_app::app`), so the white window before the GPU starts never shows.

use std::time::Instant;

use egui::{
    Align2, Color32, ColorImage, Context, FontFamily, FontId, Order, Pos2, Rect, Stroke,
    TextureHandle, TextureOptions, Vec2,
};
use orvale_core::{icon, theme};
use terrane_ui::motion;

/// Seconds the splash stays at full strength.
pub const HOLD: f32 = 1.4;
/// Seconds the splash takes to fade into the title.
pub const FADE: f32 = 0.45;
/// The size of the cairn mark, in points.
const MARK: f32 = 150.0;

/// The splash's state. Paints for `HOLD + FADE` seconds from its first frame, then does nothing.
#[derive(Default)]
pub struct Splash {
    started: Option<Instant>,
    mark: Option<TextureHandle>,
    done: bool,
    /// Captures only: `TERRANE_SPLASH_AT` (seconds) freezes the splash at that point, so it can be photographed.
    pinned: Option<f32>,
}

/// The splash the game starts with: real time, or frozen at `TERRANE_SPLASH_AT` seconds for a capture.
pub fn from_env() -> Splash {
    std::env::var("TERRANE_SPLASH_AT")
        .ok()
        .and_then(|v| v.trim().parse::<f32>().ok())
        .map(Splash::pinned)
        .unwrap_or_default()
}

impl Splash {
    /// A splash frozen at `at` seconds, for a capture. It never ends on its own.
    pub fn pinned(at: f32) -> Splash {
        Splash {
            pinned: Some(at),
            ..Splash::default()
        }
    }
}

/// How opaque the splash is `elapsed` seconds in: full through `HOLD`, then an eased fade to nothing.
pub fn alpha(elapsed: f32) -> f32 {
    1.0 - motion::smooth(((elapsed - HOLD) / FADE).clamp(0.0, 1.0))
}

impl Splash {
    /// Whether the splash is still on screen.
    pub fn active(&self) -> bool {
        !self.done
    }

    /// Paint the splash for this frame. Returns true while it is on screen, so the caller skips the title.
    pub fn paint(&mut self, ctx: &Context, now: Instant) -> bool {
        if self.done {
            return false;
        }
        let start = *self.started.get_or_insert(now);
        let elapsed = self
            .pinned
            .unwrap_or_else(|| now.duration_since(start).as_secs_f32());
        if self.pinned.is_none() && elapsed >= HOLD + FADE {
            self.done = true;
            return false;
        }
        let a = alpha(elapsed);
        let mark = self
            .mark
            .get_or_insert_with(|| {
                let image = ColorImage::from_rgba_unmultiplied(
                    [icon::SIZE as usize, icon::SIZE as usize],
                    icon::RGBA,
                );
                ctx.load_texture("orvale_splash_mark", image, TextureOptions::LINEAR)
            })
            .clone();
        let fade = |c: theme::Rgb| with_alpha(c, a);
        egui::Area::new(egui::Id::new("orvale_splash"))
            .order(Order::Foreground)
            .fixed_pos(Pos2::ZERO)
            .interactable(false)
            .show(ctx, |ui| {
                let screen = ctx.screen_rect();
                let p = ui.painter();
                // Flat bands, no texture: night at the top, dusk through the middle, a warm horizon band.
                p.rect_filled(screen, 0.0, fade(theme::NIGHT));
                let dusk_top = screen.top() + screen.height() * 0.5;
                p.rect_filled(
                    Rect::from_min_max(Pos2::new(screen.left(), dusk_top), screen.max),
                    0.0,
                    fade(theme::DUSK),
                );
                let horizon = screen.top() + screen.height() * 0.80;
                p.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(screen.left(), horizon),
                        Pos2::new(screen.right(), horizon + 6.0),
                    ),
                    0.0,
                    fade(theme::HAZE_HI),
                );
                p.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(screen.left(), horizon + 6.0),
                        Pos2::new(screen.right(), horizon + 9.0),
                    ),
                    0.0,
                    fade(theme::EMBER),
                );

                let c = screen.center();
                let mark_rect =
                    Rect::from_center_size(Pos2::new(c.x, c.y - 70.0), Vec2::splat(MARK));
                p.image(
                    mark.id(),
                    mark_rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    with_alpha([255, 255, 255], a),
                );
                p.text(
                    Pos2::new(c.x, c.y + 40.0),
                    Align2::CENTER_CENTER,
                    "ORVALE",
                    FontId::new(54.0, FontFamily::Name("display".into())),
                    fade(theme::CREAM),
                );
                p.text(
                    Pos2::new(c.x, c.y + 84.0),
                    Align2::CENTER_CENTER,
                    theme::TAGLINE,
                    FontId::new(theme::SIZE_BODY, FontFamily::Proportional),
                    fade(theme::FAINT),
                );

                // A small ring that fills and restarts while the title loads. Its fill eases in, so it never snaps.
                let ring_c = Pos2::new(c.x, screen.bottom() - 90.0);
                let radius = 16.0;
                // The ring's start turns slowly. Its arc grows with an eased curve over each 1.25-second cycle, then restarts.
                let turn = elapsed * 0.9 * std::f32::consts::TAU;
                let sweep = std::f32::consts::TAU * 0.75 * motion::smooth((elapsed / 1.25).fract());
                let base = turn - std::f32::consts::FRAC_PI_2;
                let stroke = Stroke::new(3.0_f32, fade(theme::EMBER));
                let steps = 40;
                let pts: Vec<Pos2> = (0..=steps)
                    .map(|i| {
                        let a_ang = base + sweep * i as f32 / steps as f32;
                        Pos2::new(
                            ring_c.x + radius * a_ang.cos(),
                            ring_c.y + radius * a_ang.sin(),
                        )
                    })
                    .collect();
                p.add(egui::Shape::line(pts, stroke));
                p.circle_stroke(ring_c, radius, Stroke::new(1.0_f32, fade(theme::RULE)));
            });
        ctx.request_repaint();
        true
    }
}

/// A palette colour at `a` opacity.
fn with_alpha(c: theme::Rgb, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], (a.clamp(0.0, 1.0) * 255.0).round() as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splash_holds_then_fades_out() {
        assert_eq!(alpha(0.0), 1.0);
        assert_eq!(alpha(HOLD), 1.0);
        assert!(alpha(HOLD + FADE / 2.0) > 0.0 && alpha(HOLD + FADE / 2.0) < 1.0);
        assert!(alpha(HOLD + FADE) < 1e-4);
    }
}
