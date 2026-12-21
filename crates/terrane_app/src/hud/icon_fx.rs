//! Icon polish: an enchant shimmer, rarity sparkles and a pickup burst, all drawn on top of an item's icon in screen
//! space. Everything is derived from the stack itself (its enchants and its rarity), so an item added later gets it
//! with no per-item work. Look only, and all of it sits behind one toggle (`TERRANE_ICON_FX=0` turns it off, or
//! `set_enabled`). The maths is stateless (a function of the clock and a hash of the item), so nothing is stored or
//! allocated per slot.
use egui::epaint::Vertex;
use egui::{Color32, Mesh, Painter, Pos2, Rect, Stroke, TextureId};
use std::sync::atomic::{AtomicU32, AtomicU8, Ordering};
use std::time::Duration;

/// Seconds between the start of one sheen sweep and the next.
const SWEEP_EVERY: f32 = 2.6;
/// Seconds one sweep takes to cross the icon.
const SWEEP_TIME: f32 = 0.95;
/// Peak brightness of the sheen band, 0 to 1 (medium).
const SHEEN_PEAK: f32 = 0.62;
/// Brightness of the faint violet tint that breathes over an enchanted icon at rest.
const TINT_BASE: f32 = 0.10;
/// How long a pickup burst lives, in seconds.
pub const BURST_TIME: f32 = 0.55;

/// 0 = unset (read the environment on first use), 1 = off, 2 = on.
static STATE: AtomicU8 = AtomicU8::new(0);

/// Whether the effects draw. Defaults on; `TERRANE_ICON_FX=0` turns them off.
pub fn enabled() -> bool {
    match STATE.load(Ordering::Relaxed) {
        1 => false,
        2 => true,
        _ => {
            let on = std::env::var("TERRANE_ICON_FX").map_or(true, |v| v != "0");
            STATE.store(if on { 2 } else { 1 }, Ordering::Relaxed);
            on
        }
    }
}

/// A capture's fixed clock in seconds, as `f32` bits (NaN bits mean none: the real clock).
static CLOCK: AtomicU32 = AtomicU32::new(u32::MAX);

/// Holds the effects' clock at `t` seconds so a capture shows one moment of the animation; `None` goes back to the real
/// clock. Only the `hud_iconfx_*` captures set it.
pub fn set_clock(t: Option<f32>) {
    CLOCK.store(t.map_or(u32::MAX, f32::to_bits), Ordering::Relaxed);
}

/// The clock the effects read: a capture's held time, or the app's.
fn now(ctx: &egui::Context) -> f32 {
    let held = f32::from_bits(CLOCK.load(Ordering::Relaxed));
    if held.is_nan() {
        ctx.input(|i| i.time) as f32
    } else {
        held
    }
}

/// Turns the effects on or off (a setting or a capture).
pub fn set_enabled(on: bool) {
    STATE.store(if on { 2 } else { 1 }, Ordering::Relaxed);
}

/// What an icon asks for. The game works it out from the item's data (see `model::fx_wants`), so this module knows
/// nothing of items.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wants {
    /// The item is enchanted and the glint is on: the fill glint (a tint and a sweeping band) in `rgb`.
    pub shimmer: bool,
    /// The item is enchanted and the outline is on: a rim round the icon's shape in `rgb`.
    pub outline: bool,
    /// The enchant look's colour: the item's rarity colour.
    pub rgb: [u8; 3],
    /// Sparkles in this colour, with how many stars.
    pub sparkles: Option<([u8; 3], usize)>,
}

/// A cheap hash to a value in 0..1, for placing and phasing things from an item's key.
fn unit(seed: u64, salt: u64) -> f32 {
    let mut x = seed ^ salt.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    (x >> 40) as f32 / (1u64 << 24) as f32
}

/// A hash of a string, for a seed.
pub fn seed_of(s: &str) -> u64 {
    s.bytes().fold(0xCBF2_9CE4_8422_2325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100_0000_01B3)
    })
}

/// The sheen's brightness at diagonal position `d` (0 top-left to 1 bottom-right) `t` seconds into the loop: a soft
/// band that crosses once per `SWEEP_EVERY`, then rests.
fn band(d: f32, t: f32) -> f32 {
    let phase = (t % SWEEP_EVERY) / SWEEP_TIME;
    if phase >= 1.0 {
        return 0.0;
    }
    let centre = -0.25 + 1.5 * phase;
    let x = (d - centre) / 0.16;
    (-x * x).exp()
}

/// Paints the glint over an icon, in `rgb`. `mask` is a white copy of the icon's alpha, so the light stays on the item
/// and never spills onto the empty corners. Drawn additively: it only ever brightens.
pub fn shimmer(p: &Painter, rect: Rect, mask: TextureId, rgb: [u8; 3], seed: u64, time: f32) {
    let t = time + unit(seed, 1) * SWEEP_EVERY;
    const N: usize = 9;
    let breathe = TINT_BASE * (0.6 + 0.4 * (time * 1.7 + unit(seed, 2) * 6.28).sin());
    let mut mesh = Mesh::with_texture(mask);
    for j in 0..=N {
        for i in 0..=N {
            let (u, v) = (i as f32 / N as f32, j as f32 / N as f32);
            let level = (breathe + SHEEN_PEAK * band((u + v) * 0.5, t)).clamp(0.0, 1.0);
            let k = |c: u8| (f32::from(c) * level) as u8;
            mesh.vertices.push(Vertex {
                pos: Pos2::new(
                    rect.left() + u * rect.width(),
                    rect.top() + v * rect.height(),
                ),
                uv: Pos2::new(u, v),
                color: Color32::from_rgba_premultiplied(k(rgb[0]), k(rgb[1]), k(rgb[2]), 0),
            });
        }
    }
    for j in 0..N {
        for i in 0..N {
            let a = (j * (N + 1) + i) as u32;
            let b = a + 1;
            let c = a + (N + 1) as u32;
            mesh.indices.extend_from_slice(&[a, b, c, b, c + 1, c]);
        }
    }
    p.add(egui::Shape::mesh(mesh));
}

/// Paints a rim round an icon's shape in `rgb`, under the icon: the white alpha `mask` drawn tinted at eight small
/// offsets, so a ring of colour shows past the icon's edge. Call it before the icon itself.
pub fn outline(p: &Painter, rect: Rect, mask: TextureId, rgb: [u8; 3]) {
    let d = (rect.width() * 0.05).clamp(1.0, 2.6);
    let col = Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], 235);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    for (dx, dy) in [
        (-1.0, 0.0),
        (1.0, 0.0),
        (0.0, -1.0),
        (0.0, 1.0),
        (-0.7, -0.7),
        (0.7, -0.7),
        (-0.7, 0.7),
        (0.7, 0.7),
    ] {
        p.image(mask, rect.translate(egui::vec2(dx * d, dy * d)), uv, col);
    }
}

/// A four-point star at `at`, `r` points from centre to tip, in `rgb` at `alpha`, with a white core.
fn star(p: &Painter, at: Pos2, r: f32, rgb: [u8; 3], alpha: f32) {
    let col = Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], (alpha * 255.0) as u8);
    let core = Color32::from_rgba_unmultiplied(255, 250, 235, (alpha * 255.0) as u8);
    let long = r;
    let short = r * 0.38;
    p.line_segment(
        [at - egui::vec2(long, 0.0), at + egui::vec2(long, 0.0)],
        Stroke::new(1.0, col),
    );
    p.line_segment(
        [at - egui::vec2(0.0, long), at + egui::vec2(0.0, long)],
        Stroke::new(1.0, col),
    );
    p.line_segment(
        [at - egui::vec2(short, short), at + egui::vec2(short, short)],
        Stroke::new(1.0, col),
    );
    p.line_segment(
        [
            at - egui::vec2(short, -short),
            at + egui::vec2(short, -short),
        ],
        Stroke::new(1.0, col),
    );
    p.circle_filled(at, 0.9, core);
}

/// Twinkling stars over an icon, in the given colour. Each star has its own spot and its own period, swells and
/// fades once per period and rests between.
pub fn sparkles(p: &Painter, rect: Rect, rgb: [u8; 3], count: usize, seed: u64, time: f32) {
    let rgb = rarity_light(rgb);
    let inner = rect.shrink(rect.width() * 0.16);
    for s in 0..count {
        let salt = 10 + s as u64 * 7;
        let period = 1.7 + unit(seed, salt) * 1.1;
        let t = time + unit(seed, salt + 1) * period;
        let cycle = (t / period).floor() as u64;
        let phase = (t % period) / period;
        // The star lives for the first 45% of its period.
        if phase > 0.45 {
            continue;
        }
        let k = phase / 0.45;
        let life = (k * std::f32::consts::PI).sin();
        // A new spot each cycle.
        let x = unit(seed, salt + 2 + cycle * 13);
        let y = unit(seed, salt + 3 + cycle * 13);
        let at = Pos2::new(
            inner.left() + x * inner.width(),
            inner.top() + y * inner.height(),
        );
        star(p, at, 1.5 + 2.6 * life, rgb, life);
    }
}

/// A colour lifted toward white, so a star reads as light and not as a dot of paint.
fn rarity_light(rgb: [u8; 3]) -> [u8; 3] {
    let m = |c: u8| (u16::from(c) + (255 - u16::from(c)) * 2 / 5) as u8;
    [m(rgb[0]), m(rgb[1]), m(rgb[2])]
}

/// The burst when an item lands in a slot: a ring that opens and sparks thrown outward, in the item's colour.
/// `age` is seconds since it landed; nothing draws past `BURST_TIME`.
pub fn burst(p: &Painter, centre: Pos2, rgb: [u8; 3], age: f32, seed: u64) {
    if !(0.0..BURST_TIME).contains(&age) {
        return;
    }
    let k = age / BURST_TIME;
    let out = 1.0 - (1.0 - k) * (1.0 - k) * (1.0 - k);
    let fade = (1.0 - k).powf(1.4);
    let light = rarity_light(rgb);
    let ring = Color32::from_rgba_unmultiplied(light[0], light[1], light[2], (fade * 150.0) as u8);
    p.circle_stroke(
        centre,
        8.0 + 18.0 * out,
        Stroke::new(1.5 * (1.0 - k) + 0.5, ring),
    );
    const SPARKS: usize = 10;
    for i in 0..SPARKS {
        let a = (i as f32 + unit(seed, i as u64) * 0.8) / SPARKS as f32 * std::f32::consts::TAU;
        let reach = 12.0 + 12.0 * unit(seed, 40 + i as u64);
        let d = reach * out;
        let at = centre + egui::vec2(a.cos(), a.sin()) * d;
        let tail = at - egui::vec2(a.cos(), a.sin()) * (3.0 * (1.0 - k));
        let col =
            Color32::from_rgba_unmultiplied(light[0], light[1], light[2], (fade * 255.0) as u8);
        p.line_segment([tail, at], Stroke::new(1.6 * (1.0 - k * 0.6), col));
    }
}

/// Draws whatever `w` asks for over an icon in `rect`; `key` seeds each icon's own phase. `mask` supplies the icon's alpha texture when the stack
/// shimmers (a closure, so the mask is only baked for items that need it). Asks for a repaint at about 30 Hz while
/// anything animates, so a still screen stays still.
pub fn decorate(p: &Painter, rect: Rect, w: Wants, key: &str, mask: impl FnOnce() -> TextureId) {
    if !enabled() || rect.width() < 18.0 {
        return;
    }
    if !w.shimmer && w.sparkles.is_none() {
        return;
    }
    let ctx = p.ctx();
    let time = now(ctx);
    let seed = seed_of(key);
    if w.shimmer {
        shimmer(p, rect, mask(), w.rgb, seed, time);
    }
    if let Some((rgb, n)) = w.sparkles {
        sparkles(p, rect, rgb, n, seed, time);
    }
    ctx.request_repaint_after(Duration::from_millis(33));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn band_rests_between_sweeps() {
        assert_eq!(band(0.5, SWEEP_TIME + 0.1), 0.0);
        assert!(band(0.5, SWEEP_TIME * 0.5) > 0.9);
    }

    #[test]
    fn unit_stays_in_range() {
        for s in 0..200 {
            let v = unit(seed_of("x"), s);
            assert!((0.0..1.0).contains(&v));
        }
    }
}
