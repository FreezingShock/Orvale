//! Armour on the dwarf: each worn piece is built from fine voxels and merged into the dwarf's own rig, so it
//! follows the animated limbs. Pure data, no graphics.
//!
//! Fit rules: a piece is a shell one voxel outside the body it covers. Where it covers body voxels, it replaces
//! them (the same cell is never filled twice), so there is no z-fighting. A worn helmet replaces the hat, hood and
//! hair crown, since they would poke through it. Armour never touches the beard (z >= 4 on the head).
//!
//! The pieces are indexed like `gameplay::item::Armour`: helmet, chestplate, leggings, boots.

use crate::character::{articulate, dwarf_base, Kind, Rgb};
use terrane_core::anim::{Cell, Rig, ARM_L, ARM_R, HEAD, HIPS, LEG_L, LEG_R, TORSO};

/// Colours and the look of one set.
struct Style {
    main: Rgb,
    dark: Rgb,
    accent: Rgb,
}

/// The sets with a model, by their key in `gameplay::sets::SETS`.
pub const SET_KEYS: [&str; 9] = [
    "wood",
    "slate",
    "forgeplate",
    "sunbrass",
    "azure",
    "glow_steel",
    "rime",
    "verdant",
    // Added last so the indexes of the older sets stay as they were; leather is tier 1 in the game.
    "leather",
];

fn style(set: usize) -> Style {
    let (m, d, a) = match set {
        0 => ([0x9A, 0x6B, 0x3F], [0x7A, 0x52, 0x30], [0xC2, 0x8E, 0x58]),
        1 => ([0x6F, 0x76, 0x8A], [0x55, 0x5B, 0x70], [0x9C, 0xA3, 0xB8]),
        2 => ([0xB4, 0x58, 0x3C], [0x8E, 0x42, 0x30], [0xE0, 0x8A, 0x5A]),
        3 => ([0xE0, 0xA8, 0x42], [0xB8, 0x84, 0x30], [0xFB, 0xD5, 0x8A]),
        4 => ([0x4A, 0x8C, 0xC8], [0x38, 0x6C, 0xA4], [0x9C, 0xCF, 0xF2]),
        5 => ([0x8F, 0xA3, 0xB5], [0x6A, 0x7C, 0x94], [0x7E, 0xF0, 0xC8]),
        6 => ([0xC8, 0xE0, 0xEE], [0xA0, 0xBE, 0xD6], [0xFF, 0xFF, 0xFF]),
        // Leather: saddle-brown hide, dark straps, cream fur trim.
        8 => ([0x96, 0x58, 0x3A], [0x62, 0x3C, 0x34], [0xEC, 0xE0, 0xC4]),
        _ => ([0x5C, 0x9A, 0x56], [0x42, 0x78, 0x42], [0xC8, 0xE0, 0x7A]),
    };
    Style {
        main: m,
        dark: d,
        accent: a,
    }
}

/// The index in `SET_KEYS` of the set an armour item key belongs to (`orvale:slate_helmet` is 1).
pub fn set_index(item_key: &str) -> Option<usize> {
    let set = crate::gameplay::sets::set_of(item_key)?;
    SET_KEYS.iter().position(|k| *k == set.key)
}

/// The set index worn in each slot of an equipment, for building the model.
pub fn worn_sets(eq: &crate::gameplay::profile::Equipment) -> [Option<u8>; 4] {
    let mut out = [None; 4];
    for (i, g) in eq.armour.iter().enumerate() {
        out[i] = g.as_ref().and_then(|g| set_index(g.item)).map(|s| s as u8);
    }
    out
}

/// Cells of one part while it is being built, so a later piece replaces an earlier one at the same position.
pub struct Shell(pub std::collections::BTreeMap<[i16; 3], Rgb>);

impl Shell {
    pub fn fill(&mut self, a: [i16; 3], b: [i16; 3], rgb: Rgb) {
        for x in a[0].min(b[0])..=a[0].max(b[0]) {
            for y in a[1].min(b[1])..=a[1].max(b[1]) {
                for z in a[2].min(b[2])..=a[2].max(b[2]) {
                    self.0.insert([x, y, z], rgb);
                }
            }
        }
    }
    pub fn set(&mut self, x: i16, y: i16, z: i16, rgb: Rgb) {
        self.0.insert([x, y, z], rgb);
    }
}

fn take(rig: &mut Rig, joint: usize) -> Shell {
    let mut cells = Vec::new();
    for p in rig.parts.iter_mut().filter(|p| p.joint == joint) {
        cells.append(&mut p.cells);
    }
    Shell(cells.into_iter().map(|c| (c.p, c.rgb)).collect())
}

fn put(rig: &mut Rig, joint: usize, shell: Shell) {
    let cells = shell
        .0
        .into_iter()
        .map(|(p, rgb)| Cell { p, rgb })
        .collect();
    if let Some(part) = rig.parts.iter_mut().find(|p| p.joint == joint) {
        part.cells = cells;
    }
}

fn helmet(head: &mut Shell, set: usize, s: &Style) {
    // The hat, hood and hair crown go: everything from the crown up, and a hood's point behind the head.
    head.0.retain(|p, _| p[1] < 13);
    head.0.retain(|p, _| !(p[2] < -2 && p[1] >= 13));
    // Dome over the crown, a rim, and a back plate; the face (z = 3 and the beard, z >= 4) stays clear.
    head.fill([-4, 13, -3], [3, 14, 3], s.main);
    head.fill([-4, 13, -3], [3, 13, 3], s.dark);
    head.fill([-3, 13, 4], [2, 13, 4], s.dark); // brow band over the eyes
    head.fill([-4, 10, -3], [3, 12, -3], s.main); // back plate
    head.fill([-4, 10, -2], [-4, 12, 2], s.main); // side plates
    head.fill([3, 10, -2], [3, 12, 2], s.main);
    head.fill([-4, 10, 0], [-4, 10, 2], s.dark); // cheek guards
    head.fill([3, 10, 0], [3, 10, 2], s.dark);
    head.fill([-4, 12, -3], [3, 12, -3], s.dark);
    head.fill([-4, 13, 0], [-4, 13, 0], s.accent);
    head.fill([3, 13, 0], [3, 13, 0], s.accent);
    // The crest tells the sets apart from a distance.
    match set {
        0 => {}
        1 => head.fill([-1, 15, -2], [0, 15, 2], s.accent),
        2 => {
            // Horns.
            for sx in [-5i16, 4] {
                head.fill([sx, 13, -1], [sx, 15, 0], s.accent);
                head.set(if sx < 0 { -6 } else { 5 }, 16, -1, s.accent);
            }
        }
        3 => {
            head.fill([-1, 15, -2], [0, 16, 1], s.accent);
            head.fill([-1, 14, 4], [0, 14, 4], s.accent); // a gem on the brow
        }
        4 => head.fill([-1, 15, -3], [0, 17, 0], s.accent), // a fin
        5 => {
            head.fill([-1, 15, -2], [0, 15, 2], s.accent);
            head.fill([-1, 14, 4], [0, 14, 4], s.accent); // glowing visor slit
        }
        6 => {
            for x in [-3i16, -1, 1] {
                head.fill([x, 15, -1], [x, 16 + (x + 3) / 2, -1], s.accent); // icicle spikes
            }
        }
        8 => {
            // A fur brim round the back and sides, and a stitched seam over the crown.
            head.fill([-4, 12, -3], [3, 12, -3], s.accent);
            head.fill([-4, 12, -2], [-4, 12, 2], s.accent);
            head.fill([3, 12, -2], [3, 12, 2], s.accent);
            head.fill([-1, 14, -3], [0, 14, 3], s.dark);
        }
        _ => {
            for (x, z) in [(-2i16, -2i16), (1, -2), (-2, 1), (1, 1)] {
                head.set(x, 15, z, s.accent); // leaf tufts
            }
            head.fill([-1, 15, -1], [0, 16, 0], s.accent);
        }
    }
}

fn chestplate(torso: &mut Shell, l: &mut Shell, r: &mut Shell, s: &Style) {
    // A breastplate: a shell one voxel thicker front and back, with a plate edge and a stripe down the middle.
    torso.fill([-4, 5, -3], [3, 8, 3], s.main);
    torso.fill([-4, 5, -3], [3, 5, 3], s.dark);
    torso.fill([-4, 8, -3], [3, 8, 3], s.accent);
    torso.fill([-1, 6, 3], [0, 7, 3], s.accent);
    // Pauldrons on the arms, so they swing with them. The arm itself is x 4..6 / -7..-5, y 4..8, z -1..1.
    for (arm, x0, x1, out) in [(l, 4i16, 6i16, 7i16), (r, -7, -5, -8)] {
        arm.fill([x0.min(out), 9, -2], [x1.max(out), 9, 2], s.main);
        arm.fill([x0, 8, -2], [x1, 8, 2], s.main);
        arm.fill([out, 7, -2], [out, 9, 2], s.dark);
        arm.fill([x0, 8, -2], [x1, 8, -2], s.accent);
    }
}

fn leggings(ll: &mut Shell, lr: &mut Shell, s: &Style) {
    // Thigh guards: a shell around the leg's upper part (y 2..3), widened on the outer side only.
    ll.fill([1, 2, -2], [4, 3, 2], s.main);
    lr.fill([-4, 2, -2], [-1, 3, 2], s.main);
    ll.fill([1, 3, -2], [4, 3, 2], s.dark);
    lr.fill([-4, 3, -2], [-1, 3, 2], s.dark);
    ll.fill([4, 2, -2], [4, 3, 2], s.accent);
    lr.fill([-4, 2, -2], [-4, 3, 2], s.accent);
}

fn boots(ll: &mut Shell, lr: &mut Shell, s: &Style) {
    for (leg, x0, x1) in [(ll, 1i16, 4i16), (lr, -4, -1)] {
        leg.fill([x0, 0, -2], [x1, 1, 2], s.main);
        leg.fill([x0, 0, 3], [x1, 0, 3], s.main); // the toe
        leg.fill([x0, 1, 2], [x1, 1, 2], s.dark);
        leg.fill([x0, 0, -2], [x1, 0, 2], s.dark);
        leg.fill([x0, 1, -2], [x1, 1, -2], s.accent); // a cuff at the back
    }
}

/// The dwarf with armour merged in. `worn` holds the set index (see `SET_KEYS`) for helmet, chestplate, leggings
/// and boots; `None` leaves that slot bare.
pub fn dwarf_armoured(kind: Kind, worn: [Option<u8>; 4]) -> Rig {
    dwarf_worn(
        kind,
        Worn {
            armour: worn,
            gear: [None; 4],
        },
    )
}

/// Everything the dwarf wears, as small indexes, so a model can be built once and kept for each outfit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Worn {
    /// Set index (`SET_KEYS`) for helmet, chestplate, leggings and boots.
    pub armour: [Option<u8>; 4],
    /// Index into `gameplay::equipment::ALL` for necklace, cloak, belt and gloves (`equipment_wear::worn_gear`).
    pub gear: [Option<u8>; 4],
}

impl Worn {
    /// What the profile's figure has on.
    pub fn of(eq: &crate::gameplay::profile::Equipment) -> Worn {
        Worn {
            armour: worn_sets(eq),
            gear: crate::equipment_wear::worn_gear(eq),
        }
    }

    /// Armour only, as the capture showcases give it.
    pub fn armour(armour: [Option<u8>; 4]) -> Worn {
        Worn {
            armour,
            gear: [None; 4],
        }
    }

    pub fn is_bare(&self) -> bool {
        self.armour.iter().chain(&self.gear).all(Option::is_none)
    }
}

/// The dwarf with armour and equipment merged in: armour first, then the worn gear fitted over it.
pub fn dwarf_worn(kind: Kind, outfit: Worn) -> Rig {
    let worn = outfit.armour;
    let mut rig = dwarf_base(kind);
    if outfit.is_bare() {
        return articulate(rig, kind);
    }
    let mut hips = take(&mut rig, HIPS);
    let (mut head, mut torso) = (take(&mut rig, HEAD), take(&mut rig, TORSO));
    let (mut al, mut ar) = (take(&mut rig, ARM_L), take(&mut rig, ARM_R));
    let (mut ll, mut lr) = (take(&mut rig, LEG_L), take(&mut rig, LEG_R));
    if let Some(i) = worn[0] {
        helmet(&mut head, i as usize, &style(i as usize));
    }
    if let Some(i) = worn[1] {
        chestplate(&mut torso, &mut al, &mut ar, &style(i as usize));
    }
    if let Some(i) = worn[2] {
        leggings(&mut ll, &mut lr, &style(i as usize));
    }
    if let Some(i) = worn[3] {
        boots(&mut ll, &mut lr, &style(i as usize));
    }
    crate::equipment_wear::dress(
        &mut crate::equipment_wear::Body {
            torso: &mut torso,
            hips: &mut hips,
            arm_l: &mut al,
            arm_r: &mut ar,
        },
        outfit.gear,
    );
    for (j, s) in [
        (HIPS, hips),
        (HEAD, head),
        (TORSO, torso),
        (ARM_L, al),
        (ARM_R, ar),
        (LEG_L, ll),
        (LEG_R, lr),
    ] {
        put(&mut rig, j, s);
    }
    articulate(rig, kind)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::dwarf;
    use std::collections::HashSet;

    #[test]
    fn worn_pieces_show_their_set_in_their_own_slot() {
        use crate::gameplay::item::Gear;
        use crate::gameplay::profile::Equipment;
        let mut eq = Equipment::default();
        eq.armour[0] = Some(Gear::new("orvale:slate_helmet"));
        eq.armour[2] = Some(Gear::new("orvale:wood_leggings"));
        let index = |key: &str| SET_KEYS.iter().position(|k| *k == key).unwrap() as u8;
        assert_eq!(
            worn_sets(&eq),
            [Some(index("slate")), None, Some(index("wood")), None]
        );
        assert_eq!(
            set_index("orvale:slate_helmet"),
            Some(index("slate") as usize)
        );
        assert_eq!(set_index("orvale:wood_sword"), None, "a tool is not armour");
        assert_eq!(set_index("dirt"), None);
    }

    #[test]
    fn no_cell_is_filled_twice_and_no_armour_is_black() {
        for k in Kind::ALL {
            for set in 0..SET_KEYS.len() as u8 {
                let rig = dwarf_armoured(k, [Some(set); 4]);
                let mut seen = HashSet::new();
                for p in &rig.parts {
                    for c in &p.cells {
                        assert!(
                            seen.insert((p.joint, c.p)),
                            "{k:?} set {set}: doubled cell {:?}",
                            c.p
                        );
                        assert!(c.rgb.iter().map(|&v| v as u32).sum::<u32>() > 60);
                    }
                }
            }
        }
    }

    #[test]
    fn bare_is_the_plain_dwarf_and_a_helmet_drops_the_hat() {
        let plain = dwarf(Kind::Elder);
        let bare = dwarf_armoured(Kind::Elder, [None; 4]);
        assert_eq!(plain.height(), bare.height());
        let helmed = dwarf_armoured(Kind::Elder, [Some(0), None, None, None]);
        assert!(
            helmed.height() < plain.height(),
            "the tall hat is gone under the helmet"
        );
    }

    #[test]
    fn every_set_key_is_a_real_set() {
        for k in SET_KEYS {
            assert!(
                crate::gameplay::sets::SETS.iter().any(|s| s.key == k),
                "{k}"
            );
        }
    }
}
