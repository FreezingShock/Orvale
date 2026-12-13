//! Tooltip motion: the hover clock (fade and slide in, staggered rows, hold-Shift), and the rarity frame's life
//! (a light running round the border, twinkling sparkles, a pulsing glow). Nate picked the loud shimmer, 12 Dec.
//!
//! The clock is kept per hovered item: it restarts when the tooltip was gone for a moment or the item changes, so a
//! new hover always plays its entrance, and Shift counts only while it is physically held on the item shown.

use egui::{pos2, Color32, Context, Id, Painter, Pos2, Rect, Stroke};
use orvale_core::gameplay::rarity::Rarity;
use terrane_app::hud::colour;
use terrane_app::menu::tooltip::{mix, sparkle};
use terrane_ui::motion::{out_cubic, stagger};

/// A tooltip that was not drawn for this long starts its entrance again.
const GAP: f64 = 0.12;
/// Seconds of the whole entrance (fade, slide) and of the row stagger.
pub const ENTER: f32 = 0.20;
pub const ROWS: f32 = 0.45;

#[derive(Clone, Copy, Default)]
struct State {
    who: u64,
    start: f64,
    seen: f64,
    shift: bool,
    shift_start: f64,
}

/// One frame of a tooltip's clock.
#[derive(Clone, Copy, Debug)]
pub struct Anim {
    /// Seconds since this hover began.
    pub t: f32,
    /// The entrance, 0 to 1, eased out.
    pub enter: f32,
    /// Absolute time, for loops.
    pub time: f32,
    /// Shift is held right now, on this item.
    pub shift: bool,
    /// Seconds Shift has been held on this item.
    pub shift_t: f32,
}

impl Anim {
    /// How far row `i` of `n` has come in, 0 to 1, as the stagger plays.
    pub fn row(&self, i: usize, n: usize) -> f32 {
        stagger(i, n, (self.t / ROWS).clamp(0.0, 1.0))
    }
}

/// Steps the clock for the item `who` (a hash of what is shown) and requests the next frame.
pub fn tick(ctx: &Context, who: u64) -> Anim {
    let (now, shift, dt) = ctx.input(|i| (i.time, i.modifiers.shift, f64::from(i.unstable_dt)));
    let id = Id::unique("hud_tip_motion");
    let mut st = ctx.data(|d| d.get_temp::<State>(id)).unwrap_or_default();
    if st.who != who || now - st.seen > GAP + 2.0 * dt {
        st = State {
            who,
            start: now,
            ..State::default()
        };
        // Shift held while the pointer arrives counts from the start, so the reveal plays.
    }
    if shift && !st.shift {
        st.shift_start = now;
    }
    st.shift = shift;
    st.seen = now;
    ctx.data_mut(|d| d.insert_temp(id, st));
    ctx.request_repaint();
    let capture = std::env::var_os("TERRANE_TIP_EXPAND").is_some();
    let t = (now - st.start) as f32;
    Anim {
        t,
        enter: out_cubic((t / ENTER).clamp(0.0, 1.0)),
        time: now as f32,
        shift: shift || capture,
        shift_t: if capture {
            t
        } else {
            (now - st.shift_start) as f32
        },
    }
}

/// A point on the rectangle's outline, `s` points along it from the top-left corner, clockwise.
fn along(r: Rect, s: f32) -> Pos2 {
    let (w, h) = (r.width(), r.height());
    let per = 2.0 * (w + h);
    let mut s = s.rem_euclid(per);
    if s < w {
        return pos2(r.left() + s, r.top());
    }
    s -= w;
    if s < h {
        return pos2(r.right(), r.top() + s);
    }
    s -= h;
    if s < w {
        return pos2(r.right() - s, r.bottom());
    }
    s -= w;
    pos2(r.left(), r.bottom() - s)
}

/// How lively a rarity's frame is: (runners round the border, sparkles, glow strength).
fn life(rar: Rarity) -> (usize, usize, f32) {
    match rar {
        Rarity::Common => (0, 0, 0.0),
        Rarity::Uncommon => (1, 0, 0.0),
        Rarity::Rare => (1, 1, 0.0),
        Rarity::Epic => (2, 3, 0.35),
        Rarity::Legendary => (2, 5, 0.55),
        Rarity::Mythic => (3, 7, 0.75),
        Rarity::Divine => (4, 9, 1.0),
    }
}

/// The glow behind the plate: soft rings round it that breathe, and one ring that bursts outward on arrival.
/// Drawn before the plate, so only what lies outside the plate shows.
pub fn glow(p: &Painter, r: Rect, rar: Rarity, a: &Anim) {
    let (_, _, g) = life(rar);
    let rgb = rar.colour();
    if g > 0.0 {
        let breathe = 0.5 + 0.5 * (a.time * (1.2 + 0.4 * g)).sin();
        for i in 0..4 {
            let grow = 2.0 + i as f32 * 3.0;
            let alpha = (0.20 - i as f32 * 0.045) * g * (0.55 + 0.45 * breathe);
            let c = Color32::from_rgba_unmultiplied(
                rgb[0],
                rgb[1],
                rgb[2],
                (alpha.clamp(0.0, 1.0) * 255.0) as u8,
            );
            p.rect_stroke(
                r.expand(grow),
                4.0,
                Stroke::new(3.0, c),
                egui::StrokeKind::Outside,
            );
        }
    }
    // The arrival burst: one ring flying out and fading, for Rare and up.
    if rar >= Rarity::Rare && a.t < 0.45 {
        let k = out_cubic(a.t / 0.45);
        let c = Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], ((1.0 - k) * 150.0) as u8);
        p.rect_stroke(
            r.expand(2.0 + 12.0 * k),
            6.0,
            Stroke::new(2.0, c),
            egui::StrokeKind::Outside,
        );
    }
}

/// The light running round the border and the twinkling sparkles, drawn over the plate.
pub fn shimmer(p: &Painter, r: Rect, rar: Rarity, a: &Anim) {
    let (runners, sparks, _) = life(rar);
    let rgb = rar.colour();
    let per = 2.0 * (r.width() + r.height());
    let hot = mix(rgb, [255, 255, 255], 0.75);
    let speed = 90.0 + 20.0 * runners as f32;
    for k in 0..runners {
        let head = a.time * speed + per * k as f32 / runners as f32;
        const TAIL: f32 = 70.0;
        const STEPS: usize = 14;
        for i in 0..STEPS {
            let f = i as f32 / STEPS as f32;
            let s0 = head - f * TAIL;
            let s1 = head - (f + 1.0 / STEPS as f32) * TAIL;
            let alpha = ((1.0 - f) * 0.95 * 255.0) as u8;
            let col = mix(hot, rgb, f);
            let c = Color32::from_rgba_unmultiplied(col[0], col[1], col[2], alpha);
            p.line_segment([along(r, s0), along(r, s1)], Stroke::new(2.0, c));
        }
    }
    for i in 0..sparks {
        // Each sparkle lives 1.6 s at a place that depends on its slot and its turn, so they wander the border.
        let period = 1.6 + (i % 3) as f32 * 0.3;
        let phase = a.time / period + i as f32 * 0.37;
        let turn = phase.floor();
        let f = phase - turn;
        let seed = (i as f32 + 1.0) * 12.9898 + turn * 78.233;
        let pos = (seed.sin() * 43758.547).fract().abs();
        let env = (f * std::f32::consts::PI).sin();
        if env < 0.05 {
            continue;
        }
        let c = along(r, pos * per);
        let col = mix(hot, [255, 255, 255], 0.3);
        sparkle(
            p,
            pos2(c.x.round(), c.y.round()),
            Color32::from_rgba_unmultiplied(col[0], col[1], col[2], (env * 255.0) as u8),
        );
    }
    // A slow bright pulse on the border colour itself.
    let pulse = 0.5 + 0.5 * (a.time * 2.0).sin();
    if rar >= Rarity::Epic {
        let c = colour(mix(rgb, [255, 255, 255], 0.5));
        let c = Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (pulse * 70.0) as u8);
        p.rect_stroke(r, 0.0, Stroke::new(1.0, c), egui::StrokeKind::Inside);
    }
}
