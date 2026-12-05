//! What a broken block gives. A trunk gives a log and leaves may give a sapling (their loot tables). Any other
//! block that can be put down drops itself, as an item in its own name, so what you dig you can hold and place.

use crate::blocks;
use crate::gameplay::inventory::item_block;
use terrane_core::block::Block;
use terrane_core::registry::Material;

/// A second, rarer drop from a broken block: a trunk sometimes gives sap (one break in four), and glow stone
/// sometimes crumbles to gem dust (one in three). Chosen from the cell, so a block always gives the same answer.
/// Sap and gem dust are the ingredients of the oak axe and the charms, so these two are how the chain starts.
pub fn bonus_for_block(block: u8, cell: [i32; 3]) -> Option<&'static str> {
    if block == Block::Trunk as u8 {
        return one_in(cell, 4, 0x5bd1_e995).then_some("orvale:sap");
    }
    if blocks::REGISTRY.id_of("glow_stone") == Some(block) {
        return one_in(cell, 3, 0x2545_f491).then_some("orvale:gem_dust");
    }
    None
}

/// True for one cell in `n`, by a hash of the cell and a salt. The high bits are used, which vary across cells.
fn one_in(cell: [i32; 3], n: u32, salt: u32) -> bool {
    let h = cell[0].wrapping_mul(73_856_093)
        ^ cell[1].wrapping_mul(19_349_663)
        ^ cell[2].wrapping_mul(83_492_791)
        ^ salt as i32;
    ((h as u32) >> 16).is_multiple_of(n)
}

/// The material a broken block drops, or `None` for no drop. `cell` is the block's world cell: leaves drop a
/// sapling in one of four cells, chosen from the cell so the same block always gives the same answer.
pub fn material_for_block(block: u8, cell: [i32; 3]) -> Option<&'static str> {
    if block == Block::Trunk as u8 {
        return Some("orvale:oak_log");
    }
    let def = blocks::def(block)?;
    if def.material == Material::Leaf {
        let h = cell[0].wrapping_mul(73_856_093)
            ^ cell[1].wrapping_mul(19_349_663)
            ^ cell[2].wrapping_mul(83_492_791);
        return (h as u32).is_multiple_of(4).then_some("orvale:sapling");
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
            Some("orvale:oak_log")
        );
        assert_eq!(
            material_for_block(Block::Stone as u8, [1, 2, 3]),
            Some("stone")
        );
    }

    #[test]
    fn a_path_drops_a_path_and_never_wheat() {
        assert_eq!(
            material_for_block(Block::Path as u8, [1, 2, 3]),
            Some("path")
        );
        assert_ne!(
            material_for_block(Block::Path as u8, [1, 2, 3]),
            material_for_block(Block::Wheat as u8, [1, 2, 3])
        );
    }

    /// Every block in the table, checked against its family: a wood block gives its log, a leaf gives a sapling or
    /// nothing, and every other block that can be put down drops itself. Air and water give nothing.
    #[test]
    fn every_block_drops_its_own_family_of_item() {
        use terrane_core::registry::Material;
        for id in 1..blocks::DEFS.len() as u8 {
            let def = blocks::def(id).expect("the table has this id");
            let drop = material_for_block(id, [0, 5, 0]);
            if id == Block::Trunk as u8 {
                assert_eq!(drop, Some("orvale:oak_log"), "{} gives its log", def.name);
            } else if def.material == Material::Leaf {
                assert!(
                    matches!(drop, None | Some("orvale:sapling")),
                    "{} gives a sapling or nothing, not {drop:?}",
                    def.name
                );
            } else if item_block(def.name).is_some() {
                assert_eq!(drop, Some(def.name), "{} drops itself", def.name);
            } else {
                assert_eq!(
                    drop, None,
                    "{} is not an item, so it gives nothing",
                    def.name
                );
            }
        }
    }

    #[test]
    fn air_and_water_give_nothing() {
        assert_eq!(material_for_block(Block::Air as u8, [1, 2, 3]), None);
        assert_eq!(material_for_block(Block::Water as u8, [1, 2, 3]), None);
    }

    #[test]
    fn trunks_give_sap_and_glow_stone_gives_gem_dust_some_of_the_time() {
        let sap = (0..400)
            .filter(|&x| bonus_for_block(Block::Trunk as u8, [x, 5, 9]).is_some())
            .count();
        // About one in four: far from none and far from all.
        assert!(
            (60..140).contains(&sap),
            "sap came from {sap} of 400 trunks"
        );
        let glow = blocks::REGISTRY.id_of("glow_stone").unwrap();
        let dust = (0..400)
            .filter(|&x| bonus_for_block(glow, [x, 5, 9]) == Some("orvale:gem_dust"))
            .count();
        assert!(
            (80..200).contains(&dust),
            "gem dust came from {dust} of 400 stones"
        );
        assert_eq!(bonus_for_block(Block::Stone as u8, [1, 2, 3]), None);
    }

    #[test]
    fn leaves_are_deterministic_per_cell() {
        let a = material_for_block(Block::Leaf as u8, [10, 20, 30]);
        assert_eq!(a, material_for_block(Block::Leaf as u8, [10, 20, 30]));
    }
}
