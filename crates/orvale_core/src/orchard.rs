//! The orchard's fruit (21 Dec 2026): apples and pears hang under the crowns of the orchard's trees. Right click (or a
//! hit, in the Garden) picks one fruit and leaves its stalk, which bears again about twenty minutes later.
//! The trees themselves are laid out by `garden_layout::orchard`; cherries stay the bushes of `cherry_bush`.
use crate::blocks;
use crate::models::GRID;
use terrane_core::block::BlockId;
use terrane_core::fine::Voxel;
use terrane_core::model::{Attach, StateDef};

pub const APPLE: &str = "orvale:apple";
pub const PEAR: &str = "orvale:pear";
/// The hanging fruit blocks and the item each gives.
pub const FRUITING: [(&str, &str); 2] = [("apple_hang", APPLE), ("pear_hang", PEAR)];
/// The stalk each picked fruit leaves behind (it grows its fruit back).
pub const SPENT: [(&str, &str); 2] = [("apple_hang", "apple_stem"), ("pear_hang", "pear_stem")];
/// Game ticks (20 a second) a picked stalk takes to bear again, before its own spread of plus or minus a quarter (about
/// twenty minutes).
pub const REGROW_TICKS: u64 = 20 * 60 * 20;

/// The item a hanging fruit gives, or `None` for any other block.
pub fn fruit_of(id: BlockId) -> Option<&'static str> {
    let name = blocks::def(id)?.name;
    FRUITING.iter().find(|(n, _)| *n == name).map(|(_, i)| *i)
}

/// Whether `id` is a hanging fruit.
pub fn is_fruiting(id: BlockId) -> bool {
    fruit_of(id).is_some()
}

/// Whether `id` is the bare stalk of a picked fruit.
pub fn is_stem(id: BlockId) -> bool {
    stems().iter().any(|&(stem, _)| stem == id)
}

/// The stalk a picked fruit `id` turns into.
pub fn spent_of(id: BlockId) -> Option<BlockId> {
    let name = blocks::def(id)?.name;
    let (_, stem) = SPENT.iter().find(|(n, _)| *n == name)?;
    blocks::REGISTRY.id_of(stem)
}

/// The two stalk ids and the fruit each one grows back into, for the growth scan.
pub fn stems() -> [(BlockId, BlockId); 2] {
    static IDS: std::sync::OnceLock<[(BlockId, BlockId); 2]> = std::sync::OnceLock::new();
    *IDS.get_or_init(|| {
        SPENT.map(|(fruit, stem)| {
            (
                blocks::REGISTRY.id_of(stem).expect("fruit stalk"),
                blocks::REGISTRY.id_of(fruit).expect("hanging fruit"),
            )
        })
    })
}

/// This stalk's own regrow period: `REGROW_TICKS` give or take a quarter, fixed per cell.
pub fn period(pos: [i32; 3]) -> u64 {
    let spread = REGROW_TICKS / 2;
    REGROW_TICKS - spread / 2 + crate::crops::hash(pos[0], pos[1], pos[2], 0, 0xA7) % (spread + 1)
}

/// Whether a stalk at `pos` bears fruit again after the ticks `from` (exclusive) to `to` (inclusive): when one of its
/// periods ends in the window. Depends on the cell and the two ticks alone, never on load order.
pub fn regrow(pos: [i32; 3], from: u64, to: u64) -> bool {
    if to <= from {
        return false;
    }
    let p = period(pos);
    let phase = crate::crops::hash(pos[0], pos[1], pos[2], 0, 0xA8) % p;
    (to + phase) / p > (from + phase) / p
}

type Rgb = [u8; 3];

/// A round fruit on the 16 grid: a ball of `r` voxels in three tones, a short stalk and a leaf. The apple is red and
/// squat, the pear gold-green and drawn out into a neck.
fn fruit(lit: Rgb, mid: Rgb, shade: Rgb, pear: bool) -> Vec<Voxel> {
    let g = GRID as i32;
    let mut out = Vec::new();
    let mut put = |x: i32, y: i32, z: i32, rgb: Rgb| {
        if (0..g).contains(&x) && (0..g).contains(&y) && (0..g).contains(&z) {
            out.push(Voxel {
                x: x as u8,
                y: y as u8,
                z: z as u8,
                rgb,
            });
        }
    };
    for y in 0..16i32 {
        for z in 0..16i32 {
            for x in 0..16i32 {
                // Body centre and radius per height: a pear is a small ball over a wide one.
                let (cy, r2) = if pear {
                    if y < 8 {
                        (4, 22)
                    } else {
                        (10, 9)
                    }
                } else {
                    (6, 30)
                };
                let (dx, dy, dz) = (x - 8, y - cy, z - 8);
                let (dy2, lim) = if pear && y >= 8 {
                    (dy * dy, r2)
                } else {
                    (dy * dy, r2)
                };
                if dx * dx + dy2 + dz * dz > lim || y > 12 {
                    continue;
                }
                let rgb = if dx < -1 && dy > 0 && dz < 1 {
                    lit
                } else if dx > 1 || dy < -2 {
                    shade
                } else {
                    mid
                };
                put(x, y, z, rgb);
            }
        }
    }
    let top = if pear { 13 } else { 11 };
    for y in top..top + 2 {
        put(8, y, 8, [104, 72, 66]);
    }
    for (x, y) in [(9, top + 1), (10, top + 1), (10, top + 2), (11, top + 2)] {
        put(x, y, 8, [70, 128, 80]);
    }
    out
}

const SPRITES: [(&str, &str); 4] = [
    ("apple_hang", "model_apple_hang"),
    ("pear_hang", "model_pear_hang"),
    ("apple_stem", "model_apple_stem"),
    ("pear_stem", "model_pear_stem"),
];

/// Stalk colours, apple then pear.
const STALKS: [Rgb; 2] = [[104, 72, 66], [112, 96, 66]];

/// The fruit of an item model, lifted to the top of its cell so its stalk meets the leaves above.
fn hanging(item: Vec<Voxel>) -> Vec<Voxel> {
    let top = item.iter().map(|v| v.y).max().unwrap_or(0);
    let lift = GRID - 1 - top;
    item.into_iter()
        .map(|v| Voxel { y: v.y + lift, ..v })
        .collect()
}

/// What a picked fruit leaves: the stalk hanging from the leaves.
fn stalk(rgb: Rgb) -> Vec<Voxel> {
    (10..GRID)
        .flat_map(|y| {
            [(7, 7), (7, 8), (8, 7), (8, 8)].map(|(x, z)| Voxel { x, y, z, rgb })
        })
        .collect()
}

fn model(i: usize) -> Vec<Voxel> {
    match i {
        0 => hanging(apple_voxels()),
        1 => hanging(pear_voxels()),
        _ => stalk(STALKS[i - 2]),
    }
}

/// The models, for the sprite table.
pub fn sprites() -> Vec<(&'static str, Vec<Voxel>)> {
    (0..SPRITES.len())
        .map(|i| (SPRITES[i].1, model(i)))
        .collect()
}

/// The sprite a block is drawn with, by block name.
pub fn sprite(block_name: &str) -> Option<&'static str> {
    SPRITES
        .iter()
        .find(|(n, _)| *n == block_name)
        .map(|&(_, s)| s)
}

/// The model groups, for `model::register`: each block on its own, hanging from above, walked through.
pub fn groups() -> Vec<Vec<StateDef>> {
    (0..SPRITES.len())
        .map(|i| {
            vec![StateDef {
                id: blocks::REGISTRY.id_of(SPRITES[i].0).expect("orchard block"),
                attach: Attach::Ceiling,
                bounds: crate::models::bounds_pub(&model(i)),
                collide: None,
                free: false,
                prop: true,
                joins: false,
                base_override: None,
            }]
        })
        .collect()
}

/// The apple item's fine voxels.
pub fn apple_voxels() -> Vec<Voxel> {
    fruit([222, 92, 84], [186, 52, 60], [120, 30, 70], false)
}

/// The pear item's fine voxels.
pub fn pear_voxels() -> Vec<Voxel> {
    fruit([214, 214, 104], [178, 186, 72], [110, 128, 72], true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picked_fruit_leaves_a_stalk_that_bears_again() {
        for (name, item) in FRUITING {
            let id = blocks::REGISTRY.id_of(name).expect(name);
            assert_eq!(fruit_of(id), Some(item));
            let stem = spent_of(id).unwrap();
            assert!(is_stem(stem) && !is_fruiting(stem));
            assert!(stems().contains(&(stem, id)));
        }
        // A stalk bears again within one and a half periods, whatever the scan steps.
        let pos = [3, 70, 9];
        let (mut t, mut grew) = (0, false);
        while t < REGROW_TICKS * 2 && !grew {
            grew = regrow(pos, t, t + 100);
            t += 100;
        }
        assert!(grew);
    }

    #[test]
    fn every_orchard_model_reaches_the_leaves_above() {
        for (name, voxels) in sprites() {
            assert_eq!(voxels.iter().map(|v| v.y).max(), Some(GRID - 1), "{name}");
        }
    }
}
