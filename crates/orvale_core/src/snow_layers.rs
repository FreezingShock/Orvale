//! Snow layers (14 Dec 2026): a thin cover of snow, one to seven eighths of a block deep, that the weather lays and a
//! player can stack.
//!
//! Decisions:
//! - Each depth is a block of its own, cut from the snow block (`terrane_core::block::mark_span_block`, the way a slab
//!   is), so the mesher draws it with the snow's art and no prop layer is involved. Layer `n` is `2n` sixteenths tall
//!   and collides at that height; the body steps up one layer at a time. Eight layers are the snow block itself.
//! - Holding a layer and using it on a layer adds one (`thicken`); the seventh becomes the snow block. Placed on
//!   anything else it goes in the cell in front of the face, like any block.
//! - Breaking peels one layer and drops one layer (like the petal and leaf-litter carpets): what a player stacks is what
//!   they get back. The lone bottom layer breaks into itself. Break the block under a layer and the layer pops off.
//! - Weather lays them (`lay`): a snowfall adds a layer on a flat solid top or on a leaf block, up to `NATURAL_MAX`
//!   deep, only in a place that may snow. When it is warm they melt a layer at a time (`melt`), except where it
//!   always snows. A layer is a normal edit, so a player's own stacks are never melted by a rule that cannot tell them
//!   apart from weather: both melt in the same warm spell, which is what snow does.
//! - The weather's pace and reach are the app's (`terrane_app::worker`): a burst now and then in one chunk near the
//!   player, so each burst is a single remesh.

use crate::blocks::{self, SNOW_LAYERS};
use std::sync::OnceLock;
use terrane_core::block::BlockId;
use terrane_core::model::{Attach, StateDef};
use terrane_core::registry::{Material, Shape};

/// The deepest cover weather lays by itself, in layers (half a block). A player may stack more by hand.
pub const NATURAL_MAX: u8 = 4;

/// The ids of the layers, thinnest first, and of the full snow block.
fn ids() -> &'static ([BlockId; 7], BlockId) {
    static IDS: OnceLock<([BlockId; 7], BlockId)> = OnceLock::new();
    IDS.get_or_init(|| {
        let id = |n: &str| blocks::REGISTRY.id_of(n).expect("snow layer block");
        (SNOW_LAYERS.map(id), id("snow"))
    })
}

/// How many eighths deep a block is: 1 to 7 for a layer, 8 for the snow block, `None` for anything else.
pub fn depth_of(id: BlockId) -> Option<u8> {
    let (layers, snow) = ids();
    if id == *snow {
        return Some(8);
    }
    layers.iter().position(|&l| l == id).map(|i| i as u8 + 1)
}

/// Whether `id` is one of the seven layers.
pub fn is_layer(id: BlockId) -> bool {
    depth_of(id).is_some_and(|d| d < 8)
}

/// The block of `depth` eighths (1 to 8; 8 is the snow block).
pub fn block_of(depth: u8) -> Option<BlockId> {
    let (layers, snow) = ids();
    match depth {
        1..=7 => Some(layers[depth as usize - 1]),
        8 => Some(*snow),
        _ => None,
    }
}

/// The one-layer item (what a layer drops and shows in the hand).
pub fn item() -> BlockId {
    ids().0[0]
}

/// The item of any layer; any other block is its own item.
pub fn item_of(id: BlockId) -> BlockId {
    if is_layer(id) {
        item()
    } else {
        id
    }
}

/// Marks the seven layers for the engine: cut blocks of the snow block, `2n` sixteenths tall. Called once at start with
/// the other model and cut blocks (`ground::mark_prop_blocks`).
pub fn register() {
    let (layers, snow) = ids();
    for (i, &id) in layers.iter().enumerate() {
        terrane_core::block::mark_span_block(id, *snow, 0, 2 * (i as u8 + 1));
    }
}

/// The model groups for `terrane_core::model::register`, one per layer (a group holds one state per attachment): the
/// aim box is as deep as the layer, and every layer's base is the first, so a break drops the item. The mesher draws
/// the layers, not the prop layer.
pub fn groups() -> Vec<Vec<StateDef>> {
    let (layers, _) = ids();
    layers
        .iter()
        .enumerate()
        .map(|(i, &id)| {
            vec![StateDef {
                id,
                attach: Attach::Floor,
                bounds: [0.0, 0.0, 0.0, 1.0, (i as f32 + 1.0) / 8.0, 1.0],
                collide: None,
                free: true,
                prop: false,
                joins: false,
                base_override: (i > 0).then_some(layers[0]),
            }]
        })
        .collect()
}

/// What using a held layer `held` on the layer `there` makes the cell: one layer deeper, or the snow block at eight.
/// `None` when `held` is not a layer or `there` is not one.
pub fn thicken(there: BlockId, held: BlockId) -> Option<BlockId> {
    if !is_layer(held) {
        return None;
    }
    let d = depth_of(there).filter(|&d| d < 8)?;
    block_of(d + 1)
}

/// What a break leaves: one layer less, with the one-layer item it drops. `None` for a single layer or another block:
/// those break as usual.
pub fn peel(was: BlockId) -> Option<(BlockId, BlockId)> {
    let d = depth_of(was).filter(|&d| (2..8).contains(&d))?;
    Some((block_of(d - 1)?, item()))
}

/// Whether snow can lie on `top`: a whole, solid cube or a leaf block (not a slab, a stair, a model, a plant or
/// water), or a layer of snow already there.
pub fn may_rest_on(top: BlockId) -> bool {
    if is_layer(top) {
        return true;
    }
    if terrane_core::block::is_slab(top)
        || terrane_core::block::is_shaped(top)
        || terrane_core::block::is_water(top)
        || terrane_core::block::is_prop_block(top)
    {
        return false;
    }
    blocks::def(top)
        .is_some_and(|d| d.shape == Shape::Cube && (d.solid || d.material == Material::Leaf))
}

/// What a snowfall does to the open top `top` of a column: the block to put in the cell above it (a first layer) or in
/// its own cell (one layer deeper). `None` when snow cannot lie there or the cover is already as deep as weather lays.
pub fn lay(top: BlockId) -> Option<Lay> {
    if let Some(d) = depth_of(top) {
        return (d < NATURAL_MAX).then(|| Lay {
            above: false,
            block: block_of(d + 1).expect("a layer"),
        });
    }
    may_rest_on(top).then(|| Lay {
        above: true,
        block: item(),
    })
}

/// The change one snowfall makes: `block` goes in the cell above the top (`above`) or replaces the top itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lay {
    pub above: bool,
    pub block: BlockId,
}

/// What a thaw does to the top `top` of a column: the layer one thinner, or `None` (air) for the last. `None` outside
/// the layers: a snow block is not melted away.
pub fn melt(top: BlockId) -> Option<Option<BlockId>> {
    let d = depth_of(top).filter(|&d| d < 8)?;
    Some(if d == 1 { None } else { block_of(d - 1) })
}

/// A flat stone platform with every depth in a row, for the capture lab (`TERRANE_SNOW_LAB`): cells relative to
/// `LAB_BASE`.
pub const LAB_BASE: [i32; 3] = [1024, 180, 1290];

/// The lab: a stone floor 15 by 7 with the seven layers and the snow block along its front, a grass-topped step with a
/// leaf block and a fence-free stone slab beside them for the rest cases.
pub fn lab_cells() -> Vec<([i32; 3], BlockId)> {
    let stone = blocks::REGISTRY.id_of("stone").expect("stone");
    let grass = blocks::REGISTRY.id_of("grass").expect("grass");
    let leaf = blocks::REGISTRY.id_of("leaf").expect("leaf");
    let slab = blocks::REGISTRY.id_of("stone_slab").expect("slab");
    let mut out = Vec::new();
    for x in 0..15 {
        for z in 0..7 {
            out.push(([x, 0, z], if z < 3 { grass } else { stone }));
        }
    }
    for d in 1..=8u8 {
        out.push(([d as i32 * 2 - 1, 1, 1], block_of(d).expect("depth")));
    }
    // A leaf block with a layer on it, a layer beside a stone slab, and a stack of two blocks with layers on top.
    out.push(([1, 1, 4], leaf));
    out.push(([1, 2, 4], block_of(1).expect("layer")));
    out.push(([4, 1, 4], slab));
    out.push(([5, 1, 4], block_of(2).expect("layer")));
    out.push(([8, 1, 4], stone));
    out.push(([8, 2, 4], block_of(3).expect("layer")));
    out.push(([9, 1, 4], stone));
    out.push(([9, 2, 4], stone));
    out.push(([9, 3, 4], block_of(5).expect("layer")));
    out.push(([12, 1, 4], stone));
    out.push(([12, 2, 4], block_of(7).expect("layer")));
    out.into_iter()
        .map(|([x, y, z], b)| ([LAB_BASE[0] + x, LAB_BASE[1] + y, LAB_BASE[2] + z], b))
        .collect()
}

/// The lab's camera views: `(preset, eye, yaw, pitch)`, in world coordinates.
pub fn lab_views() -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let [bx, by, bz] = LAB_BASE;
    let look = |name, e: [f32; 3], t: [f32; 3]| {
        let (dx, dy, dz) = (t[0] - e[0], t[1] - e[1], t[2] - e[2]);
        let eye = [bx as f32 + e[0], by as f32 + e[1], bz as f32 + e[2]];
        (name, eye, dz.atan2(dx), dy.atan2(dx.hypot(dz)))
    };
    vec![
        look("snow_layers_lab", [8.0, 3.2, -4.5], [8.0, 1.3, 2.0]),
        look("snow_layers_close", [4.0, 2.3, -1.2], [4.0, 1.4, 1.5]),
        look("snow_layers_rest", [8.5, 3.6, 8.5], [8.0, 1.8, 4.0]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layer(d: u8) -> BlockId {
        block_of(d).unwrap()
    }

    #[test]
    fn eight_layers_make_the_snow_block() {
        let mut here = layer(1);
        for d in 2..=7 {
            here = thicken(here, item()).expect("a deeper layer");
            assert_eq!(depth_of(here), Some(d));
        }
        // The seventh layer becomes the snow block, and the block takes no more.
        here = thicken(here, item()).expect("the block");
        assert_eq!(depth_of(here), Some(8));
        assert_eq!(thicken(here, item()), None);
    }

    #[test]
    fn only_a_layer_thickens_a_layer() {
        let dirt = blocks::REGISTRY.id_of("dirt").unwrap();
        assert_eq!(thicken(dirt, item()), None);
        assert_eq!(thicken(layer(2), dirt), None);
    }

    #[test]
    fn a_break_peels_one_layer_and_the_last_breaks_whole() {
        assert_eq!(peel(layer(5)), Some((layer(4), item())));
        assert_eq!(peel(layer(2)), Some((layer(1), item())));
        assert_eq!(peel(layer(1)), None);
        assert_eq!(peel(block_of(8).unwrap()), None);
    }

    #[test]
    fn every_layer_is_marked_with_its_height() {
        register();
        for d in 1..=7u8 {
            let info = terrane_core::block::slab_info(layer(d)).expect("marked");
            assert_eq!((info.lo, info.hi), (0, 2 * d));
            assert_eq!(info.base, block_of(8).unwrap());
        }
    }

    #[test]
    fn snow_lies_on_whole_cubes_and_leaves_and_builds_to_the_natural_depth() {
        register();
        let stone = blocks::REGISTRY.id_of("stone").unwrap();
        let leaf = blocks::REGISTRY.id_of("leaf").unwrap();
        let water = blocks::REGISTRY.id_of("water").unwrap();
        let first = Lay {
            above: true,
            block: layer(1),
        };
        assert_eq!(lay(stone), Some(first));
        assert_eq!(lay(leaf), Some(first));
        assert_eq!(lay(water), None);
        let mut top = layer(1);
        for d in 2..=NATURAL_MAX {
            let l = lay(top).expect("builds");
            assert!(!l.above);
            assert_eq!(depth_of(l.block), Some(d));
            top = l.block;
        }
        assert_eq!(lay(top), None, "weather stops at the natural depth");
        assert_eq!(lay(block_of(8).unwrap()), None);
    }

    #[test]
    fn snow_does_not_lie_on_slabs_plants_or_models() {
        register();
        crate::ground::mark_prop_blocks();
        for name in ["stone_slab", "grass_tuft", "lantern", "oak_stairs"] {
            if let Some(id) = blocks::REGISTRY.id_of(name) {
                assert_eq!(lay(id), None, "{name}");
            }
        }
    }

    #[test]
    fn a_thaw_thins_the_cover_one_layer_at_a_time() {
        assert_eq!(melt(layer(3)), Some(Some(layer(2))));
        assert_eq!(melt(layer(1)), Some(None));
        assert_eq!(melt(block_of(8).unwrap()), None);
        assert_eq!(melt(blocks::REGISTRY.id_of("stone").unwrap()), None);
    }
}
