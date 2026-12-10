//! The launch splash: the sunset over the plaza, the stacked lockup (cairn over the wordmark), rising embers, a
//! glass plate that scrolls status lines in as the start gets further, and a bevelled loading bar with a moving
//! glint. It holds while the spawn loads, then the window fades it into the title (see `terrane_app::app::splash`).
use super::look::{
    alpha, body_font, chamfer_fill, chamfer_line, color, display_font, logo_mark, panel_shapes,
    sunset,
};
use egui::{Align2, Area, Context, Id, Order, Pos2, Rect, Stroke, Vec2};
use orvale_core::theme;
use terrane_app::game::SplashLook;

/// Where the horizon sits, as a fraction of the screen's height.
const HORIZON: f32 = 0.62;
/// The cairn mark's size on screen, in points.
const MARK: f32 = 120.0;
/// The wordmark's size, in points.
const WORD: f32 = 62.0;
/// The loading bar: its width and height, and how much its corners are cut.
const BAR_W: f32 = 360.0;
const BAR_H: f32 = 14.0;
const BAR_CUT: f32 = 4.0;
/// Status lines: each appears once the bar passes its share. Shown newest at the bottom of the plate.
const LINES: [(f32, &str); 8] = [
    (0.00, "Lighting the lanterns"),
    (0.10, "Reading the seed"),
    (0.25, "Raising the plaza"),
    (0.40, "Laying the cobbles"),
    (0.55, "Planting the first trees"),
    (0.70, "Setting the sun"),
    (0.85, "Counting the stones on the cairn"),
    (1.00, "Ready"),
];
/// Lines the plate shows at once, and the height of one.
const SHOWN: usize = 3;
const LINE_H: f32 = 24.0;
/// Seconds a new line takes to slide up into place.
const SLIDE: f64 = 0.35;
const EMBERS: usize = 26;

/// Cheap deterministic hash to scatter embers, so each ember keeps its lane from frame to frame.
fn hash(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B1) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

/// Sparks that drift up from the horizon and fade out, a few pixels each, snapped to a 3-point grid.
fn embers(p: &egui::Painter, screen: Rect, t: f64) {
    for i in 0..EMBERS as u32 {
        let life = 5.0 + 4.0 * hash(i * 7 + 1) as f64;
        let phase = ((t / life) + hash(i * 3 + 2) as f64).fract() as f32;
        let x = screen.left()
            + screen.width() * hash(i * 5 + 3)
            + (phase * 6.0 + i as f32).sin() * 14.0;
        let y0 = screen.top() + screen.height() * HORIZON;
        let y = y0 - phase * screen.height() * (0.35 + 0.3 * hash(i * 11 + 4));
        let fade = (1.0 - phase) * (phase * 6.0).min(1.0);
        let g = 3.0;
        let pos = Pos2::new((x / g).round() * g, (y / g).round() * g);
        let c = if i % 3 == 0 {
            theme::GLOW
        } else {
            theme::EMBER
        };
        p.rect_filled(
            Rect::from_center_size(pos, Vec2::splat(g)),
            0.0,
            alpha(c, 0.8 * fade),
        );
    }
}

/// When each status line first showed, in seconds of egui time, kept in the context between frames.
fn reveal_times(ctx: &Context, progress: f32, now: f64) -> Vec<f64> {
    let id = Id::new("launch_splash_lines");
    let mut times = ctx.data(|d| d.get_temp::<Vec<f64>>(id)).unwrap_or_default();
    while times.len() < LINES.len() && progress >= LINES[times.len()].0 {
        times.push(now);
    }
    ctx.data_mut(|d| d.insert_temp(id, times.clone()));
    times
}

/// Paint the splash over the whole screen at `look.alpha`.
pub fn paint(ctx: &Context, look: SplashLook) {
    let screen = ctx.content_rect();
    let now = ctx.input(|i| i.time);
    let times = reveal_times(ctx, look.progress, now);
    ctx.request_repaint();
    Area::new(Id::new("launch_splash"))
        .fixed_pos(screen.min)
        .order(Order::Debug)
        .interactable(false)
        .show(ctx, |ui| {
            ui.set_clip_rect(screen);
            let mut p = ui.painter().clone();
            p.set_opacity(look.alpha.clamp(0.0, 1.0));
            sunset(&p, screen, HORIZON, 1.0);
            embers(&p, screen, now);
            let c = Pos2::new(
                screen.center().x,
                screen.top() + screen.height() * HORIZON - 34.0,
            );
            // The stacked lockup: cairn over wordmark, a thin rule, then the studio line.
            let mark = Rect::from_center_size(Pos2::new(c.x, c.y - 120.0), Vec2::splat(MARK));
            logo_mark(&p, mark);
            let word_pos = Pos2::new(c.x, c.y + 40.0);
            p.text(
                word_pos,
                Align2::CENTER_CENTER,
                "ORVALE",
                display_font(WORD),
                color(theme::CREAM),
            );
            let rule_y = c.y + 84.0;
            p.line_segment(
                [Pos2::new(c.x - 90.0, rule_y), Pos2::new(c.x + 90.0, rule_y)],
                Stroke::new(1.5_f32, color(theme::EMBER)),
            );
            p.text(
                Pos2::new(c.x, rule_y + 18.0),
                Align2::CENTER_CENTER,
                "A TERRANE GAME",
                display_font(theme::SIZE_LABEL),
                color(theme::MUTED),
            );
            // The glass plate with the scrolling status lines.
            let plate = Rect::from_center_size(
                Pos2::new(c.x, c.y + 128.0 + (SHOWN as f32 * LINE_H) / 2.0),
                Vec2::new(BAR_W, SHOWN as f32 * LINE_H + 16.0),
            );
            for shape in panel_shapes(plate) {
                p.add(shape);
            }
            status_lines(&p.with_clip_rect(plate.shrink(2.0)), plate, &times, now);
            bevelled_bar(
                &p,
                Pos2::new(c.x, plate.bottom() + 28.0),
                look.progress,
                now,
            );
            p.text(
                Pos2::new(c.x, plate.bottom() + 54.0),
                Align2::CENTER_CENTER,
                look.status,
                body_font(theme::SIZE_CAPTION),
                color(theme::FAINT),
            );
        });
}

/// The last `SHOWN` revealed lines, newest at the bottom. A new line slides up from below while the older ones
/// move up a row and dim.
fn status_lines(p: &egui::Painter, plate: Rect, times: &[f64], now: f64) {
    let Some(newest) = times.len().checked_sub(1) else {
        return;
    };
    let slide = (((now - times[newest]) / SLIDE).clamp(0.0, 1.0)) as f32;
    let slide = 1.0 - (1.0 - slide) * (1.0 - slide);
    let bottom = plate.bottom() - 8.0 - LINE_H / 2.0;
    for (age, idx) in (0..=newest).rev().take(SHOWN + 1).enumerate() {
        let y = bottom - (age as f32 - 1.0 + slide) * LINE_H;
        let fade = match age {
            0 => slide,
            a if a == SHOWN => 1.0 - slide,
            a => 1.0 - 0.25 * (a as f32 - 1.0 + slide),
        };
        let (col, mark) = if age == 0 {
            (theme::CREAM, theme::EMBER)
        } else {
            (theme::MUTED, theme::STONE)
        };
        let x = plate.left() + 18.0;
        p.rect_filled(
            Rect::from_center_size(Pos2::new(x, y), Vec2::splat(5.0)),
            0.0,
            alpha(mark, fade),
        );
        p.text(
            Pos2::new(x + 14.0, y),
            Align2::LEFT_CENTER,
            LINES[idx].1,
            body_font(theme::SIZE_CAPTION),
            alpha(col, fade),
        );
    }
}

/// The loading bar in the Orvale plate style: a dark track with cut corners and a gold outline, and a gold fill
/// with a light top edge that grows with `progress` (0 to 1).
fn bevelled_bar(p: &egui::Painter, centre: Pos2, progress: f32, now: f64) {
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
        // A glint sweeps along the filled part so a slow stretch still reads as alive.
        let gx = fill.left() + (now * 90.0).rem_euclid(fill.width() as f64 + 40.0) as f32 - 20.0;
        let glint = Rect::from_min_max(
            Pos2::new(gx.max(fill.left()), fill.top()),
            Pos2::new((gx + 14.0).min(fill.right()), fill.bottom()),
        );
        if glint.width() > 0.0 {
            p.rect_filled(glint, 0.0, alpha(theme::FIRST_LIGHT, 0.35));
        }
    }
    chamfer_line(
        p,
        track,
        BAR_CUT,
        Stroke::new(1.0_f32, color(theme::STROKE)),
    );
}
