//! The launch splash: the sunset over the plaza, the stacked lockup (app icon over the wordmark), rising embers, a
//! glass plate that scrolls status lines in as the start gets further, and a bevelled loading bar with a moving
//! glint. It holds while the spawn loads, then the window fades it into the title (see `terrane_app::app::splash`).
use super::look::{
    alpha, body_font, chamfer_fill, chamfer_line, color, display_font, panel_shapes, sunset,
};
use egui::{
    Align2, Area, Color32, ColorImage, Context, Id, Order, Pos2, Rect, Stroke, TextureHandle,
    TextureOptions, Vec2,
};
use orvale_core::{icon, theme};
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
/// Status lines: line k shows once launch step k has finished (the last, once the bar is full). Shown newest at the bottom of the plate.
const LINES: [&str; 8] = [
    "Lighting the lanterns",
    "Reading the seed",
    "Waking the world thread",
    "Opening the window",
    "Kindling the graphics card",
    "Drawing the first frame",
    "Raising the plaza",
    "Ready",
];
/// Lines the plate shows at once, and the height of one.
const SHOWN: usize = 3;
const LINE_H: f32 = 24.0;
/// Seconds a new line takes to slide up into place.
const SLIDE: f64 = 0.35;
const EMBERS: usize = 64;

/// The app icon (the Glow Steel master) as a texture, made once per context and kept in its temporary data.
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

/// Cheap deterministic hash to scatter embers, so each ember keeps its lane from frame to frame.
fn hash(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B1) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

/// Sparks that drift up from the horizon and fade out, snapped to a 3-point grid. They differ in size, speed and
/// glow: small dim ones, medium ones, and a few large ones with a soft halo.
fn embers(p: &egui::Painter, screen: Rect, t: f64) {
    for i in 0..EMBERS as u32 {
        let big = hash(i * 13 + 9);
        let size = if big > 0.9 {
            9.0
        } else if big > 0.55 {
            6.0
        } else {
            3.0
        };
        let life = 4.0 + 7.0 * hash(i * 7 + 1) as f64;
        let phase = ((t / life) + hash(i * 3 + 2) as f64).fract() as f32;
        let sway =
            (phase * (4.0 + 4.0 * hash(i + 40)) + i as f32).sin() * (10.0 + 18.0 * hash(i + 60));
        let x = screen.left() + screen.width() * hash(i * 5 + 3) + sway;
        let y0 = screen.top() + screen.height() * HORIZON;
        let y = y0 + 6.0 - phase * screen.height() * (0.3 + 0.45 * hash(i * 11 + 4));
        let flicker = 0.75 + 0.25 * ((t as f32 * (2.0 + 3.0 * hash(i + 80)) + i as f32).sin());
        let fade = (1.0 - phase) * (phase * 6.0).min(1.0) * flicker;
        let g = 3.0;
        let pos = Pos2::new((x / g).round() * g, (y / g).round() * g);
        let c = match i % 4 {
            0 => theme::FIRST_LIGHT,
            1 | 2 => theme::EMBER,
            _ => theme::GLOW,
        };
        if size > 3.0 {
            p.rect_filled(
                Rect::from_center_size(pos, Vec2::splat(size * 2.6)),
                size,
                alpha(c, 0.10 * fade),
            );
        }
        p.rect_filled(
            Rect::from_center_size(pos, Vec2::splat(size)),
            0.0,
            alpha(c, 0.85 * fade),
        );
    }
}

/// Stars in the upper sky that twinkle, fading out toward the horizon.
fn stars(p: &egui::Painter, screen: Rect, t: f64) {
    let limit = screen.height() * HORIZON * 0.7;
    for i in 0..70u32 {
        let x = screen.left() + screen.width() * hash(i * 17 + 5);
        let y = screen.top() + limit * hash(i * 19 + 6);
        let twinkle = 0.5 + 0.5 * (t as f32 * (0.8 + 1.5 * hash(i + 120)) + i as f32 * 1.7).sin();
        let height = 1.0 - (y - screen.top()) / limit;
        let a = (0.15 + 0.5 * twinkle) * (0.3 + 0.7 * height);
        let size = if i % 9 == 0 { 3.0 } else { 2.0 };
        p.rect_filled(
            Rect::from_center_size(Pos2::new(x.round(), y.round()), Vec2::splat(size)),
            0.0,
            alpha(theme::CREAM, a),
        );
    }
}

/// One ridge of block-stepped hills along the horizon: columns 8 points wide, a valley in the middle so the sun
/// and the lockup stay clear, drifting slowly sideways. `peak` is the tallest column as a share of the screen.
fn ridge(p: &egui::Painter, screen: Rect, t: f64, seed: f32, peak: f32, speed: f32, col: Color32) {
    let horizon = screen.top() + screen.height() * HORIZON;
    let w = 8.0;
    let shift = t as f32 * speed;
    let mut x = screen.left();
    while x < screen.right() {
        let u = (x + shift) * 0.006 + seed;
        let n = 0.5 + 0.28 * u.sin() + 0.17 * (u * 2.3 + seed * 3.0).sin() + 0.05 * (u * 5.1).sin();
        let d = ((x + w / 2.0 - screen.center().x).abs() / (screen.width() * 0.5)).clamp(0.0, 1.0);
        let side = ((d - 0.18) / 0.5).clamp(0.0, 1.0);
        let h = (n * peak * screen.height() * side).round();
        let h = (h / 6.0).floor() * 6.0;
        if h > 0.0 {
            p.rect_filled(
                Rect::from_min_max(Pos2::new(x, horizon - h), Pos2::new(x + w, horizon + 1.0)),
                0.0,
                col,
            );
        }
        x += w;
    }
}

/// Soft horizontal fog bands that slide slowly along the horizon.
fn fog(p: &egui::Painter, screen: Rect, t: f64) {
    let horizon = screen.top() + screen.height() * HORIZON;
    for i in 0..4u32 {
        let k = i as f32;
        let drift =
            ((t as f32 * (0.015 + 0.01 * k) + k * 0.31).fract() * 2.0 - 1.0) * screen.width() * 0.3;
        let w = screen.width() * (0.8 + 0.2 * hash(i + 200));
        let y = horizon - 6.0 - k * 14.0 + (t as f32 * 0.3 + k).sin() * 3.0;
        let band = Rect::from_center_size(
            Pos2::new(screen.center().x + drift, y),
            Vec2::new(w, 14.0 + 6.0 * k),
        );
        p.rect_filled(band, 7.0, alpha(theme::HAZE_HI, 0.10 - 0.015 * k));
    }
}

/// When each status line first showed, in seconds of egui time, kept in the context between frames.
fn reveal_times(ctx: &Context, reached: usize, now: f64) -> Vec<f64> {
    let id = Id::unique("launch_splash_lines");
    let mut times = ctx.data(|d| d.get_temp::<Vec<f64>>(id)).unwrap_or_default();
    while times.len() < LINES.len() && times.len() <= reached {
        times.push(now);
    }
    ctx.data_mut(|d| d.insert_temp(id, times.clone()));
    times
}

/// Paint the splash over the whole screen at `look.alpha`.
pub fn paint(ctx: &Context, look: SplashLook) {
    let screen = ctx.content_rect();
    let now = ctx.input(|i| i.time);
    let times = reveal_times(ctx, look.steps + usize::from(look.progress >= 1.0), now);
    ctx.request_repaint();
    Area::new(Id::unique("launch_splash"))
        .fixed_pos(screen.min)
        .order(Order::Debug)
        .interactable(false)
        .show(ctx, |ui| {
            ui.set_clip_rect(screen);
            let mut p = ui.painter().clone();
            p.set_opacity(look.alpha.clamp(0.0, 1.0));
            sunset(&p, screen, HORIZON, 1.0);
            stars(&p, screen, now);
            ridge(&p, screen, now, 1.3, 0.2, 1.5, alpha(theme::HAZE, 0.55));
            ridge(&p, screen, now, 4.1, 0.14, 3.0, alpha(theme::DUSK, 0.85));
            ridge(&p, screen, now, 7.7, 0.09, 5.0, color(theme::NIGHT));
            fog(&p, screen, now);
            embers(&p, screen, now);
            let c = Pos2::new(
                screen.center().x,
                screen.top() + screen.height() * HORIZON - 34.0,
            );
            // The stacked lockup: cairn over wordmark, a thin rule, then the studio line.
            let mark = Rect::from_center_size(Pos2::new(c.x, c.y - 120.0), Vec2::splat(MARK));
            p.image(
                icon_texture(ctx).id(),
                mark,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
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
                "A BLOCK GAME",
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
            LINES[idx],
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
