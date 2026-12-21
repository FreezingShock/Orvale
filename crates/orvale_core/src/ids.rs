//! The game's content ids: the names saves, caches and tools use, and the tests that keep them honest.
//!
//! The namespace of every game id is `orvale`, so `orvale:grass` and the bare `grass` are the same block. The
//! engine's rules are in `terrane_core::ids`. Blocks are numbered by their index in `blocks::DEFS`, and saves and
//! caches keep those numbers, so the block table only grows at the end.
use crate::blocks;
use crate::gameplay::data;
use terrane_core::ids::Names;
use terrane_core::region::BlockIds;
use terrane_core::registry::BlockDef;

/// The namespace of every game content id.
pub const NAMESPACE: &str = "orvale";

/// The block names in id order, as they were on 4 Dec 2026 (b26cd65, when `blocks::DEFS` had 66 entries). Frozen:
/// a region edit or cache written with these numbers can be read through this list. Never edit it. A new block is
/// appended to `blocks::DEFS`, and `append_only` allows that.
pub const LEGACY_BLOCKS_V1: [&str; 66] = [
    "air",
    "grass",
    "dirt",
    "sand",
    "stone",
    "dark_stone",
    "snow",
    "path",
    "cobble",
    "plank",
    "trunk",
    "leaf",
    "light_leaf",
    "pine_leaf",
    "autumn_leaf",
    "gold_leaf",
    "lantern",
    "water",
    "marble",
    "birch",
    "forest_grass",
    "forest_light",
    // Retired 8 Dec 2026 (see `RETIRED_BLOCKS`): kept so the numbers hold.
    "olive_grass",
    "olive_light",
    "pine_grass",
    "pine_light",
    "thatch",
    "tile",
    "rose",
    "wheat_crop",
    "worn_grass",
    "clay",
    "gravel",
    "glass",
    "palm",
    "leaf_meadow",
    "leaf_forest",
    "leaf_forest_light",
    "leaf_olive",
    "leaf_olive_light",
    "leaf_pine",
    "leaf_pine_light",
    "mossy_cobble",
    "brick",
    "whitewash",
    "sandstone",
    "chiselled_stone",
    "dark_brick",
    "dark_plank",
    "timber_frame",
    "birch_plank",
    "stripped_trunk",
    "packed_earth",
    "peat",
    "coal_ore",
    "iron_ore",
    "gold_ore",
    "glow_stone",
    "grass_tuft",
    "tall_grass",
    "flower_yellow",
    "flower_blue",
    "poppy",
    "bush",
    "mushroom",
    "pebble",
];

/// Each block's name, in id order, read from the table at compile time.
const fn names_of<const N: usize>(defs: &[BlockDef; N]) -> [&'static str; N] {
    let mut out = [""; N];
    let mut i = 0;
    while i < N {
        out[i] = defs[i].name;
        i += 1;
    }
    out
}

/// The name of each block in `blocks::DEFS`, in id order.
pub const BLOCK_NAMES: [&str; blocks::DEFS.len()] = names_of(&blocks::DEFS);

/// The game's blocks as a name table: `BLOCKS.id_of("grass")` and `BLOCKS.canonical_of(id)`.
pub const BLOCKS: Names = Names::new(NAMESPACE, &BLOCK_NAMES);

/// The terrain blocks the generator places (forest floor, coarse dirt, granite, andesite, slate), looked up by name.
/// A name the table lacks gives a zero id, which the generator reads as "none".
pub fn terrain_palette() -> terrane_core::content::Palette {
    let id = |name: &str| {
        BLOCKS
            .id_of(name)
            .map_or(0, |i| i as terrane_core::block::BlockId)
    };
    let kit = |m: &str| terrane_core::content::PathKit {
        top: id(m),
        slab: id(&format!("{m}_slab")),
        stairs: ["south", "north", "east", "west"].map(|f| id(&format!("{m}_stair_{f}"))),
    };
    terrane_core::content::Palette {
        forest_floor: id("forest_floor"),
        coarse_dirt: id("coarse_dirt"),
        granite: id("granite"),
        andesite: id("andesite"),
        slate: id("slate"),
        diorite: id("diorite"),
        calcite: id("calcite"),
        path_slab: id("path_slab"),
        // Desert trails keep the brown path: sand there would hide the trail.
        desert_path: terrane_core::content::PathKit::NONE,
        highland_path: kit("gravel"),
        path_stairs: ["south", "north", "east", "west"].map(|f| id(&format!("path_stair_{f}"))),
    }
}

/// The block table as text: every name in id order, one per line. The gencache folds it into its version, so a
/// change to the table (a reorder, a rename or a new block) starts a new cache folder, and old cached chunks are
/// never read with new numbers. The worker passes it in with the spawn content's source.
pub fn table_source() -> String {
    let mut text = String::new();
    for name in BLOCK_NAMES {
        text.push_str(name);
        text.push('\n');
    }
    text
}

/// Retired blocks and the block each one reads as now. The olive grass blocks went on 8 Dec 2026: the autumn and
/// steppe ground is the one grass block (`grass`) in an olive colour. Their table entries stay, so the numbers of
/// every later block hold; nothing generates them, the creative menu hides them, and a save that names one loads
/// as its grass.
pub const RETIRED_BLOCKS: [(&str, &str); 4] = [
    ("olive_grass", "grass"),
    ("olive_light", "grass"),
    ("olive_grass_slab", "grass_slab"),
    ("olive_grass_slab_top", "grass_slab_top"),
];

/// Whether a block name is retired (see `RETIRED_BLOCKS`).
pub fn is_retired(name: &str) -> bool {
    RETIRED_BLOCKS.iter().any(|(old, _)| *old == bare(name))
}

/// How the game's saves name their blocks: this table,.
pub const BLOCK_IDS: BlockIds = BlockIds {
    table: BLOCKS,
    retired: &RETIRED_BLOCKS,
};

/// A key without its namespace: `orvale:oak_log` gives `oak_log`, and a bare name gives itself.
pub fn bare(key: &str) -> &str {
    key.strip_prefix("orvale:").unwrap_or(key)
}

/// Whether a table's key and a key a caller asks for name the same content. `orvale:oak_log` and `oak_log` do.
pub fn same_key(table: &str, asked: &str) -> bool {
    bare(table) == bare(asked)
}

/// Whether a key names something a recipe, a yield or a drop can use: a material, an item, or a block.
pub fn resolves(key: &str) -> bool {
    key == crate::gameplay::inventory::ANY_LOG
        || data::material(key).is_some()
        || data::item(key).is_some()
        || blocks::REGISTRY.id_of(key).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::{loot, recipe};
    use terrane_core::block::BlockId;
    use terrane_core::ids::append_only;

    #[test]
    fn block_names_only_grow_from_the_legacy_list() {
        let check = append_only(&LEGACY_BLOCKS_V1, &BLOCK_NAMES);
        assert!(check.is_ok(), "{check:?}");
        // New blocks are appended after the legacy ones, so the table may only be longer.
        assert!(BLOCK_NAMES.len() >= LEGACY_BLOCKS_V1.len());
    }

    #[test]
    fn block_names_are_valid_unique_and_fit_the_id_space() {
        BLOCKS
            .validate(terrane_core::block::ID_SPACE)
            .expect("the block table is valid");
    }

    #[test]
    fn a_block_resolves_by_bare_and_canonical_name_to_its_id() {
        for (id, name) in BLOCK_NAMES.iter().enumerate() {
            let canonical = format!("{NAMESPACE}:{name}");
            assert_eq!(BLOCKS.id_of(name), Some(id), "{name}");
            assert_eq!(BLOCKS.id_of(&canonical), Some(id), "{name}");
            assert_eq!(BLOCKS.canonical_of(id).as_deref(), Some(canonical.as_str()));
        }
    }

    #[test]
    fn recipe_ingredients_and_products_resolve() {
        for recipe in recipe::all() {
            for (key, _) in recipe.ingredients {
                assert!(
                    resolves(key),
                    "recipe {} needs {key:?}, which is not a material, item or block",
                    recipe.key
                );
            }
            if let recipe::Makes::Items { key, .. } = recipe.makes {
                assert!(
                    resolves(key),
                    "recipe {} makes {key:?}, which is not a material, item or block",
                    recipe.key
                );
            }
        }
    }

    #[test]
    fn yields_and_drops_resolve() {
        for (_, key) in data::YIELDS {
            assert!(resolves(key), "a yield names {key:?}");
        }
        for id in 0..BLOCK_NAMES.len() as BlockId {
            for cell in [[0, 0, 0], [1, 2, 3], [9, -4, 17]] {
                if let Some(key) = loot::material_for_block(id, cell) {
                    assert!(resolves(key), "block {id} drops {key:?}");
                }
            }
        }
        let trunk = terrane_core::block::Block::Trunk as BlockId;
        let glow = blocks::REGISTRY
            .id_of("glow_stone")
            .expect("glow stone is in the table");
        for cell in (0..200).map(|i| [i, i * 3 - 7, -i]) {
            for id in [trunk, glow] {
                if let Some(key) = loot::bonus_for_block(id, cell) {
                    assert!(resolves(key), "a bonus drop names {key:?}");
                }
            }
        }
    }

    #[test]
    fn gear_recipes_name_real_items() {
        for item in data::ITEMS.iter().filter(|i| !i.recipe.is_empty()) {
            for (key, _) in item.recipe {
                assert!(resolves(key), "{} needs {key:?}", item.key);
            }
        }
    }

    #[test]
    fn table_source_lists_every_block_in_id_order() {
        let text = table_source();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines, BLOCK_NAMES.to_vec());
    }

    #[test]
    fn the_gencache_folder_follows_the_block_table() {
        use terrane_core::gencache::GenCache;
        let base = std::env::temp_dir().join(format!("orvale_ids_gencache_{}", std::process::id()));
        let spawn = terrane_core::content::SpawnContent::source(&crate::village::SPAWN);
        let with_table = format!("{spawn}\0{}", table_source());
        let a = GenCache::open(&base, 7, &with_table).expect("cache folder");
        let same = GenCache::open(&base, 7, &with_table).expect("cache folder");
        assert_eq!(a.dir(), same.dir(), "the same table gives the same folder");
        let changed = format!(
            "{spawn}\0{}",
            table_source().replacen("grass\n", "grass2\n", 1)
        );
        let b = GenCache::open(&base, 7, &changed).expect("cache folder");
        assert_ne!(a.dir(), b.dir(), "a changed table gives a new folder");
        drop((a, same, b));
        let _ = std::fs::remove_dir_all(&base);
    }
}
