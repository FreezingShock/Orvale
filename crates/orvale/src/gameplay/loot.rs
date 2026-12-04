//! What a broken block gives. A trunk gives a log and leaves may give a sapling (their loot tables). Any other
//! block that can be put down drops itself, as an item in its own name, so what you dig you can hold and place.

use crate::blocks;
use crate::gameplay::inventory::item_block;
use terrane_core::block::Block;
use terrane_core::registry::Material;

/// The material a broken block drops, or `None` for no drop. `cell` is the block's world cell: leaves drop a
/// sapling in one of four cells, chosen from the cell so the same block always gives the same answer.
pub fn material_for_block(block: u8, cell: [i32; 3]) -> Option<&'static str> {
    if block == Block::Trunk as u8 {
        return Some("oak_log");
    }
    let def = blocks::def(block)?;
    if def.material == Material::Leaf {
        let h = cell[0].wrapping_mul(73_856_093)
            ^ cell[1].wrapping_mul(19_349_663)
            ^ cell[2].wrapping_mul(83_492_791);
        return (h as u32).is_multiple_of(4).then_some("sapling");
    }
    // Any other block drops itself, if it is an item (air and water are not).
    item_block(def.name).map(|_| def.name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wood_gives_logs_and_stone_gives_itself() {
        assert_eq!(
            material_for_block(Block::Trunk as u8, [1, 2, 3]),
            Some("oak_log")
        );
        assert_eq!(
            material_for_block(Block::Stone as u8, [1, 2, 3]),
            Some("stone")
        );
    }

    #[test]
    fn air_and_water_give_nothing() {
        assert_eq!(material_for_block(Block::Air as u8, [1, 2, 3]), None);
        assert_eq!(material_for_block(Block::Water as u8, [1, 2, 3]), None);
    }

    #[test]
    fn leaves_are_deterministic_per_cell() {
        let a = material_for_block(Block::Leaf as u8, [10, 20, 30]);
        assert_eq!(a, material_for_block(Block::Leaf as u8, [10, 20, 30]));
    }
}
