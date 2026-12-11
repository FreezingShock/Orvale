//! Voxel models for the equipment (`gameplay/equipment.rs`): a necklace, a cloak, a belt and a pair of gloves, each
//! in three tiers. They are built on the talisman forge's grid (`talisman_forge::Build`, 1/16 of a block a voxel)
//! with the same four-tone shading, so the two kinds of item read as one set in the Pack.
//!
//! The tier adds material and detail: wood and twine at tier 1, gold, brass, wool and leather at tier 2, and gilded,
//! glowing pieces at tier 3.

use crate::gameplay::equipment;
use crate::gameplay::item::Trinket;
use crate::item_look::{Form, Look, Piece};
use crate::talisman_forge::{
    Build, Fill, Ramp, AMETHYST, BARK, BONE, COPPER, CORD, GOLD, IRON_DARK, RED, WOOD,
};
use crate::theme::Rgb;

/// Fossil sap, for the Amber Pendant.
const AMBER: Ramp = [
    [0x8A, 0x42, 0x10],
    [0xC2, 0x66, 0x18],
    [0xEC, 0x98, 0x2C],
    [0xFF, 0xCC, 0x66],
];
/// The Wayfarer Cloak's weathered green wool.
const MOSS_WOOL: Ramp = [
    [0x2E, 0x4A, 0x3A],
    [0x42, 0x6A, 0x4E],
    [0x5C, 0x8C, 0x62],
    [0x84, 0xB2, 0x80],
];
/// Undyed wool for trims.
const WOOL: Ramp = [
    [0x9C, 0x92, 0x88],
    [0xC4, 0xBA, 0xAC],
    [0xE0, 0xD8, 0xC8],
    [0xF6, 0xF0, 0xE4],
];
const EMBER: Rgb = [0xFF, 0x8A, 0x3A];
const STAR: Rgb = [0xE8, 0xD8, 0xFF];

/// The necklace: a cord hanging in a U, with a pendant at the bottom. Tier 1 strings wooden and bone beads on twine,
/// tier 2 hangs an amber drop with a spark inside from a gold chain, tier 3 sets a glowing hearthstone in a gold
/// ring with two small gems beside it.
pub fn necklace(tier: u8) -> Vec<Piece> {
    let mut b = Build::default();
    let cord = match tier {
        1 => Fill::Ramp(CORD),
        _ => Fill::Ramp(GOLD),
    };
    // The cord's curve, y = -5 + x^2 / 6, joined so no gap shows between steps.
    let curve = |x: i32| -5 + (x * x) / 6;
    for x in -9i32..=9 {
        let (y0, y1) = (curve(x), curve(x + x.signum()));
        for y in y0.min(y1)..=y0.max(y1) {
            if x.abs() < 9 || y == y0 {
                b.put([x, y, 0], cord);
                if tier == 3 {
                    b.put([x, y, -1], cord);
                }
            }
        }
    }
    match tier {
        1 => {
            // Beads along the cord, wood and bone in turn.
            for (k, x) in [-7i32, -4, 4, 7].into_iter().enumerate() {
                let ramp = if k % 2 == 0 { WOOD } else { BONE };
                b.blob(
                    [x as f32, curve(x) as f32, 0.0],
                    [1.3, 1.3, 1.3],
                    Fill::Ramp(ramp),
                );
            }
            b.blob([0.0, -7.5, 0.0], [2.4, 2.4, 2.2], Fill::Ramp(WOOD));
            b.put([0, -7, 2], Fill::Ramp(BONE));
        }
        2 => {
            // An amber drop under a gold cap, a spark in its heart.
            b.cube([-1, -6, -1], [1, -5, 1], Fill::Ramp(GOLD));
            b.blob([0.0, -9.5, 0.0], [2.6, 3.4, 2.0], Fill::Ramp(AMBER));
            b.put([0, -9, 2], Fill::Glow([0xFF, 0xE0, 0x80]));
            b.put([1, -10, 2], Fill::Glow([0xFF, 0xB0, 0x40]));
        }
        _ => {
            // A gold ring round a glowing hearthstone, a small red gem either side on the chain.
            b.ring_xy([0.0, -10.0], 4.6, 1.4, -1..=1, Fill::Ramp(GOLD));
            b.blob([0.0, -10.0, 0.0], [3.2, 3.2, 1.6], Fill::Ramp(RED));
            for (x, y) in [(0, -10), (-1, -10), (0, -9), (1, -11)] {
                b.put([x, y, 2], Fill::Glow(EMBER));
            }
            b.cube([-1, -5, -1], [1, -5, 1], Fill::Ramp(GOLD));
            for x in [-5i32, 5] {
                b.blob(
                    [x as f32, curve(x) as f32 - 0.5, 0.0],
                    [1.2, 1.2, 1.2],
                    Fill::Ramp(RED),
                );
                b.put([x, curve(x) - 1, 2], Fill::Glow([0xFF, 0x60, 0x50]));
            }
        }
    }
    b.finish()
}

/// The cloak: a pleated cape widening to its hem, a collar and a clasp. Tier 1 is hearth-red wool with a cream trim,
/// tier 2 weathered green with a brass clasp, tier 3 a dusk-violet mantle with gold trim and a few stars woven in.
pub fn cloak(tier: u8) -> Vec<Piece> {
    let mut b = Build::default();
    let (cloth, trim, clasp) = match tier {
        1 => (RED, WOOL, Fill::Ramp(WOOD)),
        2 => (MOSS_WOOL, WOOL, Fill::Ramp(COPPER)),
        _ => (AMETHYST, GOLD, Fill::Glow([0xFF, 0xD8, 0x70])),
    };
    let rows = 20i32;
    for r in 0..rows {
        let y = 9 - r;
        let half = 4.0 + r as f32 * 0.36;
        let n = half.round() as i32;
        for x in -n..=n {
            // Pleats: every fourth column stands forward, the one after it falls back.
            let fold = match x.rem_euclid(4) {
                0 => 1,
                2 => -1,
                _ => 0,
            };
            let hem = r == rows - 1;
            let edge = x.abs() == n;
            let f = if hem || (edge && tier >= 2) {
                Fill::Ramp(trim)
            } else {
                Fill::Ramp(cloth)
            };
            for z in -1..=(fold.max(0)) {
                b.put([x, y, z + fold.min(0)], f);
            }
        }
    }
    // The collar: a rolled band across the top, standing proud.
    for x in -5i32..=5 {
        for z in -1..=2 {
            b.put([x, 10, z], Fill::Ramp(trim));
        }
        b.put([x, 11, -1], Fill::Ramp(trim));
    }
    // The clasp, centred on the collar.
    b.cube([-1, 9, 2], [1, 11, 3], clasp);
    if tier == 3 {
        b.put([0, 10, 4], Fill::Glow([0xFF, 0xF0, 0xB0]));
        // A few stars on the cloth, from a stable hash so the model is the same every time.
        for (x, y) in [(-4, 4), (3, 1), (-2, -3), (5, -6), (-6, -7), (1, -8)] {
            b.put([x, y, 2], Fill::Glow(STAR));
        }
    }
    b.finish()
}

/// The belt: a strap lying in a ring, seen from above and in front, with its fastening at the front. Tier 1 is braided
/// twine tied in a knot, tier 2 leather with a brass buckle, tier 3 dark iron with gold studs and a glowing gem in the
/// buckle.
pub fn belt(tier: u8) -> Vec<Piece> {
    let mut b = Build::default();
    let strap = match tier {
        1 => CORD,
        2 => WOOD,
        _ => IRON_DARK,
    };
    for y in 0..=2 {
        b.ring_xz([0.0, 0.0], y, 8.5, 2.0, Fill::Ramp(strap));
    }
    match tier {
        1 => {
            // A knot with two hanging ends.
            b.blob([0.0, 1.0, 9.0], [1.8, 1.8, 1.4], Fill::Ramp(BARK));
            for (x, len) in [(-1, 4), (1, 3)] {
                for y in (1 - len)..=0 {
                    b.put([x, y, 10], Fill::Ramp(CORD));
                }
            }
        }
        _ => {
            let metal = if tier == 2 { COPPER } else { GOLD };
            // A square buckle frame with its tongue.
            for x in -3i32..=3 {
                for y in -1i32..=3 {
                    if x.abs() == 3 || y == -1 || y == 3 {
                        b.put([x, y, 9], Fill::Ramp(metal));
                        b.put([x, y, 10], Fill::Ramp(metal));
                    }
                }
            }
            for y in 0..=2 {
                b.put([0, y, 10], Fill::Ramp(metal));
            }
            if tier == 3 {
                b.put([0, 1, 11], Fill::Glow([0x60, 0xE0, 0xFF]));
                // Gold studs round the strap.
                for k in 0..8 {
                    let a = k as f32 * std::f32::consts::TAU / 8.0 + 0.4;
                    let (x, z) = (
                        (a.sin() * 8.6).round() as i32,
                        (a.cos() * 8.6).round() as i32,
                    );
                    if z < 6 {
                        b.put([x, 1, z], Fill::Ramp(GOLD));
                    }
                }
            }
        }
    }
    b.finish()
}

/// The glove: a palm, four fingers of different lengths, a thumb and a cuff. Tier 1 is bark with twine stitching,
/// tier 2 leather with copper studs on the cuff, tier 3 an iron gauntlet with gold trim and knuckles that still glow.
pub fn gloves(tier: u8) -> Vec<Piece> {
    let mut b = Build::default();
    let (hand, cuff) = match tier {
        1 => (BARK, CORD),
        2 => (WOOD, BARK),
        _ => (IRON_DARK, GOLD),
    };
    // The palm.
    b.cube([-5, -4, 0], [5, 3, 2], Fill::Ramp(hand));
    // Four fingers, two voxels wide with a voxel of air between them, the middle two longest, each with a rounded tip.
    for (k, len) in [5i32, 7, 7, 5].into_iter().enumerate() {
        let x0 = -5 + k as i32 * 3;
        b.cube([x0, 4, 0], [x0 + 1, 3 + len, 2], Fill::Ramp(hand));
        b.cut([x0, 3 + len, 0]);
        b.cut([x0 + 1, 3 + len, 0]);
    }
    // The thumb, out to the side and up.
    b.cube([6, -2, 0], [7, 1, 2], Fill::Ramp(hand));
    b.cube([7, 1, 0], [8, 3, 2], Fill::Ramp(hand));
    // The cuff, a little wider and deeper than the hand.
    b.cube([-6, -9, -1], [6, -5, 3], Fill::Ramp(cuff));
    match tier {
        1 => {
            for x in [-4, -2, 0, 2, 4] {
                b.put([x, -5, 4], Fill::Ramp(CORD));
            }
        }
        2 => {
            for x in [-4, -1, 2, 5] {
                b.put([x, -7, 4], Fill::Ramp(COPPER));
            }
        }
        _ => {
            // Knuckle plates with a forge glow between them, and a flared cuff rim.
            for k in 0..4 {
                let x0 = -5 + k * 3;
                b.cube([x0, 4, 3], [x0 + 1, 5, 3], Fill::Ramp(IRON_DARK));
                b.put([x0, 3, 3], Fill::Glow(EMBER));
                b.put([x0 + 1, 3, 3], Fill::Glow(EMBER));
            }
            for x in -7i32..=7 {
                b.put([x, -9, -1], Fill::Ramp(GOLD));
                b.put([x, -9, 3], Fill::Ramp(GOLD));
            }
            b.put([0, -1, 3], Fill::Glow(EMBER));
        }
    }
    b.finish()
}

/// The model of a piece of equipment, by item key. The glow is the tier's rarity colour.
pub fn look(key: &str) -> Option<Look> {
    let e = equipment::of(key)?;
    let (pieces, form) = match e.slot {
        Trinket::Necklace => (necklace(e.tier), Form::Plant),
        Trinket::Cloak => (cloak(e.tier), Form::Plant),
        Trinket::Belt => (belt(e.tier), Form::Small),
        Trinket::Gloves => (gloves(e.tier), Form::Plant),
    };
    let rarity = crate::gameplay::rarity::ALL[usize::from(e.tier.max(1) - 1).min(6)];
    Some(Look {
        pieces,
        form,
        glow: rarity.colour(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_piece_has_a_model_inside_one_unit() {
        for e in equipment::ALL {
            let look = look(e.key).unwrap_or_else(|| panic!("{} has no model", e.key));
            assert!(look.pieces.len() > 40, "{} is too sparse", e.key);
            let (lo, hi) = crate::item_look::bounds(&look.pieces);
            for i in 0..3 {
                assert!(hi[i] - lo[i] <= 2.0, "{} is too big on axis {i}", e.key);
            }
        }
    }

    #[test]
    fn tiers_look_different() {
        for slot in Trinket::ALL {
            let models: Vec<_> = equipment::ladder(slot)
                .map(|e| look(e.key).unwrap().pieces)
                .collect();
            assert_ne!(models[0], models[1], "{slot:?}");
            assert_ne!(models[1], models[2], "{slot:?}");
        }
    }
}
