//! The launch splash: the sunset over the plaza, the cairn mark over the wordmark, and a loading line with a bar.
//! It holds while the spawn loads, then the window fades it into the title (see `terrane_app::app::splash`).
use super::look::{body_font, cairn, color, display_font, sunset};
use egui::{Align2, Area, Context, Id, Order, Pos2, Rect, Stroke, Vec2};
use orvale_core::theme;
use terrane_app::game::SplashLook;

/// Where the horizon sits, as a fraction of the screen's height.
const HORIZON: f32 = 0.62;
/// The cairn mark's size, in points.
const MARK: f32 = 112.0;
/// The wordmark's size, in points.
const WORD: f32 = 54.0;
/// The loading bar's width and height.
const BAR_W: f32 = 260.0;
const BAR_H: f32 = 6.0;

/// Paint the splash over the whole screen at `look.alpha`.
pub fn paint(ctx: &Context, look: SplashLook) {
    let screen = ctx.screen_rect();
    Area::new(Id::new("launch_splash"))
        .fixed_pos(screen.min)
        .order(Order::Debug)
        .interactable(false)
        .show(ctx, |ui| {
            ui.set_clip_rect(screen);
            ui.multiply_opacity(look.alpha.clamp(0.0, 1.0));
            let p = ui.painter();
            sunset(p, screen, HORIZON, 1.0);
            // The cairn sits on the sun; the wordmark and the loading line sit in the dark ground below the horizon.
            let c = Pos2::new(screen.center().x, screen.top() + screen.height() * HORIZON);
            let mark = Rect::from_center_size(Pos2::new(c.x, c.y - 100.0), Vec2::splat(MARK));
            cairn(p, mark);
            p.text(
                Pos2::new(c.x, c.y + 42.0),
                Align2::CENTER_CENTER,
                "ORVALE",
                display_font(WORD),
                color(theme::CREAM),
            );
            let rule_y = c.y + 80.0;
            p.line_segment(
                [Pos2::new(c.x - 80.0, rule_y), Pos2::new(c.x + 80.0, rule_y)],
                Stroke::new(1.5_f32, color(theme::EMBER)),
            );
            p.text(
                Pos2::new(c.x, c.y + 108.0),
                Align2::CENTER_CENTER,
                look.status,
                body_font(theme::SIZE_CAPTION),
                color(theme::MUTED),
            );
            let bar = Rect::from_center_size(Pos2::new(c.x, c.y + 134.0), Vec2::new(BAR_W, BAR_H));
            p.rect_filled(bar, 0.0, color(theme::PANEL_HI));
            let fill = Rect::from_min_size(
                bar.min,
                Vec2::new(BAR_W * look.progress.clamp(0.0, 1.0), BAR_H),
            );
            p.rect_filled(fill, 0.0, color(theme::EMBER));
        });
}
