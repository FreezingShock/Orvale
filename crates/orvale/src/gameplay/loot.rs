//! What a broken block gives. Only wood and leaves give anything so far; the other blocks wait for the
//! materials that match them (`docs/game/STAT_GEAR_LOOP.md`).

use terrane_core::block::Block;

/// The material a broken block drops, or `None` for no drop. `cell` is the block's world cell: leaves drop a
/// sapling in one of four cells, chosen from the cell so the same block always gives the same answer.
pub fn material_for_block(block: u8, cell: [i32; 3]) -> Option<&'static str> {
    if block == Block::Trunk as u8 {
        return Some("oak_log");
    }
    let leaves = [
        Block::Leaf,
        Block::LightLeaf,
        Block::PineLeaf,
        Block::AutumnLeaf,
        Block::GoldLeaf,
    ];
    if leaves.iter().any(|&l| l as u8 == block) {
        let h = cell[0].wrapping_mul(73_856_093)
            ^ cell[1].wrapping_mul(19_349_663)
            ^ cell[2].wrapping_mul(83_492_791);
        return (h as u32).is_multiple_of(4).then_some("sapling");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wood_gives_logs_and_stone_gives_nothing() {
        assert_eq!(
            material_for_block(Block::Trunk as u8, [1, 2, 3]),
            Some("oak_log")
        );
        assert_eq!(material_for_block(Block::Stone as u8, [1, 2, 3]), None);
    }

    #[test]
    fn leaves_are_deterministic_per_cell() {
        let a = material_for_block(Block::Leaf as u8, [10, 20, 30]);
        assert_eq!(a, material_for_block(Block::Leaf as u8, [10, 20, 30]));
    }
}
