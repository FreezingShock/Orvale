//! Carrot cake (17 Dec 2026): a cake that stands on the floor and is eaten slice by slice where it stands.
//!
//! Decisions (Nate, 17 Dec: "making carrot cake placeable and eatable on the floor only"):
//! - Four block ids: the whole cake and three eaten ones (`CAKE`, slices left 4, 3, 2, 1). The whole cake is the item and
//!   what every state belongs to (`StateDef::base_override`).
//! - Floor only: each state is a model that stands on a floor (`Attach::Floor`), so it can only go on top of a block and
//!   falls away when that block is broken, as a candle does.
//! - A right click on a cake eats one slice (`eaten`): the buffs of `orvale:carrot_cake_slice` start (`food::FOODS`), the
//!   cake goes down a state, and the last slice takes the cake away. Any hand works; the click goes to the cake first.
//! - Breaking a whole cake drops the cake; breaking an eaten one drops nothing (`is_eaten`), so a cake cannot be refilled.
//! - Each state is a fine-voxel model on the 16 grid (`voxels`): a 12 by 12 cake, two sponge layers around a cream
//!   filling under a cream-cheese top with a carrot on every slice. The sponge is one colour per height, so a cut
//!   shows the layers. Shade is blue-purple, never black.
use crate::models::Canvas;
use std::sync::OnceLock;
use terrane_core::block::BlockId;
use terrane_core::fine::Voxel;

type Rgb = [u8; 3];

/// The cake's four states by slices left, whole first. The first is the item.
pub const CAKE: [&str; 4] = ["carrot_cake", "carrot_cake_3", "carrot_cake_2", "carrot_cake_1"];

/// The sprite of each state, `cake_` and the block's name, so a sprite never shares a name with a block.
pub const SPRITES: [&str; 4] = [
    "cake_carrot_cake",
    "cake_carrot_cake_3",
    "cake_carrot_cake_2",
    "cake_carrot_cake_1",
];

/// The food one slice gives (a material, so its icon and tooltip are the usual ones).
pub const SLICE: &str = "orvale:carrot_cake_slice";

/// The first and last cells the cake covers on each axis.
const LO: i32 = 2;
const HI: i32 = 13;
/// Columns one slice takes.
const COLUMNS: i32 = 3;

const SPONGE_FOOT: Rgb = [0xA8, 0x5C, 0x36];
const SPONGE_DEEP: Rgb = [0xCC, 0x78, 0x38];
const SPONGE: Rgb = [0xDC, 0x8A, 0x42];
const SPONGE_LIGHT: Rgb = [0xEC, 0xA2, 0x58];
const CREAM: Rgb = [0xF6, 0xE9, 0xD2];
const CREAM_SHADE: Rgb = [0xD9, 0xC6, 0xC0];
const CREAM_LIGHT: Rgb = [0xFF, 0xF6, 0xE6];
const NUT: Rgb = [0x7A, 0x4C, 0x4C];
const CARROT: Rgb = [0xF2, 0x8C, 0x2E];
const CARROT_DEEP: Rgb = [0xD2, 0x6C, 0x28];
const LEAF: Rgb = [0x6E, 0xB2, 0x4A];

/// The state a block id is (slices left, 1 to 4). `None` for any other block.
pub fn slices_of(id: BlockId) -> Option<u8> {
    static IDS: OnceLock<[BlockId; 4]> = OnceLock::new();
    let ids = IDS.get_or_init(|| CAKE.map(|n| crate::blocks::REGISTRY.id_of(n).expect("cake block")));
    ids.iter().position(|&i| i == id).map(|i| 4 - i as u8)
}

/// Whether `id` is any state of the cake.
pub fn is_cake(id: BlockId) -> bool {
    slices_of(id).is_some()
}

/// Whether `id` is a cake with a slice gone: it breaks without a drop.
pub fn is_eaten(id: BlockId) -> bool {
    slices_of(id).is_some_and(|n| n < 4)
}

/// The block of a cake with `n` slices left (1 to 4).
pub fn block(n: u8) -> Option<BlockId> {
    if !(1..=4).contains(&n) {
        return None;
    }
    crate::blocks::REGISTRY.id_of(CAKE[4 - n as usize])
}

/// What eating a slice leaves: the next state, or `None` (the cell empties) after the last. `None` also for another
/// block, so ask `is_cake` first.
pub fn eaten(id: BlockId) -> Option<Option<BlockId>> {
    let n = slices_of(id)?;
    Some(if n > 1 { block(n - 1) } else { None })
}

/// The item name of a cake state's name (`carrot_cake_2` -> `carrot_cake`), for the family lists.
pub fn base_name(name: &str) -> Option<&'static str> {
    CAKE.contains(&name).then_some(CAKE[0])
}

/// A cheap hash for the flecks.
fn hash(x: i32, y: i32, z: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(73_856_093)
        ^ (y as u32).wrapping_mul(19_349_663)
        ^ (z as u32).wrapping_mul(83_492_791);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^ (h >> 15)
}

/// The model with `n` slices left.
fn model(n: u8) -> Canvas {
    let mut c = Canvas::default();
    // Slices go from the low x side: the first column still standing.
    let first = LO + COLUMNS * (4 - n as i32);
    for x in first..=HI {
        for z in LO..=HI {
            let edge = x == first || x == HI || z == LO || z == HI;
            // Height by height: foot, sponge, filling, sponge, top.
            for y in 0..=6 {
                let mut rgb = match y {
                    0 => SPONGE_FOOT,
                    1 => SPONGE_DEEP,
                    2 => SPONGE,
                    3 => CREAM,
                    4 => SPONGE,
                    5 => SPONGE_LIGHT,
                    _ => CREAM,
                };
                // Nuts and grated carrot flecks in the sponge.
                if matches!(y, 1 | 2 | 4 | 5) && hash(x, y, z) % 9 == 0 {
                    rgb = NUT;
                }
                if y == 6 {
                    // A lighter run round the top rim, a swirl of light dots across it.
                    if edge {
                        rgb = CREAM_LIGHT;
                    } else if hash(x, 6, z) % 7 == 0 {
                        rgb = CREAM_SHADE;
                    }
                }
                c.set(x, y, z, rgb);
            }
        }
    }
    // A carrot on every slice: a two-voxel orange root lying on the top with a green tuft at its thick end.
    for (cx, cz) in [(3, 4), (6, 9), (9, 5), (12, 10)] {
        if cx < first {
            continue;
        }
        c.set(cx, 7, cz, CARROT);
        c.set(cx, 7, cz + 1, CARROT_DEEP);
        c.set(cx, 8, cz, LEAF);
        c.set(cx - 1, 7, cz, LEAF);
    }
    c
}

/// The model of one cake state, by sprite name.
pub fn voxels(sprite: &str) -> Option<Vec<Voxel>> {
    let i = SPRITES.iter().position(|s| *s == sprite)?;
    Some(model(4 - i as u8).done())
}

/// Every cake sprite, for the sprite table (`models::sprites`).
pub fn sprites() -> Vec<(&'static str, Vec<Voxel>)> {
    SPRITES
        .iter()
        .map(|&s| (s, voxels(s).expect("cake sprite")))
        .collect()
}

/// The sprite a cake block is drawn with, by block name.
pub fn sprite(block_name: &str) -> Option<&'static str> {
    CAKE.iter()
        .position(|n| *n == block_name)
        .map(|i| SPRITES[i])
}

/// Tells the engine about the cake: each state is a one-state model group standing on a floor, whose base is the whole
/// cake (so a break of the whole one drops it). Called from `models::register`.
pub fn groups() -> Vec<Vec<terrane_core::model::StateDef>> {
    use terrane_core::model::{Attach, StateDef};
    let base = block(4).expect("cake");
    CAKE.iter()
        .zip(SPRITES)
        .map(|(n, sprite)| {
            let id = crate::blocks::REGISTRY.id_of(n).expect("cake block");
            let v = voxels(sprite).expect("cake model");
            vec![StateDef {
                base_override: (id != base).then_some(base),
                ..StateDef::held(id, Attach::Floor, crate::models::bounds_pub(&v))
            }]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_states_walk_down_to_nothing() {
        let whole = block(4).unwrap();
        assert_eq!(slices_of(whole), Some(4));
        let mut at = whole;
        for left in (1..4).rev() {
            at = eaten(at).unwrap().unwrap();
            assert_eq!(slices_of(at), Some(left));
        }
        assert_eq!(eaten(at), Some(None));
        assert_eq!(eaten(0), None);
    }

    #[test]
    fn only_a_whole_cake_drops() {
        assert!(!is_eaten(block(4).unwrap()));
        for n in 1..4 {
            assert!(is_eaten(block(n).unwrap()));
        }
    }

    #[test]
    fn each_slice_taken_shrinks_the_model() {
        let sizes: Vec<usize> = SPRITES.iter().map(|s| voxels(s).unwrap().len()).collect();
        assert!(sizes.windows(2).all(|w| w[0] > w[1]), "{sizes:?}");
        // Every state keeps a carrot.
        for s in SPRITES {
            assert!(voxels(s).unwrap().iter().any(|v| v.rgb == CARROT), "{s}");
        }
    }
}
