//! The launch splash: the sunset over the plaza, the app's O icon, the wordmark, and a bevelled loading bar with a
//! line under it. It holds while the spawn loads, then the window fades it into the title (see
//! `terrane_app::app::splash`).
use super::look::{body_font, chamfer_fill, chamfer_line, color, display_font, sunset};
use egui::{
    Align2, Area, Color32, ColorImage, Context, Id, Order, Pos2, Rect, Stroke, TextureHandle,
    TextureOptions, Vec2,
};
use orvale_core::{icon, theme};
use terrane_app::game::SplashLook;

/// Where the horizon sits, as a fraction of the screen's height.
const HORIZON: f32 = 0.62;
/// The icon's size on screen, in points.
const ICON: f32 = 128.0;
/// The wordmark's size, in points.
const WORD: f32 = 54.0;
/// The loading bar: its width and height, and how much its corners are cut.
const BAR_W: f32 = 280.0;
const BAR_H: f32 = 14.0;
const BAR_CUT: f32 = 4.0;

/// The icon as a texture, made once per context and kept in its temporary data.
fn icon_texture(ctx: &Context) -> TextureHandle {
    let id = Id::unique("launch_splash_icon");
    if let Some(t) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return t;
    }
    let image =
        ColorImage::from_rgba_unmultiplied([icon::SIZE as usize, icon::SIZE as usize], icon::RGBA);
    let t = ctx.load_texture("launch_splash_icon", image, TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    t
}

/// Paint the splash over the whole screen at `look.alpha`.
pub fn paint(ctx: &Context, look: SplashLook) {
    let screen = ctx.content_rect();
    let icon = icon_texture(ctx);
    Area::new(Id::unique("launch_splash"))
        .fixed_pos(screen.min)
        .order(Order::Debug)
        .interactable(false)
        .show(ctx, |ui| {
            ui.set_clip_rect(screen);
            let mut p = ui.painter().clone();
            p.set_opacity(look.alpha.clamp(0.0, 1.0));
            sunset(&p, screen, HORIZON, 1.0);
            // The icon and the wordmark sit on the sun; the bar and its line sit in the dark ground below.
            let c = Pos2::new(screen.center().x, screen.top() + screen.height() * HORIZON);
            let icon_rect = Rect::from_center_size(Pos2::new(c.x, c.y - 96.0), Vec2::splat(ICON));
            p.image(
                icon.id(),
                icon_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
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
            bevelled_bar(&p, Pos2::new(c.x, c.y + 134.0), look.progress);
        });
}

/// The loading bar in the Orvale plate style: a dark track with cut corners and a gold outline, and a gold fill
/// with a light top edge that grows with `progress` (0 to 1).
fn bevelled_bar(p: &egui::Painter, centre: Pos2, progress: f32) {
    let track = Rect::from_center_size(centre, Vec2::new(BAR_W, BAR_H));
    chamfer_fill(p, track, BAR_CUT, color(theme::SHADE));
    let inner = track.shrink(3.0);
    let w = inner.width() * progress.clamp(0.0, 1.0);
    if w > 1.0 {
        let fill = Rect::from_min_size(inner.min, Vec2::new(w, inner.height()));
        chamfer_fill(p, fill, BAR_CUT * 0.5, color(theme::EMBER));
        p.line_segment(
            [
                fill.left_top() + Vec2::new(2.0, 1.5),
                fill.right_top() + Vec2::new(-2.0, 1.5),
            ],
            Stroke::new(1.0_f32, color(theme::GLOW)),
        );
    }
    chamfer_line(
        p,
        track,
        BAR_CUT,
        Stroke::new(1.0_f32, color(theme::STROKE)),
    );
}
