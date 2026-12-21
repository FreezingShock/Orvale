//! Floating damage numbers: the one painter for a number that pops off a hit.
//!
//! - Drawn in the pixel number face (Jersey 10, `look::number_font`) at whole font-pixel sizes, so every edge stays crisp.
//! - A hit is a small cream number; a crit is larger, with a four-point star on each side and a colour sweep that
//!   slides across the digits; a hurt number (the player's own loss) is coral to red.
//! - Motion: the number starts one size step large and snaps down (a pixel pop), travels on an arc (up and to one
//!   side, then easing down), holds, and fades over the last third.
//! - Colour is a vertical gradient in two-font-pixel bands (clip rects) times a per-digit colour from the sweep, so the
//!   gradient is stepped like the rest of the art. The outline is blue-purple shade, never black.
//!
//! The caller picks the anchor on the screen (a creature's head projected, or the health bar for the player) and the
//! age as 0 to 1 through the number's life. The painter owns the rest.

use egui::epaint::text::{LayoutJob, TextFormat};
use egui::epaint::TextShape;
use egui::{Color32, Painter, Pos2, Rect, Shape, Vec2};

/// The three looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A creature took a normal hit.
    Hit,
    /// A creature took a critical hit: stars and a colour sweep.
    Crit,
    /// The player lost health.
    Hurt,
}

/// One number to draw.
#[derive(Clone, Copy, Debug)]
pub struct Number<'a> {
    /// The digits. A trailing `!` (the old crit marker) is ignored.
    pub text: &'a str,
    pub kind: Kind,
    /// 0 to 1 through its life.
    pub age: f32,
    /// Any value that differs between numbers; picks the side the arc leans to.
    pub seed: u32,
    /// How many seconds a full life lasts, to turn `age` into time for the shimmer.
    pub life: f32,
    /// Far away: draw one size step smaller.
    pub far: bool,
    /// The 14 by 14 icon drawn on each side of a crit (the game's crit glyph); none draws no icons.
    pub icon: Option<&'static crate::menu::sprite::Mono>,
}

// Sunset palette. Blue-purple shade for outlines.
const SHADE: [u8; 3] = [0x16, 0x1A, 0x2C];
const CREAM: [u8; 3] = [0xF6, 0xF0, 0xE6];
const AMBER: [u8; 3] = [0xF2, 0xC9, 0x8A];
const GOLD: [u8; 3] = [0xF7, 0xC0, 0x4A];
const EMBER: [u8; 3] = [0xFF, 0x8A, 0x3C];
const ROSE: [u8; 3] = [0xE8, 0x66, 0x7A];
const DUSK: [u8; 3] = [0xB0, 0x6C, 0xD8];
const CORAL: [u8; 3] = [0xFF, 0x8E, 0x78];
const BLOOD: [u8; 3] = [0xC8, 0x3C, 0x4C];

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    let f = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8;
    [f(0), f(1), f(2)]
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The crit sweep: a closed loop gold, ember, rose, dusk, rose, ember, gold. `t` wraps.
fn sweep(t: f32) -> [u8; 3] {
    const STOPS: [[u8; 3]; 6] = [GOLD, EMBER, ROSE, DUSK, ROSE, EMBER];
    let t = t.rem_euclid(1.0) * STOPS.len() as f32;
    let i = t.floor() as usize % STOPS.len();
    mix(STOPS[i], STOPS[(i + 1) % STOPS.len()], t.fract())
}

/// The colour of a glyph pixel: `x` and `y` are 0 to 1 across and down the number, `time` the seconds since the hit.
fn colour(kind: Kind, x: f32, y: f32, time: f32) -> [u8; 3] {
    let base = match kind {
        Kind::Hit => mix(CREAM, AMBER, y),
        Kind::Crit => {
            // Light on top, deeper at the bottom, the sweep sliding right as it ages.
            let c = sweep(x * 0.75 - time * 1.4);
            let c = mix(CREAM, c, 0.55 + 0.45 * smooth(y * 1.6));
            mix(c, ROSE, (y - 0.55).max(0.0) * 0.5)
        }
        Kind::Hurt => mix(CORAL, BLOOD, y * 0.9),
    };
    // The first instant flashes white-hot.
    let flash = (1.0 - time / 0.09).clamp(0.0, 1.0);
    mix(base, [0xFF, 0xFF, 0xFF], flash * 0.8)
}

fn rgba(c: [u8; 3], a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], (a.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// How big the number is at `age`, in steps: it starts a step or two large and settles.
/// Returns the step count; `paint` turns two steps into one font pixel of the number face.
fn step_at(kind: Kind, time: f32, far: bool) -> f32 {
    let (base, pop): (f32, f32) = match kind {
        Kind::Hit => (3.0, 1.0),
        Kind::Hurt => (3.0, 1.0),
        Kind::Crit => (4.0, 2.0),
    };
    // The pop: `pop` steps large for the first 0.06 s, half of it (rounded down) until 0.12 s, then settled.
    let extra = if time < 0.06 {
        pop
    } else if time < 0.12 {
        (pop * 0.5).floor()
    } else {
        0.0
    };
    let s = base + extra - if far { 1.0 } else { 0.0 };
    s.max(2.0)
}

/// Screen pixels per font pixel at `step`, for a number that settles at `settled` steps and a screen scale of `scale`.
/// Normally a whole number, so the glyphs stay crisp. On small screens both steps can round to the same one, which would
/// lose the pop: the glyph is then drawn scaled by `step / settled` for those few frames.
fn font_pixels(step: f32, settled: f32, scale: f32) -> f32 {
    let whole = |s: f32| (s * scale / 2.0).round().max(1.0);
    if step > settled && whole(step) == whole(settled) {
        whole(settled) * step / settled
    } else {
        whole(step)
    }
}

/// Where the number sits relative to its anchor, in screen pixels, `u` being the screen height over 720 (so the arc
/// scales with the window). The path leans to `side` (-1 or 1): fast out, up, and a little back down at the end.
fn arc(kind: Kind, t: f32, side: f32, u: f32) -> Vec2 {
    let (reach, lift, drop) = match kind {
        Kind::Hit => (42.0, 96.0, 64.0),
        Kind::Crit => (60.0, 124.0, 82.0),
        Kind::Hurt => (28.0, 56.0, 40.0),
    };
    // Eased sideways travel, a rising parabola (peak about 70 % through).
    let x = side * reach * (1.0 - (1.0 - t).powi(2));
    let y = -(lift * t - drop * t * t);
    Vec2::new(x, y) * u
}

/// Draws `n` with its centre at `anchor` plus the arc offset. `screen_h` is the height of the screen in points.
pub fn paint(painter: &Painter, anchor: Pos2, screen_h: f32, n: &Number) {
    let text = n.text.trim_end_matches('!');
    if text.is_empty() {
        return;
    }
    let age = n.age.clamp(0.0, 1.0);
    let time = age * n.life;
    let u = (screen_h / 720.0).clamp(0.6, 2.0);
    let side = if n.seed & 1 == 0 { 1.0 } else { -1.0 };
    let mut centre = anchor + arc(n.kind, age, side, u);
    // Never leave the top of the screen: a number over a head near the top edge stays readable.
    centre.y = centre.y.max(painter.clip_rect().top() + 34.0 * u);
    // Fade over the last third, with a quick fade-in so the first frame does not flash at full size.
    let alpha = smooth(age / 0.04) * (1.0 - smooth((age - 0.62) / 0.38));
    if alpha <= 0.0 {
        return;
    }

    // Whole font pixels, so the glyphs stay crisp. The digits are 10 font pixels tall, so two steps make one of them; the
    // screen scale is rounded to a whole number (below 1080 p it is 1).
    let pixels_per_point = painter.ctx().pixels_per_point();
    let step = step_at(n.kind, time, n.far);
    let em = crate::menu::look::NUMBER_PIXEL_EM;
    let settled = step_at(n.kind, f32::INFINITY, n.far);
    let pixels = font_pixels(step, settled, (screen_h / 540.0).round().max(1.0));
    // Built here, not through `number_font`, which only has the two interface sizes.
    let font = egui::FontId::new(pixels * em, crate::menu::look::number_font(em).family);
    // The outline is half as thick as a digit's stroke at the smallest size.
    let px = pixels * 2.0;

    let layout = |colour_of: &dyn Fn(usize, usize) -> Color32| {
        let mut job = LayoutJob::default();
        let count = text.chars().count();
        for (i, ch) in text.chars().enumerate() {
            job.append(
                &ch.to_string(),
                0.0,
                TextFormat {
                    font_id: font.clone(),
                    color: colour_of(i, count),
                    ..Default::default()
                },
            );
        }
        painter.layout_job(job)
    };
    let main = layout(&|_, _| Color32::WHITE);
    let size = main.size();
    let pos = Pos2::new(
        ((centre.x - size.x / 2.0) * pixels_per_point).round() / pixels_per_point,
        ((centre.y - size.y / 2.0) * pixels_per_point).round() / pixels_per_point,
    );

    // The outline: eight shade copies, and a soft drop shadow under them.
    let o = (px * 0.5).round().max(1.0);
    let shade = rgba(SHADE, alpha * 0.9);
    let drop = rgba(SHADE, alpha * 0.45);
    painter.add(Shape::Text(
        TextShape::new(pos + Vec2::new(o, o * 2.0), main.clone(), drop)
            .with_override_text_color(drop),
    ));
    for (dx, dy) in [
        (-1.0, 0.0),
        (1.0, 0.0),
        (0.0, -1.0),
        (0.0, 1.0),
        (-1.0, -1.0),
        (1.0, -1.0),
        (-1.0, 1.0),
        (1.0, 1.0),
    ] {
        painter.add(Shape::Text(
            TextShape::new(pos + Vec2::new(dx * o, dy * o), main.clone(), shade)
                .with_override_text_color(shade),
        ));
    }

    // The fill: bands two font pixels tall, each laid out with its own per-digit colours.
    let band = (px * 2.0).max(1.0);
    let bands = (size.y / band).ceil().max(1.0) as usize;
    for b in 0..bands {
        let y0 = pos.y + b as f32 * band;
        let y1 = if b + 1 == bands {
            pos.y + size.y + 2.0
        } else {
            y0 + band
        };
        let y = (b as f32 + 0.5) / bands as f32;
        let g = layout(&|i, count| {
            let x = (i as f32 + 0.5) / count as f32;
            rgba(colour(n.kind, x, y, time), alpha)
        });
        let clip = Rect::from_min_max(
            Pos2::new(pos.x - 2.0, if b == 0 { y0 - 2.0 } else { y0 }),
            Pos2::new(pos.x + size.x + 2.0, y1),
        );
        painter
            .with_clip_rect(clip.intersect(painter.clip_rect()))
            .add(Shape::Text(TextShape::new(pos, g, Color32::WHITE)));
    }

    // Crit icons, one each side. Same treatment as the digits: a shade outline, and the sweep and the top-to-bottom
    // gradient applied cell by cell (the left icon continues the sweep from before the digits, the right icon after).
    // They pop in a cell larger with the number.
    if let (Kind::Crit, Some(icon)) = (n.kind, n.icon) {
        let cell = (px * 0.5).round().max(2.0) + if time < 0.12 { 1.0 } else { 0.0 };
        let side = cell * 14.0;
        let gap = px * 1.5 + o;
        let top = (pos.y + size.y / 2.0 - side / 2.0).round();
        let fade = alpha * smooth(time / 0.08);
        for (x, x0) in [(pos.x - gap - side, -0.3), (pos.x + size.x + gap, 1.0)] {
            icon_cells(
                painter,
                icon,
                Pos2::new(x.round(), top),
                cell,
                o,
                fade,
                |cx, cy| colour(Kind::Crit, x0 + 0.3 * cx, cy, time),
            );
        }
    }
}

/// Draws a 14 by 14 icon from its cells: every set cell in `tint(x, y)` (0 to 1 across and down the icon), under an
/// outline `o` points wide in the shade colour and a soft drop shadow, all in one mesh of plain quads.
fn icon_cells(
    painter: &Painter,
    icon: &crate::menu::sprite::Mono,
    at: Pos2,
    cell: f32,
    o: f32,
    alpha: f32,
    tint: impl Fn(f32, f32) -> [u8; 3],
) {
    let mut mesh = egui::Mesh::default();
    let cells: Vec<(usize, usize)> = icon
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.bytes()
                .enumerate()
                .filter(|(_, ch)| *ch != b'.')
                .map(move |(x, _)| (x, y))
        })
        .collect();
    let quad = |x: usize, y: usize, grow: f32, shift: Vec2| {
        Rect::from_min_size(
            at + Vec2::new(x as f32 * cell, y as f32 * cell) + shift - Vec2::splat(grow),
            Vec2::splat(cell + grow * 2.0),
        )
    };
    for &(x, y) in &cells {
        mesh.add_colored_rect(
            quad(x, y, o, Vec2::new(o, o * 2.0)),
            rgba(SHADE, alpha * 0.45),
        );
    }
    for &(x, y) in &cells {
        mesh.add_colored_rect(quad(x, y, o, Vec2::ZERO), rgba(SHADE, alpha * 0.9));
    }
    for &(x, y) in &cells {
        let c = tint((x as f32 + 0.5) / 14.0, (y as f32 + 0.5) / 14.0);
        mesh.add_colored_rect(quad(x, y, 0.0, Vec2::ZERO), rgba(c, alpha));
    }
    painter.add(Shape::mesh(mesh));
}

/// A still sheet of every look at several ages, for a capture or a quick look: set `TERRANE_DAMAGE_LAB=1` and any
/// scene with the HUD shows it. Rows: hit, crit, hurt. Columns: ages across a life.
pub fn lab(painter: &Painter, screen: Rect, icon: Option<&'static crate::menu::sprite::Mono>) {
    const AGES: [f32; 8] = [0.02, 0.07, 0.12, 0.22, 0.38, 0.55, 0.72, 0.88];
    let rows: [(Kind, &str, bool); 3] = [
        (Kind::Hit, "27", false),
        (Kind::Crit, "128", false),
        (Kind::Hurt, "-14", false),
    ];
    let w = screen.width() / (AGES.len() as f32 + 0.5);
    let h = screen.height() * 0.3;
    painter.rect_filled(
        screen,
        0.0,
        Color32::from_rgba_unmultiplied(0x2A, 0x2E, 0x50, 200),
    );
    for (r, (kind, text, far)) in rows.iter().enumerate() {
        for (c, age) in AGES.iter().enumerate() {
            let anchor = Pos2::new(
                screen.left() + w * (c as f32 + 0.8),
                screen.top() + h * (r as f32 + 0.8) + h * 0.2,
            );
            paint(
                painter,
                anchor,
                screen.height(),
                &Number {
                    text,
                    kind: *kind,
                    age: *age,
                    seed: c as u32 * 3 + 1,
                    life: 0.9,
                    far: *far,
                    icon,
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_number_pops_at_every_screen_scale() {
        for kind in [Kind::Hit, Kind::Hurt, Kind::Crit] {
            for far in [false, true] {
                for scale in [1.0, 2.0, 3.0, 4.0] {
                    let settled = step_at(kind, f32::INFINITY, far);
                    let at = |t| font_pixels(step_at(kind, t, far), settled, scale);
                    assert!(at(0.0) > at(1.0), "{far} {scale}");
                    assert_eq!(at(1.0).fract(), 0.0);
                }
            }
        }
    }
}
