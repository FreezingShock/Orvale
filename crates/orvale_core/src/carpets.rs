//! Ground carpets that build up in stages: cherry petals and maple leaf litter, one to four layers in a cell.
//!
//! Placing a carpet on a carpet of its kind adds a layer (up to four). Breaking a carpet peels one layer off and drops
//! one carpet, so what a player puts down is what they get back.

use crate::blocks;
use terrane_core::block::BlockId;

/// Each kind's stages, thinnest first. The first name is the item a player holds.
pub const KINDS: [[&str; 4]; 2] = [
    [
        "cherry_petals",
        "cherry_petals_2",
        "cherry_petals_3",
        "cherry_petals_4",
    ],
    [
        "maple_leaf_litter",
        "maple_leaf_litter_2",
        "maple_leaf_litter_3",
        "maple_leaf_litter_4",
    ],
];

/// The kind and stage (0 = one layer, 3 = four) of a carpet block.
pub fn stage_of(id: BlockId) -> Option<(usize, usize)> {
    let name = blocks::def(id)?.name;
    KINDS
        .iter()
        .enumerate()
        .find_map(|(k, stages)| stages.iter().position(|&s| s == name).map(|s| (k, s)))
}

fn id(kind: usize, stage: usize) -> Option<BlockId> {
    blocks::REGISTRY.id_of(KINDS[kind][stage])
}

/// The carpet a cell becomes when `held` is placed on `there`: one layer more, when both are the same kind and the
/// cell is not already full.
pub fn thicken(there: BlockId, held: BlockId) -> Option<BlockId> {
    let (kind, stage) = stage_of(there)?;
    let (held_kind, _) = stage_of(held)?;
    (kind == held_kind && stage < 3)
        .then(|| id(kind, stage + 1))
        .flatten()
}

/// What a broken carpet leaves behind (one layer less), with the one-layer item it drops. `None` for a single layer
/// or any other block: those break as usual.
pub fn peel(id_was: BlockId) -> Option<(BlockId, BlockId)> {
    let (kind, stage) = stage_of(id_was)?;
    (stage > 0)
        .then(|| Some((id(kind, stage - 1)?, id(kind, 0)?)))
        .flatten()
}

/// The one-layer item of any carpet stage (the item a stage block drops or shows in the hand).
pub fn item_of(id_was: BlockId) -> BlockId {
    stage_of(id_was)
        .and_then(|(k, _)| id(k, 0))
        .unwrap_or(id_was)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stage_is_a_block() {
        for (k, stages) in KINDS.iter().enumerate() {
            for (s, name) in stages.iter().enumerate() {
                let b = blocks::REGISTRY.id_of(name).expect(name);
                assert_eq!(stage_of(b), Some((k, s)));
            }
        }
    }

    #[test]
    fn layers_stack_to_four_and_peel_back_one_at_a_time() {
        let one = id(0, 0).unwrap();
        let mut cell = one;
        for s in 1..4 {
            cell = thicken(cell, one).unwrap();
            assert_eq!(stage_of(cell), Some((0, s)));
        }
        assert_eq!(thicken(cell, one), None, "four layers is full");
        let litter = id(1, 0).unwrap();
        assert_eq!(thicken(one, litter), None, "kinds do not mix");
        for s in (0..3).rev() {
            let (left, drop) = peel(cell).unwrap();
            assert_eq!(stage_of(left), Some((0, s)));
            assert_eq!(drop, one);
            cell = left;
        }
        assert_eq!(peel(cell), None, "one layer breaks as usual");
        assert_eq!(item_of(id(1, 3).unwrap()), litter);
    }
}
