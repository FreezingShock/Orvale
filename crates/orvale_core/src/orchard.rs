//! The orchard's fruit (21 Dec 2026): apple and pear trees whose canopies carry fruiting leaves. Right click on a
//! fruiting leaf shakes the fruit down (one apple or pear in hand, `fruit_of`) and leaves a plain leaf behind.
//! The trees themselves are laid out by `garden_layout::orchard`; cherries stay the bushes of `cherry_bush`.
//! Not done yet: fruit growing back on a shaken tree.
use crate::blocks;
use crate::models::GRID;
use terrane_core::block::BlockId;
use terrane_core::fine::Voxel;

pub const APPLE: &str = "orvale:apple";
pub const PEAR: &str = "orvale:pear";
/// The fruiting leaf blocks and the item each gives.
pub const FRUITING: [(&str, &str); 2] = [("apple_leaf_fruit", APPLE), ("pear_leaf_fruit", PEAR)];
/// The shaken leaf each fruiting leaf becomes (it looks like a plain leaf and grows its fruit back).
pub const SPENT: [(&str, &str); 2] = [
    ("apple_leaf_fruit", "apple_leaf_bare"),
    ("pear_leaf_fruit", "pear_leaf_bare"),
];
/// Game ticks (20 a second) a shaken leaf takes to bear again, before its own spread of plus or minus a quarter (about
/// twenty minutes).
pub const REGROW_TICKS: u64 = 20 * 60 * 20;

/// The item a fruiting leaf gives, or `None` for any other block.
pub fn fruit_of(id: BlockId) -> Option<&'static str> {
    let name = blocks::def(id)?.name;
    FRUITING.iter().find(|(n, _)| *n == name).map(|(_, i)| *i)
}

/// Whether `id` is a fruiting leaf.
pub fn is_fruiting(id: BlockId) -> bool {
    fruit_of(id).is_some()
}

/// The block a shaken fruiting leaf `id` turns into.
pub fn spent_of(id: BlockId) -> Option<BlockId> {
    let name = blocks::def(id)?.name;
    let (_, bare) = SPENT.iter().find(|(n, _)| *n == name)?;
    blocks::REGISTRY.id_of(bare)
}

/// The two bare leaf ids and the fruiting leaf each one grows back into, for the growth scan.
pub fn bare_leaves() -> [(BlockId, BlockId); 2] {
    SPENT.map(|(fruit, bare)| {
        (
            blocks::REGISTRY.id_of(bare).expect("bare leaf"),
            blocks::REGISTRY.id_of(fruit).expect("fruit leaf"),
        )
    })
}

/// This leaf's own regrow period: `REGROW_TICKS` give or take a quarter, fixed per cell.
pub fn period(pos: [i32; 3]) -> u64 {
    let spread = REGROW_TICKS / 2;
    REGROW_TICKS - spread / 2 + crate::crops::hash(pos[0], pos[1], pos[2], 0, 0xA7) % (spread + 1)
}

/// Whether a bare leaf at `pos` bears fruit again after the ticks `from` (exclusive) to `to` (inclusive): when one of its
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
    fn fruiting_leaves_give_their_fruit() {
        for (name, item) in FRUITING {
            let id = blocks::REGISTRY.id_of(name).expect(name);
            assert_eq!(fruit_of(id), Some(item));
            assert!(is_fruiting(id));
        }
        for (_, fruit) in bare_leaves() {
            assert!(is_fruiting(fruit));
        }
        let apple = blocks::REGISTRY.id_of("apple_leaf_fruit").unwrap();
        let bare = spent_of(apple).unwrap();
        assert!(!is_fruiting(bare));
        // A bare leaf bears again within one and a half periods, whatever the scan steps.
        let pos = [3, 70, 9];
        let (mut t, mut grew) = (0, false);
        while t < REGROW_TICKS * 2 && !grew {
            grew = regrow(pos, t, t + 100);
            t += 100;
        }
        assert!(grew);
    }
}
