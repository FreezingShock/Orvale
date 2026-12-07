//! Translucent colours the way egui 0.31 made them, so the shipped look does not shift on the egui 0.37 upgrade.
//!
//! egui 0.37 multiplies a translucent colour by its alpha in sRGB space. egui 0.31 did it in linear light, which is
//! the light the menus and HUD were tuned on: a 0.31 translucent orange over glass comes out lighter than the same
//! colour premultiplied in sRGB. These helpers keep the 0.31 maths. Use them in place of
//! `Color32::from_rgba_unmultiplied` and `Color32::to_srgba_unmultiplied`.

use egui::ecolor::{gamma_u8_from_linear_f32, linear_f32_from_gamma_u8};
use egui::Color32;

/// A colour from straight (not premultiplied) sRGB with an alpha byte, premultiplied in linear light.
pub fn unmultiplied(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    match a {
        0 => Color32::TRANSPARENT,
        255 => Color32::from_rgb(r, g, b),
        a => {
            let alpha = a as f32 / 255.0;
            let premultiply = |v: u8| gamma_u8_from_linear_f32(linear_f32_from_gamma_u8(v) * alpha);
            Color32::from_rgba_premultiplied(premultiply(r), premultiply(g), premultiply(b), a)
        }
    }
}

/// The straight (unmultiplied) sRGBA of a colour made by [`unmultiplied`] or by egui, dividing the alpha out in
/// linear light.
pub fn straight(c: Color32) -> [u8; 4] {
    let [r, g, b, a] = c.to_array();
    match a {
        0 | 255 => [r, g, b, a],
        a => {
            let alpha = a as f32 / 255.0;
            let straighten = |v: u8| gamma_u8_from_linear_f32(linear_f32_from_gamma_u8(v) / alpha);
            [straighten(r), straighten(g), straighten(b), a]
        }
    }
}

/// An image from straight RGBA bytes, premultiplied as [`unmultiplied`] does (egui 0.31's `ColorImage` maths).
pub fn image(size: [usize; 2], rgba: &[u8]) -> egui::ColorImage {
    assert_eq!(
        size[0] * size[1] * 4,
        rgba.len(),
        "size: {size:?}, rgba.len(): {}",
        rgba.len()
    );
    let pixels = rgba
        .chunks_exact(4)
        .map(|p| unmultiplied(p[0], p[1], p[2], p[3]))
        .collect();
    egui::ColorImage {
        size,
        pixels,
        source_size: egui::Vec2::new(size[0] as f32, size[1] as f32),
    }
}
