//! The enchanted book's model: a small thick book in fine voxels, drawn with the item style's flat palette colours.
//! Its cover takes the colour of the enchant it carries (blue for a Normal enchant, light purple for a Gilded one,
//! red for a Pact: `enchant::glint`), with a gold spine band and clasp, cream pages, and glowing runes and gem. The
//! glow pieces are drawn unlit and the icon baker spills their colour into a halo, which is the book's glint.
//! A book with no enchant is a plain brown tome with no glow.
//!
//! No textures: every voxel is one palette colour.
use crate::gameplay::enchant;
use crate::gameplay::item::Gear;
use crate::item_look::{Form, Look, Piece, Rgb};

const PAGE: Rgb = [0xEE, 0xE2, 0xC6];
const PAGE_SHADE: Rgb = [0xCB, 0xBB, 0x9A];
const GOLD: Rgb = [0xD9, 0xA4, 0x41];
const GOLD_LIGHT: Rgb = [0xF0, 0xC0, 0x60];
const PLAIN: Rgb = [0x7A, 0x5A, 0x46];
const PLAIN_LIGHT: Rgb = [0x9A, 0x76, 0x5A];

fn piece(c: [f32; 3], s: [f32; 3], rgb: Rgb, glow: bool) -> Piece {
    Piece {
        min: [c[0] - s[0] / 2.0, c[1] - s[1] / 2.0, c[2] - s[2] / 2.0],
        max: [c[0] + s[0] / 2.0, c[1] + s[1] / 2.0, c[2] + s[2] / 2.0],
        rgb,
        glow,
    }
}

fn shade(c: Rgb, f: f32) -> Rgb {
    [
        (f32::from(c[0]) * f) as u8,
        (f32::from(c[1]) * f) as u8,
        (f32::from(c[2]) * f) as u8,
    ]
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let m = |x: u8, y: u8| (f32::from(x) * (1.0 - t) + f32::from(y) * t) as u8;
    [m(a[0], b[0]), m(a[1], b[1]), m(a[2], b[2])]
}

/// The cover colour for a book's shimmer colour: the shimmer pulled toward a deep, dark tone so the glow reads
/// against it.
pub fn cover_of(glint: Rgb) -> Rgb {
    shade(mix(glint, [0x3A, 0x2E, 0x6E], 0.2), 0.9)
}

/// The book's model.
pub fn look(gear: &Gear) -> Look {
    let glint = enchant::glint(gear);
    let (cover, lit, glow_rgb) = match glint {
        Some(g) => (cover_of(g), mix(cover_of(g), g, 0.35), g),
        None => (PLAIN, PLAIN_LIGHT, PLAIN_LIGHT),
    };
    let mut p = vec![
        // The back cover, the pages block and the front cover.
        piece(
            [0.0, 0.0, -0.1],
            [0.62, 0.84, 0.06],
            shade(cover, 0.8),
            false,
        ),
        piece([0.02, 0.0, 0.0], [0.56, 0.78, 0.14], PAGE, false),
        piece([0.02, -0.38, 0.0], [0.56, 0.04, 0.14], PAGE_SHADE, false),
        piece([0.0, 0.0, 0.1], [0.62, 0.84, 0.06], cover, false),
        // Light on the front cover's upper edge, and the spine.
        piece([0.0, 0.4, 0.1], [0.6, 0.04, 0.06], lit, false),
        piece(
            [-0.3, 0.0, 0.0],
            [0.08, 0.84, 0.26],
            shade(cover, 0.9),
            false,
        ),
        // Gold bands on the spine and the corner caps.
        piece([-0.3, 0.26, 0.0], [0.1, 0.06, 0.28], GOLD, false),
        piece([-0.3, -0.26, 0.0], [0.1, 0.06, 0.28], GOLD, false),
        piece([0.27, 0.38, 0.14], [0.08, 0.08, 0.02], GOLD_LIGHT, false),
        piece([0.27, -0.38, 0.14], [0.08, 0.08, 0.02], GOLD_LIGHT, false),
        piece([-0.27, 0.38, 0.14], [0.08, 0.08, 0.02], GOLD_LIGHT, false),
        piece([-0.27, -0.38, 0.14], [0.08, 0.08, 0.02], GOLD_LIGHT, false),
        // A gold frame round the gem.
        piece([0.04, 0.02, 0.135], [0.3, 0.3, 0.02], GOLD, false),
    ];
    if glint.is_some() {
        // The gem and four runes: glow voxels, drawn unlit.
        p.push(piece(
            [0.04, 0.02, 0.15],
            [0.22, 0.22, 0.04],
            glow_rgb,
            true,
        ));
        p.push(piece(
            [0.04, 0.02, 0.172],
            [0.09, 0.09, 0.02],
            [0xFF, 0xFF, 0xFF],
            true,
        ));
        for (x, y) in [(-0.1, 0.24), (0.18, 0.24), (-0.1, -0.2), (0.18, -0.2)] {
            p.push(piece([x, y, 0.134], [0.12, 0.05, 0.02], glow_rgb, true));
        }
    } else {
        p.push(piece(
            [0.04, 0.02, 0.15],
            [0.14, 0.14, 0.03],
            PLAIN_LIGHT,
            false,
        ));
    }
    Look {
        pieces: p,
        form: Form::Small,
        glow: glow_rgb,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::enchant::Enchantment;

    fn book(key: &'static str) -> Gear {
        let mut g = Gear::new("orvale:enchanted_book");
        g.enchants.push(Enchantment { key, level: 1 });
        g
    }

    #[test]
    fn a_plain_book_has_no_glow_and_an_enchanted_one_does() {
        let plain = look(&Gear::new("orvale:enchanted_book"));
        assert!(plain.pieces.iter().all(|p| !p.glow));
        let lit = look(&book("keenedge"));
        assert!(lit.pieces.iter().any(|p| p.glow));
    }

    #[test]
    fn the_cover_follows_the_enchant_kind() {
        let normal = look(&book("keenedge")).pieces[3].rgb;
        let gilded = look(&book("kingsbane")).pieces[3].rgb;
        let pact = look(&book("bloodpact")).pieces[3].rgb;
        assert_ne!(normal, gilded);
        assert_ne!(normal, pact);
        assert_ne!(gilded, pact);
    }
}
