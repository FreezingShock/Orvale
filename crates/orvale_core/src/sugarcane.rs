//! Sugarcane (13 Dec 2026): a tall green reed that stands on sand, dirt or grass with water against its foot. Three
//! make paper.
//!
//! Where it grows in the wild is the engine's rule (`terrane_core::reeds`); this file is what the block is and does.
//! Decisions:
//! - It is a model block: four slim jointed stalks a block tall, drawn as fine voxels, with pale nodes every few
//!   voxels. A block with another cane above it is a plain stem; the top one has shorter stalks and drooping blades.
//! - Placing it needs a cane below it, or sand, dirt or grass with water beside the ground block (the same block row
//!   as the ground, one of the four sides). The world grows it by the same rule.
//! - It is a walk-through plant: no collision, no damage. By hand it breaks quickly and drops itself, and breaking one
//!   takes every cane stacked above it (as the cactus does).
use crate::blocks;
use crate::models::GRID;
use std::sync::OnceLock;
use terrane_core::block::{is_water, BlockId};
use terrane_core::fine::{Prop, Voxel};
use terrane_core::model::{Attach, StateDef};

type Rgb = [u8; 3];
const G: i32 = GRID as i32;

/// The stalk in the light, in its mid tone, in shade (leaning blue-purple, never black), the pale node, and the blade.
const LIT: Rgb = [156, 212, 112];
const MID: Rgb = [118, 180, 94];
const SHADE: Rgb = [74, 130, 98];
const NODE: Rgb = [206, 232, 150];
const BLADE: Rgb = [136, 200, 98];
const BLADE_TIP: Rgb = [176, 220, 120];

/// The corner (x, z) of each 2 by 2 stalk and how tall each stands in the top block. Stems run the whole block.
const STALKS: [(i32, i32, i32); 4] = [(2, 3, 12), (9, 2, 10), (5, 9, 13), (11, 10, 11)];

/// The id of the sugarcane block.
pub fn id() -> BlockId {
    crate::blocks::REGISTRY
        .id_of("sugarcane")
        .expect("sugarcane block")
}

/// Gives the world its sugarcane block (`terrane_core::reeds::set_block_id`). Called with `ground::mark_prop_blocks`.
pub fn register() {
    terrane_core::reeds::set_block_id(id());
}

/// Whether `id` is the sugarcane.
pub fn is_cane(id: BlockId) -> bool {
    static ID: OnceLock<BlockId> = OnceLock::new();
    id == *ID.get_or_init(self::id)
}

/// The voxels of a cane block on the 16 grid. `top` is the last block of a stem: shorter stalks with blades.
fn voxels(top: bool) -> Vec<Voxel> {
    let mut out = Vec::new();
    let mut put = |x: i32, y: i32, z: i32, rgb: Rgb| {
        if (0..G).contains(&x) && (0..G).contains(&y) && (0..G).contains(&z) {
            out.push(Voxel {
                x: x as u8,
                y: y as u8,
                z: z as u8,
                rgb,
            });
        }
    };
    for (i, &(x0, z0, h)) in STALKS.iter().enumerate() {
        let tall = if top { h } else { G };
        for y in 0..tall {
            // A node ring every fifth voxel, offset per stalk so the joints do not line up.
            let node = (y + i as i32 * 2) % 5 == 4;
            for dz in 0..2 {
                for dx in 0..2 {
                    let rgb = if node {
                        NODE
                    } else if dx == 0 && dz == 0 {
                        LIT
                    } else if dx == 1 && dz == 1 {
                        SHADE
                    } else {
                        MID
                    };
                    put(x0 + dx, y, z0 + dz, rgb);
                }
            }
        }
        if top {
            // Four blades off the top of the stalk, each rising a voxel and then drooping outward.
            let (cx, cz) = (x0, z0);
            for (sx, sz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                for k in 1..=4 {
                    let (bx, bz) = (
                        cx + if sx > 0 { 1 + k } else { sx * k },
                        cz + if sz > 0 { 1 + k } else { sz * k },
                    );
                    let by = h - 1 + if k < 3 { 1 } else { 0 } - (k / 4);
                    put(bx, by, bz, if k == 4 { BLADE_TIP } else { BLADE });
                }
            }
            // The crown: a pale bud in the middle of the blades.
            put(x0, h, z0, BLADE_TIP);
            put(x0 + 1, h, z0 + 1, BLADE);
        }
    }
    out
}

/// The box a cane fills, as fractions of its cell.
pub const BOUNDS: [f32; 6] = [1.0 / 16.0, 0.0, 1.0 / 16.0, 15.0 / 16.0, 1.0, 15.0 / 16.0];

const SPRITE_TOP: &str = "model_cane_top";
const SPRITE_STEM: &str = "model_cane_stem";

/// The sprites, for the library: the bladed top and the plain stem.
pub fn sprites() -> Vec<(&'static str, Vec<Voxel>)> {
    vec![(SPRITE_TOP, voxels(true)), (SPRITE_STEM, voxels(false))]
}

/// The prop a placed cane is drawn as: a stem when another cane stands on it, else the bladed top.
pub fn prop(block: BlockId, x: i32, y: i32, z: i32, above: BlockId) -> Option<Prop> {
    if !is_cane(block) {
        return None;
    }
    let name = if is_cane(above) {
        SPRITE_STEM
    } else {
        SPRITE_TOP
    };
    let id = crate::ground::sprites().get(name, None, 1)?;
    Some(Prop::at(x, y, z, id))
}

/// The model group, for `model::register`: it stands on the ground (or a cane) and the body walks through it.
pub fn groups() -> Vec<Vec<StateDef>> {
    vec![vec![StateDef {
        id: id(),
        attach: Attach::Floor,
        bounds: BOUNDS,
        collide: None,
        free: false,
        prop: true,
        joins: false,
        base_override: None,
    }]]
}

/// The item as held and in icons: the bladed cane.
pub fn item_voxels() -> Vec<Voxel> {
    voxels(true)
}

/// Whether a cane may be placed in `cell`: on a cane, or on sand, dirt or grass with water beside that ground block.
/// `block` reads the world.
pub fn may_stand(cell: [i32; 3], block: &mut dyn FnMut(i32, i32, i32) -> BlockId) -> bool {
    let [x, y, z] = cell;
    let below = block(x, y - 1, z);
    if is_cane(below) {
        return true;
    }
    let ground = blocks::REGISTRY.id_of("sand") == Some(below)
        || blocks::REGISTRY.id_of("dirt") == Some(below)
        || blocks::REGISTRY.id_of("grass") == Some(below);
    ground
        && [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .into_iter()
            .any(|(dx, dz)| is_water(block(x + dx, y - 1, z + dz)))
}

/// The cane cells stacked straight above `cell`, bottom first. A cane needs a cane or ground below it, so when `cell`
/// has just gone, every one of these goes too. `block` reads the world.
pub fn stacked_above(
    cell: [i32; 3],
    block: &mut dyn FnMut(i32, i32, i32) -> BlockId,
) -> Vec<[i32; 3]> {
    let mut out = Vec::new();
    let mut y = cell[1] + 1;
    while is_cane(block(cell[0], y, cell[2])) {
        out.push([cell[0], y, cell[2]]);
        y += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use terrane_core::block::AIR;

    fn named(n: &str) -> BlockId {
        blocks::REGISTRY.id_of(n).unwrap()
    }

    #[test]
    fn the_cane_is_a_quick_walk_through_plant_model_that_drops_itself() {
        let d = crate::blocks::def(id()).unwrap();
        assert_eq!(d.material, terrane_core::registry::Material::Plant);
        assert!(!d.solid && d.hardness.unwrap() < 1.0);
        assert_eq!(d.shape, terrane_core::registry::Shape::Model);
        assert!(is_cane(id()) && !is_cane(AIR));
        assert!(groups()[0][0].collide.is_none());
    }

    #[test]
    fn it_stands_on_a_cane_or_on_ground_with_water_at_its_foot() {
        let (sand, dirt, grass, stone) =
            (named("sand"), named("dirt"), named("grass"), named("stone"));
        let water = terrane_core::block::Block::Water as BlockId;
        // Ground at y = 9, the cell at y = 10; water beside the ground block at (6, 9, 5).
        let world = |ground: BlockId, wet: bool| {
            move |x: i32, y: i32, z: i32| match (x, y, z) {
                (5, 9, 5) => ground,
                (6, 9, 5) if wet => water,
                (6, 10, 5) if wet => water,
                _ => AIR,
            }
        };
        for ground in [sand, dirt, grass] {
            assert!(may_stand([5, 10, 5], &mut world(ground, true)), "{ground}");
            assert!(
                !may_stand([5, 10, 5], &mut world(ground, false)),
                "dry {ground}"
            );
        }
        assert!(!may_stand([5, 10, 5], &mut world(stone, true)), "stone");
        // Water one block up the side (not at the ground block's row) does not count.
        let mut high = |x: i32, y: i32, z: i32| match (x, y, z) {
            (5, 9, 5) => sand,
            (6, 10, 5) => water,
            _ => AIR,
        };
        assert!(!may_stand([5, 10, 5], &mut high));
        // On another cane: always, wet or dry.
        let mut stacked = |_: i32, y: i32, _: i32| if y == 9 { id() } else { AIR };
        assert!(may_stand([5, 10, 5], &mut stacked));
    }

    #[test]
    fn breaking_a_cane_takes_every_one_stacked_above_it() {
        let c = id();
        let col = |x: i32, y: i32, z: i32| {
            if x == 3 && z == 4 && (10..14).contains(&y) {
                c
            } else {
                AIR
            }
        };
        assert_eq!(
            stacked_above([3, 11, 4], &mut |x, y, z| col(x, y, z)),
            vec![[3, 12, 4], [3, 13, 4]]
        );
        assert!(stacked_above([3, 13, 4], &mut |x, y, z| col(x, y, z)).is_empty());
    }

    #[test]
    fn the_voxels_stay_in_the_cell_and_the_stem_runs_the_whole_block() {
        for top in [false, true] {
            let v = voxels(top);
            assert!(!v.is_empty());
            assert!(v
                .iter()
                .all(|q| (q.x as i32) < G && (q.y as i32) < G && (q.z as i32) < G));
            if !top {
                assert_eq!(v.iter().map(|q| q.y).max(), Some(15));
            }
        }
        assert!(voxels(true).iter().any(|q| q.rgb == BLADE_TIP), "blades");
    }
}
