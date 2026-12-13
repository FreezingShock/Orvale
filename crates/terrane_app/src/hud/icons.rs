//! Small icons drawn from shapes on a 12 by 12 grid, the same each time: a flame, the inventory's bag and the creative grid.
//! The HUD's buttons use them at 3 points a cell; the Pack's header uses them larger.
use egui::{Painter, Pos2, Rect, Vec2};

/// A flat colour as three bytes.
type Rgb = [u8; 3];
const GLOW: Rgb = [0xFB, 0xD5, 0x8A];
const EMBER: Rgb = [0xF7, 0xB4, 0x5A];
const EMBER_PRESSED: Rgb = [0xD8, 0x91, 0x3F];
const SHADE: Rgb = [0x16, 0x1A, 0x2C];

/// Paints an `n` by `n` pixel icon centred on `at`, each cell `px` points across. A cell is part of the shape
/// when `inside` says so at its centre. A part cell with a cell outside the shape beside it is the rim and takes
/// `edge`; the other part cells take `fill`. The icon is generated from these rules, so it draws the same each time.
#[allow(clippy::too_many_arguments)]
pub fn pixel_icon(
    p: &Painter,
    at: Pos2,
    n: i32,
    px: f32,
    inside: impl Fn(f32, f32) -> bool,
    fill: impl Fn(f32, f32) -> Rgb,
    edge: Rgb,
) {
    let origin = at - Vec2::splat(n as f32 * px / 2.0);
    let on = |x: i32, y: i32| {
        (0..n).contains(&x) && (0..n).contains(&y) && inside(x as f32 + 0.5, y as f32 + 0.5)
    };
    for y in 0..n {
        for x in 0..n {
            if !on(x, y) {
                continue;
            }
            let rim = !on(x - 1, y) || !on(x + 1, y) || !on(x, y - 1) || !on(x, y + 1);
            let c = if rim {
                edge
            } else {
                fill(x as f32 + 0.5, y as f32 + 0.5)
            };
            p.rect_filled(
                Rect::from_min_size(origin + Vec2::new(x as f32, y as f32) * px, Vec2::splat(px)),
                0.0,
                super::colour(c),
            );
        }
    }
}

/// A flame icon: a flame with a bright core on a log, generated from shapes on a 12 by 12 grid.
pub fn flame(p: &Painter, at: Pos2, px: f32) {
    let inside = |x: f32, y: f32| {
        let body = ((x - 6.0) / 4.3).powi(2) + ((y - 7.4) / 3.9).powi(2) <= 1.0 && y < 10.5;
        let tip = ((x - 6.0) / 1.9).powi(2) + ((y - 3.0) / 2.6).powi(2) <= 1.0;
        let flick = ((x - 3.6) / 1.1).powi(2) + ((y - 5.6) / 1.4).powi(2) <= 1.0;
        let log = (1.5..=10.5).contains(&x) && (10.5..=11.8).contains(&y);
        body || tip || flick || log
    };
    let fill = |x: f32, y: f32| {
        if y >= 10.5 {
            return [0x8A, 0x5A, 0x3C];
        }
        let d = (((x - 6.0) / 2.4).powi(2) + ((y - 8.0) / 2.4).powi(2)).sqrt();
        if d < 1.0 {
            GLOW
        } else if d < 1.9 {
            EMBER
        } else {
            EMBER_PRESSED
        }
    };
    pixel_icon(p, at, 12, px, inside, fill, SHADE);
}

/// The Pack's icon: a leather bag with a handle and a flap, generated from shapes on a 12 by 12 grid.
pub fn bag(p: &Painter, at: Pos2, px: f32) {
    let inside = |x: f32, y: f32| {
        let body = (2.5..=9.5).contains(&x) && (5.0..=10.6).contains(&y);
        let d = ((x - 6.0).powi(2) + (y - 5.0).powi(2)).sqrt();
        let handle = (2.0..=3.1).contains(&d) && y <= 5.0;
        body || handle
    };
    let fill = |_x: f32, y: f32| {
        if y < 5.0 {
            [0x8A, 0x5A, 0x3C]
        } else if y < 6.6 {
            [0xB0, 0x7A, 0x4E]
        } else if y < 7.4 {
            [0x5E, 0x3A, 0x28]
        } else {
            [0x8A, 0x5A, 0x3C]
        }
    };
    pixel_icon(p, at, 12, px, inside, fill, SHADE);
}

/// The creative grid's icon: four blocks of colour in a square, a catalogue of every item, generated from shapes on a
/// 12 by 12 grid. A spark of light sits on the top-left block.
pub fn creative(p: &Painter, at: Pos2, px: f32) {
    let span = |v: f32| (1.0..=5.6).contains(&v) || (6.4..=11.0).contains(&v);
    let inside = |x: f32, y: f32| span(x) && span(y);
    let fill = |x: f32, y: f32| {
        if (2.0..3.0).contains(&x) && (2.0..3.0).contains(&y) {
            return GLOW;
        }
        match (x < 6.0, y < 6.0) {
            (true, true) => EMBER,
            (false, true) => [0x7F, 0xB8, 0xE0],
            (true, false) => [0x9C, 0xC2, 0x7E],
            (false, false) => [0xC4, 0x9A, 0xE0],
        }
    };
    pixel_icon(p, at, 12, px, inside, fill, SHADE);
}

/// The enchanting table's icon: a four-point spark in violet and rose with a pale core, on a 12 by 12 grid.
pub fn spark(p: &Painter, at: Pos2, px: f32) {
    let inside = |x: f32, y: f32| {
        let (dx, dy) = ((x - 6.0).abs(), (y - 6.0).abs());
        // A four-point star: long thin arms along the axes, a round centre.
        dx.powf(0.55) + dy.powf(0.55) <= 2.5
    };
    let fill = |x: f32, y: f32| {
        let d = ((x - 6.0).powi(2) + (y - 6.0).powi(2)).sqrt();
        if d < 1.3 {
            GLOW
        } else if d < 3.2 {
            [0xE8, 0x9C, 0xD8]
        } else {
            [0xA0, 0x78, 0xE0]
        }
    };
    pixel_icon(p, at, 12, px, inside, fill, SHADE);
}
