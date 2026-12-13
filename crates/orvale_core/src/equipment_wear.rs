//! Equipment on the dwarf: the Necklace, Cloak, Belt and Gloves a player wears, merged into the dwarf's rig the same
//! way armour is (`armour_model.rs`), so each piece follows the animated body. Pure data, no graphics.
//!
//! Adding a piece is one row in `WEAR`: its key and four colours. The shape comes from its slot and the detail from
//! its tier (`gameplay::equipment`), so a new tier-2 cloak looks like a cloak of that tier in its own colours. A
//! piece with no row still shows, in its rarity colour.
//!
//! Fit: each piece is measured against the body it sits on after armour is merged, so a cloak hangs one voxel
//! behind a chestplate and a necklace lies one voxel in front of it. Where a piece covers a body cell it replaces it,
//! so no cell is filled twice. Glowing cells use the colours the character renderer lights (`GLOW_GOLD`,
//! `GLOW_WHITE`), so tier 3 pieces shine at dusk.

use crate::armour_model::Shell;
use crate::gameplay::equipment;
use crate::gameplay::item::Trinket;
use crate::theme::Rgb;

/// The colours the dwarf's model draws unlit (the app's `GLOWS`). A test keeps the two in step.
pub const GLOW_GOLD: Rgb = [0xFB, 0xD5, 0x8A];
pub const GLOW_WHITE: Rgb = [0xFD, 0xFC, 0xC1];

/// A glow colour calmed to a plain lit colour, for pieces that cover a lot of the figure: the glow colours are drawn
/// unlit, so a few of them on a belt or a glove read as bright dots. Other colours pass through.
fn soft(rgb: Rgb) -> Rgb {
    match rgb {
        GLOW_WHITE => [0xD6, 0xC8, 0xA8],
        GLOW_GOLD => [0xE0, 0xB0, 0x60],
        other => other,
    }
}

/// The colours of one worn piece.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wear {
    /// The main material: the cloth, the strap, the glove, the cord.
    pub main: Rgb,
    /// Its shade: folds, the underside, the sole of a seam. Blue-purple leaning, never black.
    pub dark: Rgb,
    /// Trim, buckle, clasp, studs.
    pub trim: Rgb,
    /// The pendant, the gem, the knot: the one spot that should catch the eye.
    pub gem: Rgb,
}

const fn w(main: Rgb, dark: Rgb, trim: Rgb, gem: Rgb) -> Wear {
    Wear {
        main,
        dark,
        trim,
        gem,
    }
}

/// Every piece's colours, by item key. Matches the Pack models in `equipment_forge.rs`.
pub const WEAR: &[(&str, Wear)] = &[
    // Necklaces: twine and beads, a gold chain with amber, a gold chain with a hearthstone.
    (
        "orvale:bead_necklace",
        w(
            [0xB0, 0x8E, 0x62],
            [0x84, 0x68, 0x52],
            [0xE8, 0xDC, 0xC4],
            [0x9A, 0x6B, 0x3F],
        ),
    ),
    (
        "orvale:amber_pendant",
        w(
            [0xE6, 0xB4, 0x55],
            [0xB8, 0x84, 0x30],
            [0xFB, 0xD5, 0x8A],
            [0xEC, 0x98, 0x2C],
        ),
    ),
    (
        "orvale:hearthstone_amulet",
        w(
            [0xE6, 0xB4, 0x55],
            [0xB8, 0x84, 0x30],
            [0x9C, 0x6C, 0xD8],
            GLOW_WHITE,
        ),
    ),
    // Cloaks: hearth red with wool, moss wool with brass, dusk violet with gold and stars.
    (
        "orvale:hearth_cloak",
        w(
            [0xB8, 0x4A, 0x3E],
            [0x8A, 0x36, 0x3A],
            [0xE0, 0xD8, 0xC8],
            [0x9A, 0x6B, 0x3F],
        ),
    ),
    (
        "orvale:wayfarer_cloak",
        w(
            [0x5C, 0x8C, 0x62],
            [0x42, 0x6A, 0x4E],
            [0xE0, 0xD8, 0xC8],
            [0xD0, 0x8A, 0x4A],
        ),
    ),
    (
        "orvale:dusk_mantle",
        w(
            [0x7A, 0x52, 0xB0],
            [0x58, 0x3C, 0x86],
            [0xE6, 0xB4, 0x55],
            GLOW_GOLD,
        ),
    ),
    // Belts: twine with a knot, leather with a brass buckle, dark iron with gold and a glowing gem.
    (
        "orvale:twine_belt",
        w(
            [0xB0, 0x8E, 0x62],
            [0x84, 0x68, 0x52],
            [0xC8, 0xA8, 0x78],
            [0x6A, 0x4A, 0x3A],
        ),
    ),
    (
        "orvale:brass_buckle_belt",
        w(
            [0x7A, 0x50, 0x34],
            [0x5C, 0x3C, 0x30],
            [0xD0, 0x8A, 0x4A],
            [0x8A, 0x5E, 0x3C],
        ),
    ),
    (
        "orvale:ironbound_girdle",
        w(
            [0x55, 0x5B, 0x70],
            [0x44, 0x48, 0x5E],
            [0xE6, 0xB4, 0x55],
            GLOW_WHITE,
        ),
    ),
    // Gloves: bark wraps, delver leather with copper studs, iron gauntlets with ember knuckles.
    (
        "orvale:bark_gloves",
        w(
            [0x7A, 0x5A, 0x44],
            [0x5E, 0x42, 0x3A],
            [0xB0, 0x8E, 0x62],
            [0xB0, 0x8E, 0x62],
        ),
    ),
    (
        "orvale:delver_gloves",
        w(
            [0x9A, 0x6B, 0x3F],
            [0x7A, 0x52, 0x30],
            [0xD0, 0x8A, 0x4A],
            [0xD0, 0x8A, 0x4A],
        ),
    ),
    (
        "orvale:ember_gauntlets",
        w(
            [0x6F, 0x76, 0x8A],
            [0x55, 0x5B, 0x70],
            [0xE6, 0xB4, 0x55],
            GLOW_GOLD,
        ),
    ),
];

/// The index in `equipment::ALL` of each worn piece, by slot (`Trinket::index`), for building and caching the model.
pub fn worn_gear(eq: &crate::gameplay::profile::Equipment) -> [Option<u8>; 4] {
    let mut out = [None; 4];
    for (i, g) in eq.accessories.iter().enumerate() {
        out[i] = g
            .as_ref()
            .and_then(|g| equipment::ALL.iter().position(|e| e.key == g.item))
            .map(|p| p as u8);
    }
    out
}

/// The colours for a piece: its row in `WEAR`, else a set made from its rarity colour.
pub fn wear(e: &equipment::Equipment) -> Wear {
    if let Some((_, w)) = WEAR.iter().find(|(k, _)| *k == e.key) {
        return *w;
    }
    let r = crate::gameplay::rarity::ALL[usize::from(e.tier.max(1) - 1).min(6)].colour();
    let mix = |c: Rgb, k: f32, to: Rgb| -> Rgb {
        [0, 1, 2].map(|i| (c[i] as f32 * (1.0 - k) + to[i] as f32 * k) as u8)
    };
    w(
        r,
        mix(r, 0.35, [0x3A, 0x30, 0x5A]),
        mix(r, 0.5, [0xF6, 0xF0, 0xE4]),
        GLOW_WHITE,
    )
}

/// The body parts a piece can be fitted onto, taken out of the rig while it is dressed.
pub struct Body<'a> {
    pub torso: &'a mut Shell,
    pub hips: &'a mut Shell,
    pub arm_l: &'a mut Shell,
    pub arm_r: &'a mut Shell,
}

/// Dress the body in the worn pieces (indexes into `equipment::ALL`, by slot). The cloak goes on first, so the
/// necklace and clasps lie over it.
pub fn dress(body: &mut Body, gear: [Option<u8>; 4]) {
    let piece = |slot: Trinket| {
        gear[slot.index()]
            .and_then(|i| equipment::ALL.get(i as usize))
            .filter(|e| e.slot == slot)
    };
    if let Some(e) = piece(Trinket::Cloak) {
        cloak(body.torso, body.hips, e.tier, &wear(e));
    }
    if let Some(e) = piece(Trinket::Belt) {
        belt(body.hips, e.tier, &wear(e));
    }
    if let Some(e) = piece(Trinket::Gloves) {
        gloves(body.arm_l, body.arm_r, e.tier, &wear(e));
    }
    if let Some(e) = piece(Trinket::Necklace) {
        necklace(body.torso, e.tier, &wear(e));
    }
}

/// The smallest and largest x and z of a shell's cells in the rows `y0..=y1`.
fn extent(s: &Shell, y0: i16, y1: i16) -> ([i16; 2], [i16; 2]) {
    let (mut x, mut z) = ([i16::MAX, i16::MIN], [i16::MAX, i16::MIN]);
    for p in s.0.keys().filter(|p| (y0..=y1).contains(&p[1])) {
        x = [x[0].min(p[0]), x[1].max(p[0])];
        z = [z[0].min(p[2]), z[1].max(p[2])];
    }
    (x, z)
}

/// A cape from the shoulders to the knees, one voxel behind the back and flaring out at the hem, with a collar
/// behind the neck and a clasp on each shoulder. The upper half rides the torso and the lower half the hips, so it
/// bends at the waist when the body leans into a swing instead of standing out like a board. Tier 2 trims the edges;
/// tier 3 adds gold and a few woven stars.
fn cloak(torso: &mut Shell, hips: &mut Shell, tier: u8, c: &Wear) {
    let ([x0, x1], [z0, z1]) = extent(torso, 5, 8);
    let back = z0 - 1;
    // Narrower than the back it hangs from, so the shoulders and arms stay the outline; the hem is cut to points
    // and a slit lets the dwarf's own back show at the bottom.
    let mid = (x0 + x1) / 2;
    for y in 2i16..=8 {
        let part: &mut Shell = if y >= 5 { &mut *torso } else { &mut *hips };
        let inset = if y >= 7 { 2 } else { 1 };
        for x in (x0 + inset)..=(x1 - inset) {
            let edge = x == x0 + inset || x == x1 - inset;
            let hem = y == 2;
            if hem && (x - x0) % 2 == 0 {
                continue;
            }
            if y <= 4 && x == mid {
                continue;
            }
            // Folds: every third column is shade, so the cloth reads as hanging cloth, not a board.
            let fold = (x - x0).rem_euclid(3) == 1;
            let rgb = if hem || (edge && tier >= 2) {
                c.trim
            } else if fold || (y == 3 && x.rem_euclid(2) == 0) {
                c.dark
            } else {
                c.main
            };
            part.set(x, y, back, rgb);
        }
    }
    // A collar standing up behind the neck, and the cloth laid over the shoulders to the clasps.
    for x in x0..=x1 {
        torso.set(x, 9, back, c.trim);
        torso.set(x, 9, back + 1, c.main);
    }
    for x in [x0, x1] {
        for z in (back + 1)..=z1 {
            torso.set(x, 9, z, c.main);
        }
        torso.set(x, 8, z1 + 1, if tier == 3 { GLOW_GOLD } else { c.gem });
    }
    if tier == 3 {
        // Three gold stars woven into the back (not lit: a lit speck on a big panel reads as a hole).
        for (x, y) in [(-2i16, 7i16), (1, 5), (-1, 3)] {
            let part: &mut Shell = if y >= 5 { &mut *torso } else { &mut *hips };
            part.set(x.clamp(x0 + 1, x1 - 1), y, back, c.trim);
        }
    }
}

/// A strap round the hips over the dwarf's own belt, with a knot, a buckle and a pouch, or a gold-studded girdle with
/// a lit gem at tier 3.
fn belt(hips: &mut Shell, tier: u8, c: &Wear) {
    let ([x0, x1], [z0, z1]) = extent(hips, 4, 4);
    for x in x0..=x1 {
        for z in z0..=z1 {
            hips.set(x, 4, z, if z == z0 || z == z1 { c.main } else { c.dark });
        }
    }
    let front = z1 + 1;
    match tier {
        1 => {
            // A knot just off centre, its two tails hanging over the thigh.
            hips.set(-1, 4, front, soft(c.gem));
            hips.set(0, 4, front, c.trim);
            hips.set(0, 3, front, c.trim);
            hips.set(1, 3, front, c.main);
        }
        _ => {
            // A buckle frame with the strap showing through, and a pouch on the left hip.
            for x in -2i16..=1 {
                hips.set(x, 4, front, c.trim);
            }
            hips.set(-1, 4, front, c.dark);
            hips.set(0, 4, front, c.dark);
            // Behind the hip, clear of the arm, the thigh and a cloak's hem.
            let side = x1 + 1;
            hips.set(side, 4, z0, c.trim);
            hips.set(side, 4, z0 - 1, c.trim);
            hips.set(side, 3, z0 - 1, soft(c.gem));
            if tier == 3 {
                // A lit gem on the other hip, between two gold studs.
                hips.set(x0 - 1, 4, 0, soft(c.gem));
                hips.set(x0 - 1, 4, z0, c.trim);
                hips.set(x0 - 1, 4, z1, c.trim);
            }
        }
    }
}

/// Gloves over the fists, with a cuff flared one voxel out from the wrist. Tier 2 studs the cuff; tier 3 is a
/// gauntlet whose knuckles glow.
fn gloves(l: &mut Shell, r: &mut Shell, tier: u8, c: &Wear) {
    for arm in [l, r] {
        let ([x0, x1], [z0, z1]) = extent(arm, 4, 5);
        if x0 > x1 {
            continue;
        }
        let out = if x0 > 0 { x1 + 1 } else { x0 - 1 };
        for x in x0..=x1 {
            for z in z0..=z1 {
                arm.set(x, 4, z, if z == z1 { c.main } else { c.dark });
                arm.set(x, 5, z, c.trim);
            }
            arm.set(x, 5, z0 - 1, c.trim);
            arm.set(x, 5, z1 + 1, c.trim);
        }
        for z in z0..=z1 {
            arm.set(out, 5, z, c.trim);
        }
        match tier {
            1 => {}
            2 => {
                arm.set(out, 5, 0, soft(c.gem));
                arm.set(x0 + (x1 - x0) / 2, 5, z1 + 1, soft(c.gem));
            }
            _ => {
                for x in [x0, x1] {
                    arm.set(x, 4, z1 + 1, soft(GLOW_GOLD));
                }
                arm.set(out, 5, 0, soft(c.gem));
            }
        }
    }
}

/// A chain lying round the neck and down over the collarbones to a pendant just under the beard. Tier 1 is a wooden
/// bead, tier 2 an amber drop on a gold cap, tier 3 a lit hearthstone with a gem on each side.
fn necklace(torso: &mut Shell, tier: u8, c: &Wear) {
    let ([x0, x1], [z0, z1]) = extent(torso, 5, 8);
    let front = z1 + 1;
    let _ = z0;
    // Over the shoulders, then down each side of the chest. Behind the beard (x -3..2, y 6 up, z 4) a chain lying on
    // a chestplate would share its cells, so those links are left out: the beard hides them anyway.
    for x in [x0, x1] {
        torso.set(x, 9, z1, c.main);
    }
    let beard = |x: i16, y: i16| front >= 4 && y >= 6 && (-3..=2).contains(&x);
    for (dx, y) in [(0i16, 8i16), (1, 7), (2, 6), (3, 5)] {
        for x in [x0 + dx, x1 - dx] {
            if !beard(x, y) {
                torso.set(x, y, front, c.main);
            }
        }
    }
    match tier {
        1 => {
            torso.set(-1, 5, front, c.gem);
            torso.set(0, 5, front, c.gem);
            torso.set(-1, 5, front + 1, c.trim);
        }
        2 => {
            torso.set(-1, 5, front, c.trim);
            torso.set(0, 5, front, c.trim);
            torso.set(-1, 5, front + 1, c.gem);
            torso.set(0, 5, front + 1, c.gem);
        }
        _ => {
            torso.set(-2, 5, front, c.trim);
            torso.set(1, 5, front, c.trim);
            torso.set(-1, 5, front, c.main);
            torso.set(0, 5, front, c.main);
            torso.set(-1, 5, front + 1, soft(GLOW_WHITE));
            torso.set(0, 5, front + 1, c.gem);
            torso.set(-2, 5, front + 1, c.trim);
            torso.set(1, 5, front + 1, c.trim);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::armour_model::{dwarf_armoured, dwarf_worn, Worn};
    use crate::character::Kind;
    use std::collections::HashSet;

    fn all_gear(tier: u8) -> [Option<u8>; 4] {
        Trinket::ALL.map(|slot| {
            equipment::ALL
                .iter()
                .position(|e| e.slot == slot && e.tier == tier)
                .map(|p| p as u8)
        })
    }

    #[test]
    fn every_piece_has_a_row_and_every_row_a_piece() {
        for e in equipment::ALL {
            assert!(
                WEAR.iter().any(|(k, _)| *k == e.key),
                "{} has no WEAR row",
                e.key
            );
        }
        for (k, _) in WEAR {
            assert!(equipment::of(k).is_some(), "{k} is not equipment");
        }
    }

    #[test]
    fn worn_pieces_change_the_figure_without_doubling_cells_or_black() {
        for k in Kind::ALL {
            let bare = crate::character::dwarf(k);
            let count =
                |r: &terrane_core::anim::Rig| r.parts.iter().map(|p| p.cells.len()).sum::<usize>();
            for tier in 1..=3 {
                for armour in [[None; 4], [Some(2); 4]] {
                    let rig = dwarf_worn(
                        k,
                        Worn {
                            armour,
                            gear: all_gear(tier),
                        },
                    );
                    assert!(
                        count(&rig) > count(&bare) + 40,
                        "{k:?} t{tier}: the gear should show"
                    );
                    let mut seen = HashSet::new();
                    for p in &rig.parts {
                        for c in &p.cells {
                            assert!(
                                seen.insert((p.joint, c.p)),
                                "{k:?} t{tier}: doubled {:?}",
                                c.p
                            );
                            assert!(c.rgb.iter().map(|&v| v as u32).sum::<u32>() > 60);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn tiers_look_different_and_tier_three_glows() {
        let glows = |tier| {
            let rig = dwarf_worn(
                Kind::Delver,
                Worn {
                    armour: [None; 4],
                    gear: all_gear(tier),
                },
            );
            rig.parts
                .iter()
                .flat_map(|p| &p.cells)
                .filter(|c| c.rgb == GLOW_WHITE || c.rgb == GLOW_GOLD)
                .count()
        };
        assert!(glows(3) > glows(1) + 2);
    }

    #[test]
    fn armour_alone_is_unchanged() {
        let a = dwarf_armoured(Kind::Warden, [Some(1); 4]);
        let b = dwarf_worn(
            Kind::Warden,
            Worn {
                armour: [Some(1); 4],
                gear: [None; 4],
            },
        );
        assert_eq!(a.parts.len(), b.parts.len());
    }

    #[test]
    fn worn_gear_reads_the_profile() {
        use crate::gameplay::item::Gear;
        let mut eq = crate::gameplay::profile::Equipment::default();
        eq.accessories[Trinket::Cloak.index()] = Some(Gear::new("orvale:dusk_mantle"));
        let g = worn_gear(&eq);
        let e = &equipment::ALL[g[Trinket::Cloak.index()].unwrap() as usize];
        assert_eq!(e.key, "orvale:dusk_mantle");
        assert_eq!(g[Trinket::Belt.index()], None);
    }

    #[test]
    fn a_piece_without_a_row_still_has_colours() {
        let e = equipment::Equipment {
            key: "orvale:new_thing",
            ..equipment::ALL[0]
        };
        let c = wear(&e);
        assert!(c.main.iter().map(|&v| v as u32).sum::<u32>() > 60);
    }
}
