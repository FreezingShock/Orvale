//! The COLORFUL tag: a header pill for coloured items (dyed beds, wool, carpets, banners, dyes). Its label and its
//! inner strokes carry a rainbow that drifts steadily to the right. Nothing is stored between frames: the hue is
//! a pure function of position and the UI clock, and the only shapes are one fill, a few dozen short line segments
//! and one label glyph each.

use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{pos2, vec2, Align2, Color32, Painter, Rect, Stroke};
use terrane_app::hud::tip_body as body;
use terrane_app::menu::look::chamfer_points;
use terrane_app::menu::plate::col;
use terrane_app::menu::tooltip::{pill_width, PILL_SIZE};

pub const LABEL: &str = "COLORFUL";
/// Seconds for the rainbow to travel one full turn of the hue wheel.
const PERIOD: f32 = 3.2;
/// How much hue one point of width spans, in turns. Smaller is a slower, broader gradient.
/// The fill's own, slower and opposite drift.
const SLOW_PERIOD: f32 = 8.0;
const SLOW_SPREAD: f32 = 1.0 / 140.0;
const SPREAD: f32 = 1.0 / 90.0;

/// The pill's width.
pub fn width(p: &Painter) -> f32 {
    pill_width(p, LABEL, false)
}

/// A rainbow colour at a hue in turns, bright but not white, so it reads on the dark fill.
fn rainbow(turns: f32, sat: f32, val: f32) -> [u8; 3] {
    let h = turns.rem_euclid(1.0) * 6.0;
    let f = h - h.floor();
    let (q, t) = (1.0 - sat * f, 1.0 - sat * (1.0 - f));
    let (r, g, b) = match h as u32 {
        0 => (1.0, t, 1.0 - sat),
        1 => (q, 1.0, 1.0 - sat),
        2 => (1.0 - sat, 1.0, t),
        3 => (1.0 - sat, q, 1.0),
        4 => (t, 1.0 - sat, 1.0),
        _ => (1.0, 1.0 - sat, q),
    };
    let c = |x: f32| (x * val * 255.0).round() as u8;
    [c(r), c(g), c(b)]
}

/// Draws the pill in `r`. `time` is the UI clock in seconds.
pub fn pill(p: &Painter, r: Rect, time: f64) {
    let phase = (time as f32 / PERIOD).fract();
    let hue = |x: f32| -phase + (x - r.left()) * SPREAD;
    // The shared pill supplies the fill, gloss, foot and outline, so the shape is exactly the other pills'. Its label
    // is left empty: the rainbow letters and inner line are drawn over it below.
    terrane_app::menu::tooltip::pill(p, r, "", [44, 46, 58], [232, 234, 242], [58, 61, 76]);
    // The two-tone fill: a dark, tinted rainbow that drifts the other way at under half the speed of the letters.
    let body_rect = r.shrink(2.0);
    let pts = chamfer_points(body_rect, 2.0);
    let slow = (time as f32 / SLOW_PERIOD).fract();
    let tint = |x: f32| {
        let c = rainbow(slow + (x - r.left()) * SLOW_SPREAD, 0.6, 0.34);
        col(c, 1.0)
    };
    let mut mesh = Mesh::default();
    mesh.vertices.push(Vertex {
        pos: body_rect.center(),
        uv: WHITE_UV,
        color: tint(body_rect.center().x),
    });
    for q in &pts {
        mesh.vertices.push(Vertex {
            pos: *q,
            uv: WHITE_UV,
            color: tint(q.x),
        });
    }
    for i in 0..pts.len() as u32 {
        mesh.indices
            .extend_from_slice(&[0, 1 + i, 1 + (i + 1) % pts.len() as u32]);
    }
    p.add(egui::Shape::mesh(mesh));
    // The gloss and foot of the shared pill, again over the new fill.
    p.rect_filled(
        Rect::from_min_max(r.min + vec2(2.0, 2.0), pos2(r.right() - 2.0, r.center().y)),
        0.0,
        Color32::from_white_alpha(22),
    );
    p.rect_filled(
        Rect::from_min_max(
            pos2(r.left() + 2.0, r.bottom() - 4.0),
            r.max - vec2(2.0, 2.0),
        ),
        0.0,
        Color32::from_black_alpha(46),
    );
    // Same inset and cut as the shared pill's inner line.
    let inner = chamfer_points(r.shrink(2.0), 2.0);
    for i in 0..inner.len() {
        let (a, b) = (inner[i], inner[(i + 1) % inner.len()]);
        let steps = ((b - a).length() / 4.0).ceil().max(1.0) as usize;
        for s in 0..steps {
            let (t0, t1) = (s as f32 / steps as f32, (s + 1) as f32 / steps as f32);
            let (p0, p1) = (a + (b - a) * t0, a + (b - a) * t1);
            let c = rainbow(hue((p0.x + p1.x) * 0.5), 0.75, 1.0);
            p.line_segment([p0, p1], Stroke::new(1.0_f32, col(c, 1.0)));
        }
    }
    // The label: one glyph at a time, so each letter takes its own hue. A one-point dark shadow keeps it readable.
    let font = body(PILL_SIZE);
    let total = p
        .layout_no_wrap(LABEL.to_string(), font.clone(), Color32::WHITE)
        .size()
        .x;
    let mut x = r.center().x - total * 0.5;
    let y = r.center().y;
    for ch in LABEL.chars() {
        let s = ch.to_string();
        let w = p
            .layout_no_wrap(s.clone(), font.clone(), Color32::WHITE)
            .size()
            .x;
        let c = rainbow(hue(x + w * 0.5), 0.55, 1.0);
        p.text(
            pos2(x, y + 1.0),
            Align2::LEFT_CENTER,
            &s,
            font.clone(),
            Color32::from_black_alpha(210),
        );
        p.text(
            pos2(x, y),
            Align2::LEFT_CENTER,
            &s,
            font.clone(),
            col(c, 1.0),
        );
        x += w;
    }
}
