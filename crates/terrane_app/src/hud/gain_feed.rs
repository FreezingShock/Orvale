//! The outlined number the pickup streak counts with (`hud/streak.rs`).
use crate::menu::look::{digits_width, paint_digits};
use egui::{vec2, Align2, Color32};

/// An RGB colour, as the game's palette gives them.
pub type Rgb = [u8; 3];

/// The outline's colour: the rarity colour darkened (never black, so it keeps its hue).
fn outline_colour(c: Rgb) -> Rgb {
    [
        (c[0] as f32 * 0.3) as u8,
        (c[1] as f32 * 0.3) as u8,
        (c[2] as f32 * 0.3) as u8,
    ]
}

/// A number in the pixel number face with a hard outline one font pixel thick: the outline colour eight times round,
/// then the fill on top.
pub(super) fn stroked(
    p: &egui::Painter,
    at: egui::Pos2,
    text: &str,
    size: f32,
    fill: Rgb,
    fade: f32,
) -> f32 {
    let col = |c: Rgb, a: f32| Color32::from_rgba_unmultiplied(c[0], c[1], c[2], (a * 255.0) as u8);
    let width = digits_width(p, text, size, Color32::WHITE);
    // Two points at the usual size: twice the number face's font pixel, so the outline holds on bright ground.
    let t = (size / crate::menu::look::NUMBER_PIXEL_EM).round().max(1.0) * 2.0;
    let dark = col(outline_colour(fill), fade);
    for (dx, dy) in [
        (-1.0, -1.0),
        (0.0, -1.0),
        (1.0, -1.0),
        (-1.0, 0.0),
        (1.0, 0.0),
        (-1.0, 1.0),
        (0.0, 1.0),
        (1.0, 1.0),
    ] {
        paint_digits(
            p,
            at + vec2(dx * t, dy * t),
            Align2::LEFT_CENTER,
            text,
            size,
            dark,
        );
    }
    paint_digits(p, at, Align2::LEFT_CENTER, text, size, col(fill, fade));
    width
}
