//! One leaf item per tree (Nate, 14 Dec 2026). A tree species has one leaf item, named "<Species> Leaves". The shade
//! (light or dark) and the season are not part of what the item is: a placed leaf picks its shade 50/50 from its position
//! (`placed_shade`), and the seasonal tint is a property of the block the renderer draws, not of the item.
//!
//! The block keys keep their older names (they are in saves and caches); `family_key` folds every shade and spare
//! block into the one item key, and `name_of` gives the item its name.

/// A species' leaves: the item key (the block the menu and the bag hold), the name the player reads, the key of the
/// shade a placement picks half of the time (the same key when the species has one block), the wood the family sorts
/// beside in the creative menu, and the blocks that are the same leaf (`family_key` folds them into the item).
pub struct LeafFamily {
    pub item: &'static str,
    pub name: &'static str,
    pub shade: &'static str,
    pub wood: &'static str,
    pub same_as: &'static [&'static str],
}

pub const FAMILIES: [LeafFamily; 9] = [
    LeafFamily {
        item: "leaf_meadow",
        name: "Oak Leaves",
        shade: "light_leaf",
        wood: "plank",
        same_as: &[
            "leaf",
            "light_leaf",
            "leaf_forest",
            "leaf_forest_light",
            "leaf_olive",
            "leaf_olive_light",
            "apple_leaf_fruit",
            "pear_leaf_fruit",
            "apple_leaf_bare",
            "pear_leaf_bare",
        ],
    },
    LeafFamily {
        item: "birch_leaf",
        name: "Birch Leaves",
        shade: "birch_leaf_light",
        wood: "birch_plank",
        same_as: &["birch_leaf_light"],
    },
    LeafFamily {
        item: "leaf_pine",
        name: "Spruce Leaves",
        shade: "leaf_pine_light",
        wood: "spruce_plank",
        same_as: &["leaf_pine_light"],
    },
    LeafFamily {
        item: "pine_leaf",
        name: "Pine Leaves",
        shade: "pine_leaf",
        wood: "spruce_plank",
        same_as: &[],
    },
    LeafFamily {
        item: "maple_leaf",
        name: "Maple Leaves",
        shade: "maple_leaf",
        wood: "maple_plank",
        same_as: &["autumn_leaf"],
    },
    LeafFamily {
        item: "cherry_leaf",
        name: "Cherry Leaves",
        shade: "cherry_leaf",
        wood: "cherry_plank",
        same_as: &["gold_leaf"],
    },
    LeafFamily {
        item: "acacia_leaf",
        name: "Acacia Leaves",
        shade: "acacia_leaf_light",
        wood: "acacia_plank",
        same_as: &["acacia_leaf_light"],
    },
    LeafFamily {
        item: "willow_leaf",
        name: "Willow Leaves",
        shade: "willow_leaf_light",
        wood: "willow_plank",
        same_as: &["willow_leaf_light"],
    },
    LeafFamily {
        item: "palm",
        name: "Palm Leaves",
        shade: "palm",
        wood: "palm_plank",
        same_as: &[],
    },
];

/// The family a leaf block key belongs to (its item key, a shade or a spare block of it).
pub fn family_of(key: &str) -> Option<&'static LeafFamily> {
    FAMILIES
        .iter()
        .find(|f| f.item == key || f.same_as.contains(&key))
}

/// The item key of a leaf block key, or `None` for a block that is no leaf.
pub fn item_of(key: &str) -> Option<&'static str> {
    family_of(key).map(|f| f.item)
}

/// The name of a leaf item key (`Oak Leaves`), or `None` for a key that is no leaf item.
pub fn name_of(item_key: &str) -> Option<&'static str> {
    FAMILIES.iter().find(|f| f.item == item_key).map(|f| f.name)
}

/// The shade a leaf placed at `cell` takes: the item's own block or its shade, 50/50 by a hash of the position, so the
/// same cell always picks the same one.
pub fn placed_shade(item_key: &str, cell: [i32; 3]) -> Option<&'static str> {
    let f = FAMILIES.iter().find(|f| f.item == item_key)?;
    Some(if shade_roll(cell) { f.shade } else { f.item })
}

fn shade_roll(cell: [i32; 3]) -> bool {
    let mut h = (cell[0] as u32).wrapping_mul(0x9E37_79B1)
        ^ (cell[1] as u32).wrapping_mul(0x85EB_CA77)
        ^ (cell[2] as u32).wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 13;
    h & 1 == 1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks;

    #[test]
    fn every_leaf_block_belongs_to_one_family() {
        for d in blocks::DEFS.iter() {
            if d.material == terrane_core::registry::Material::Leaf {
                assert!(family_of(d.name).is_some(), "{} has no leaf family", d.name);
            }
        }
        for f in &FAMILIES {
            for k in [f.item, f.shade]
                .into_iter()
                .chain(f.same_as.iter().copied())
            {
                assert!(blocks::REGISTRY.id_of(k).is_some(), "{k} is no block");
            }
            assert!(f.name.ends_with(" Leaves"), "{}", f.name);
        }
    }

    #[test]
    fn a_placed_shade_is_steady_and_about_half() {
        let mut light = 0;
        for x in 0..40 {
            for z in 0..40 {
                let a = placed_shade("birch_leaf", [x, 5, z]);
                assert_eq!(a, placed_shade("birch_leaf", [x, 5, z]));
                if a == Some("birch_leaf_light") {
                    light += 1;
                }
            }
        }
        assert!((680..920).contains(&light), "{light} of 1600 are light");
    }
}
