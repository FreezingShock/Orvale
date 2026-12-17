//! The spawn village's lanterns are model blocks (`orvale_core::models`): each one must lean on something that can hold it,
//! stand in a clear cell, and come out the same on every call. Lanterns belong on the sides and overhangs of buildings and
//! on lampposts, never inside a wall or on top of a log.
use orvale_core::{blocks, carpentry, models, village};
use terrane_core::block::BlockId;
use terrane_core::{
    block::Block,
    model::{Attach, Dir},
};

const SEED: u64 = 7;

/// The block of the village at an offset, as an id. Air is 0. A state block wins over the plain block, as in the generator.
fn id_at(dx: i32, dy: i32, dz: i32) -> BlockId {
    if let Some(s) = village::state_block(dx, dy, dz, SEED) {
        return s;
    }
    village::block(dx, dy, dz, SEED).map_or(0, |b| b as BlockId)
}

/// Every lantern of the village within the plaza's reach: its cell and its state.
fn lanterns() -> Vec<([i32; 3], Attach)> {
    let mut out = Vec::new();
    for dx in -90..=90 {
        for dz in -90..=90 {
            for dy in 0..=village::HEIGHT {
                if let Some(a) = models::attach_of(id_at(dx, dy, dz)) {
                    out.push(([dx, dy, dz], a));
                }
            }
        }
    }
    out
}

#[test]
fn every_village_lantern_leans_on_a_block_that_can_hold_it() {
    let all = lanterns();
    assert!(all.len() >= 30, "only {} lanterns", all.len());
    for (cell, attach) in all {
        let s = attach.support_cell(cell);
        let held = id_at(s[0], s[1], s[2]);
        assert!(
            models::supports(held, attach),
            "the {attach:?} lantern at {cell:?} leans on {} ({held})",
            blocks::def(held).map_or("?", |d| d.name)
        );
    }
}

#[test]
fn a_lantern_never_replaces_a_wall_or_a_log() {
    // A state lantern's cell is air in the plain village: it never cuts a wall block out, and the cell is not
    // shared with a window, a post or a roof.
    for dx in -90..=90 {
        for dz in -90..=90 {
            for dy in 0..=village::HEIGHT {
                // A roof stair or eave slab deliberately takes over the roof block under it at the finest level (the block stays
                // for the coarse levels), so only the other state blocks must stand in clear air.
                let state = village::state_block(dx, dy, dz, SEED);
                // The biome's planks and logs take over the authored oak ones (`village::house_state`).
                let wood = matches!(
                    village::block(dx, dy, dz, SEED),
                    Some(terrane_core::block::Block::Plank | terrane_core::block::Block::Trunk)
                );
                // A window's glass cube becomes a pane, and a chimney breast takes the roof block at the eave.
                let swapped = matches!(
                    village::block(dx, dy, dz, SEED),
                    Some(
                        terrane_core::block::Block::Glass
                            | terrane_core::block::Block::Thatch
                            | terrane_core::block::Block::Tile
                            | terrane_core::block::Block::DarkStone
                    )
                );
                // The plaza, the avenues and their arches re-skin their plain stone (and the ground layer) with stone
                // brick and polished andesite at full detail (`village::plaza`, `avenue_state`).
                let reskinned = dy == 0
                    || matches!(
                        village::block(dx, dy, dz, SEED),
                        Some(terrane_core::block::Block::Stone)
                    );
                if !wood
                    && !swapped
                    && !reskinned
                    && state.is_some_and(|id| {
                        // Field ground takes over the plain dirt or water under it on purpose (`village_farm`).
                        !(orvale_core::farming::is_tilled(id) || orvale_core::farming::water(id))
                            && orvale_core::stairs::stair_of(id).is_none()
                            && orvale_core::carpentry::slab_of(id).is_none()
                    })
                {
                    assert_eq!(
                        village::block(dx, dy, dz, SEED),
                        None,
                        "a state lantern at ({dx}, {dy}, {dz}) sits in a block"
                    );
                }
            }
        }
    }
}

#[test]
fn no_lantern_sits_on_top_of_a_log() {
    for (cell, attach) in lanterns() {
        if attach != Attach::Floor {
            continue;
        }
        let below = id_at(cell[0], cell[1] - 1, cell[2]);
        assert_ne!(
            below,
            Block::Trunk as BlockId,
            "a lantern on a log at {cell:?}"
        );
        assert_ne!(
            below,
            Block::Birch as BlockId,
            "a lantern on a log at {cell:?}"
        );
    }
}

#[test]
fn the_village_has_each_kind_of_lantern() {
    let all = lanterns();
    let count = |f: fn(Attach) -> bool| all.iter().filter(|(_, a)| f(*a)).count();
    assert!(count(|a| a == Attach::Floor) >= 2, "standing lanterns");
    assert!(count(|a| a == Attach::Ceiling) >= 20, "hanging lanterns");
    assert!(
        count(|a| matches!(a, Attach::Wall(_))) >= 4,
        "wall lanterns"
    );
    // Wall lanterns face more than one way, so the houses' turns carry them round.
    let mut dirs: Vec<Dir> = all
        .iter()
        .filter_map(|(_, a)| match a {
            Attach::Wall(d) => Some(*d),
            _ => None,
        })
        .collect();
    dirs.sort_by_key(|d| d.step());
    dirs.dedup();
    assert!(dirs.len() >= 2, "wall lanterns all face {dirs:?}");
}

#[test]
fn the_lanterns_are_the_same_every_call() {
    assert_eq!(lanterns(), lanterns());
}

#[test]
fn a_lamppost_is_a_fence_post_an_arm_and_a_hanging_lantern() {
    // The lamppost at (18, -12) reaches toward the plaza: its arm is at (17, 4, -12) and the lantern hangs under it.
    let fence = Some(carpentry::fence_id(0));
    for dy in 2..=5 {
        assert_eq!(
            village::state_block(18, dy, -12, SEED),
            fence,
            "post at {dy}"
        );
    }
    assert_ne!(
        village::state_block(18, 1, -12, SEED),
        None,
        "the stone footing"
    );
    assert_ne!(village::state_block(18, 6, -12, SEED), None, "the slab cap");
    assert_eq!(village::state_block(17, 5, -12, SEED), fence, "the arm");
    assert_eq!(
        village::state_block(17, 4, -12, SEED),
        Some(models::lantern_id(Attach::Ceiling))
    );
    // The posts are fences, not logs: no trunk and no plank in the plain blocks.
    assert_eq!(village::block(18, 4, -12, SEED), None);
    assert_eq!(village::block(17, 5, -12, SEED), None);
}
