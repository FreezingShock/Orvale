//! The order of the creative menu. Items sort by category, then by *family* (a wood set, a stone set, a tool kind,
//! an armour set), then by the piece inside the family (log, plank, slab, stair, fence, door ...), then by colour in the
//! wool order. A name the tables do not know sorts after the known ones of its category by name, so a new item always
//! lands in its category and next to its family if its name follows the pattern (`<family>_slab`, `<colour>_<thing>`).
//! To place a new item exactly, add its family to the table of its category below.
use super::creative::{Category, Listing};

/// The sixteen colours in dye order. A name that starts with one is that colour's piece of a set.
pub const COLOURS: [&str; 16] = [
    "white",
    "light_gray",
    "gray",
    "black",
    "brown",
    "red",
    "orange",
    "yellow",
    "lime",
    "green",
    "cyan",
    "light_blue",
    "blue",
    "purple",
    "magenta",
    "pink",
];

/// Where a family sits in a table of family names; unknown names go after the known ones.
fn rank(table: &[&str], family: &str) -> u16 {
    table
        .iter()
        .position(|f| *f == family)
        .map_or(900, |i| i as u16)
}

/// `red_bed` is `("bed", 5)`; a name with no colour is itself and colour 0.
pub fn split_colour(name: &str) -> (&str, u8) {
    for (i, c) in COLOURS.iter().enumerate() {
        if let Some(rest) = name.strip_prefix(c).and_then(|r| r.strip_prefix('_')) {
            // `light_gray_x` must not read as `light` + `gray_x`: the colours are tried in a fixed order and no colour
            // is a prefix of a later one except `gray` and `blue`, which only start with their own word.
            return (rest, i as u8);
        }
    }
    (name, 0)
}

/// Stone, earth and everything else in the Blocks tab, as a family and a piece. Woods are `<wood>_plank`.
const WOODS: [&str; 9] = [
    "plank",
    "birch_plank",
    "dark_plank",
    "spruce_plank",
    "maple_plank",
    "acacia_plank",
    "willow_plank",
    "palm_plank",
    "cherry_plank",
];

const BLOCK_FAMILIES: &[&str] = &[
    // Ground and earth.
    "grass",
    "forest_grass",
    "forest_light",
    "pine_grass",
    "pine_light",
    "worn_grass",
    "dirt",
    "coarse_dirt",
    "forest_floor",
    "path",
    "packed_earth",
    "peat",
    "clay",
    "gravel",
    "sand",
    "sandstone",
    "snow",
    "snow_layer",
    "tilled_dirt",
    "wet_tilled_dirt",
    "wheat_sprout",
    "wheat_seedling",
    "wheat_shoot",
    "wheat_stalk",
    "wheat_joint",
    "wheat_boot",
    "wheat_flower",
    "barley_sprout",
    "barley_seedling",
    "barley_shoot",
    "barley_stalk",
    "barley_joint",
    "barley_boot",
    "barley_flower",
    // Stone sets.
    "stone",
    "cobble",
    "mossy_cobble",
    "dark_stone",
    "granite",
    "andesite",
    "diorite",
    "calcite",
    "slate",
    "polished_andesite",
    "polished_granite",
    "polished_diorite",
    "stone_brick",
    "basalt",
    "smooth_basalt",
    "deepslate",
    "smooth_deepslate",
    "deepslate_tiles",
    "deepslate_bricks",
    "tuff",
    "polished_tuff",
    "tuff_bricks",
    "gravel_bricks",
    "smooth_sandstone",
    "sandstone_tiles",
    "sandstone_bricks",
    "mossy_stone_brick",
    "red_sandstone",
    "smooth_red_sandstone",
    "red_sandstone_tiles",
    "red_sandstone_bricks",
    "red_sand",
    "chiselled_stone",
    "brick",
    "dark_brick",
    "tile",
    "thatch",
    "hay_bale",
    "barley_bale",
    // The Garden (18 Dec 2026).
    "rich_soil",
    // Ore and ingot storage (15 Dec 2026).
    "iron_bars_block",
    "iron_block",
    "gold_bars_block",
    "gold_block",
    "coal_block",
    "lapis_block",
    "redspark_block",
    "diamond_block",
    "emerald_block",
    "sunbrass_block",
    "azure_steel_block",
    "glow_steel_block",
    "rime_diamond_block",
    "verdant_block",
    // Ores.
    "coal_ore",
    "iron_ore",
    "gold_ore",
    "lapis_ore",
    "redspark_ore",
    "diamond_ore",
    "emerald_ore",
    "bone_block",
    // Glass, then wool.
    "glass",
    "glass_pane",
    "wool",
    // Stations.
    "crafting_table",
    "furnace",
    "blast_furnace",
    "smoker",
    "cutting_board",
    "compost_bin",
    "whetwheel",
    "lectern",
    "loom",
    "fletching_bench",
    "stone_saw",
    "map_table",
    "chest",
    "anvil",
    "enchanting_table",
];

/// Wood pieces in order: log, stripped log, plank, slab, stair, fence, fence gate, door, trapdoor, sign.
fn wood_family(name: &str) -> Option<(String, u8)> {
    let (stem, piece) = if let Some(s) = name.strip_suffix("_stair_south") {
        (s, 4)
    } else if let Some(s) = name.strip_suffix("_slab") {
        (s, 3)
    } else if let Some(s) = name.strip_suffix("_fence") {
        (s, 5)
    } else if let Some(w) = name.strip_suffix("_fence_gate") {
        return Some((door_family(w), 6));
    } else if let Some(w) = name.strip_suffix("_door") {
        return Some((door_family(w), 7));
    } else if let Some(w) = name.strip_suffix("_trapdoor") {
        return Some((door_family(w), 8));
    } else if let Some(w) = name.strip_suffix("_sign") {
        return Some((door_family(w), 9));
    } else {
        (name, 2)
    };
    match stem {
        "trunk" => Some(("plank".into(), 0)),
        "stripped_trunk" => Some(("plank".into(), 1)),
        "birch" | "palm" => Some((format!("{stem}_plank"), 0)),
        _ if stem.ends_with("_log") => Some((format!("{}_plank", &stem[..stem.len() - 4]), 0)),
        _ if WOODS.contains(&stem) => Some((stem.to_string(), piece)),
        _ => None,
    }
}

/// `oak` (the first wood) is `plank`; `dark_oak` is `dark_plank`; any other wood `w` is `w_plank`.
fn door_family(wood: &str) -> String {
    match wood {
        "oak" => "plank".into(),
        "dark_oak" => "dark_plank".into(),
        w => format!("{w}_plank"),
    }
}

/// A block's (family rank, piece) in the Blocks tab.
fn block_place(name: &str) -> (u16, u8, String) {
    if let Some((fam, piece)) = wood_family(name) {
        return (rank(&WOODS, &fam), piece, String::new());
    }
    // A tree's leaves sit after its other wood pieces (`leaf_types`).
    if let Some(f) = crate::leaf_types::family_of(name) {
        return (rank(&WOODS, f.wood), 10, f.item.to_string());
    }
    let (stem, colour) = split_colour(name);
    let (base, piece) = if let Some(s) = stem.strip_suffix("_stair_south") {
        (s, 4)
    } else if let Some(s) = stem.strip_suffix("_slab") {
        (s, 3)
    } else if let Some(s) = stem.strip_suffix("_wall") {
        (s, 5)
    } else {
        (stem, 2)
    };
    let _ = colour;
    (200 + rank(BLOCK_FAMILIES, base), piece, base.to_string())
}

const DECOR_FAMILIES: &[&str] = &[
    // Flowers, then plants, then lights and fittings, then the coloured sets.
    "rose",
    "poppy",
    "poppy_orange",
    "flower_yellow",
    "flower_blue",
    "daisy_white",
    "daisy_pink",
    "aster",
    "heather",
    "marigold",
    "sunflower",
    "lavender",
    "foxglove",
    "clover",
    "yarrow",
    "bluebell",
    "grass_tuft",
    "tall_grass",
    "dry_grass",
    "red_shrub",
    "bush",
    "mushroom",
    "sapling",
    "cactus",
    "sugarcane",
    "moss_block",
    "cherry_petals",
    "maple_leaf_litter",
    "moss_carpet",
    "pebble",
    "lantern",
    "candle",
    "glow_stone",
    "marble",
    "tile",
    "whitewash",
    "timber_frame",
    "carpet",
    "bed",
    "banner",
];

const TOOL_FAMILIES: &[&str] = &[
    "sword",
    "spear",
    "bow",
    "arrow",
    "tipped_arrow",
    "pickaxe",
    "axe",
    "shovel",
    "hoe",
    "fishing_rod",
    "shears",
    "knife",
    "bucket",
    "water_bucket",
];
const TIERS: [&str; 9] = [
    "wood",
    "oak",
    "stone",
    "iron",
    "sunbrass",
    "azure",
    "glow_steel",
    "rime",
    "verdant",
];

const ARMOR_SETS: [&str; 9] = [
    "leather",
    "slate",
    "forgeplate",
    "sunbrass",
    "azure",
    "glow_steel",
    "rime",
    "verdant",
    "wood",
];
const ARMOR_PIECES: [&str; 4] = ["helmet", "chestplate", "leggings", "boots"];

const FOOD_FAMILIES: &[&str] = &[
    "wheat",
    "grain",
    "wheat_seeds",
    "barley",
    "barley_seeds",
    "carrot",
    "potato",
    "rice",
    "rice_seeds",
    "corn",
    "corn_seeds",
    "onion",
    "onion_seeds",
    "wheat_flour",
    "barley_flour",
    "wheat_bread",
    "barley_bread",
    "golden_carrot",
    "baked_potato",
    "carrot_cake",
    "carrot_cake_slice",
    "cherry_pie",
    "cherry_pie_slice",
    "wheat_pretzel",
    "honey_biscuit",
    "cherry",
    "egg",
    "venison",
    "rabbit",
    "chicken",
    "pork",
    "mutton",
    "carp",
    "perch",
    "trout",
    "char",
    "catfish",
    "pike",
    "cod",
    "bream",
];

const MATERIAL_FAMILIES: &[&str] = &[
    // Wood and plant.
    "oak_log",
    "stick",
    "sap",
    "paper", // Ore and gems.
    "coal",
    "lapis_lazuli",
    "redspark_dust",
    "diamond",
    "emerald",
    "pearl", // Metals.
    "iron_bars",
    "gold_bars",
    "iron_ingot",
    "gold_ingot",
    "sunbrass_ingot",
    "azure_steel_ingot",
    "glow_steel_ingot",
    "rime_diamond_ingot",
    "verdant_ingot",
    // Dyes and cloth.
    "dye",
    "wool",
    "cloth",
    "tattered_cloth",
    // Drops.
    "hide",
    "leather",
    "antler",
    "rotting_flesh",
    "bone",
    "feather",
    "flint",
    "fox_tail",
    "honeycomb",
    // Magic and farm helpers.
    "gem_dust",
    "xp_bottle",
    "ember",
    "fertilizer",
    "bone_meal",
];

fn plain(table: &[&str], name: &str) -> (u16, u8, String) {
    let (stem, colour) = split_colour(name);
    let _ = colour;
    (rank(table, stem), 0, stem.to_string())
}

/// A raw item comes before its cooked form: `raw_cod` is `cod` piece 0, `cooked_cod` piece 1.
fn food_place(name: &str) -> (u16, u8, String) {
    if let Some(f) = name.strip_prefix("raw_") {
        return (rank(FOOD_FAMILIES, f), 0, f.to_string());
    }
    if let Some(f) = name.strip_prefix("cooked_") {
        return (rank(FOOD_FAMILIES, f), 1, f.to_string());
    }
    plain(FOOD_FAMILIES, name)
}

/// Tools and weapons: kind first (swords, spears, bows, arrows, pickaxes ...), then the tier from wood up.
fn tool_place(name: &str) -> (u16, u8, String) {
    let (stem, _) = split_colour(name);
    for (i, t) in TIERS.iter().enumerate() {
        if let Some(kind) = stem.strip_prefix(t).and_then(|r| r.strip_prefix('_')) {
            return (rank(TOOL_FAMILIES, kind), i as u8, kind.to_string());
        }
    }
    let kind = if name.ends_with("tipped_arrow") {
        "tipped_arrow"
    } else {
        stem
    };
    let kind = match kind {
        "hunters_spear" => "spear",
        k => k,
    };
    (rank(TOOL_FAMILIES, kind), 0, kind.to_string())
}

/// Armour: one set after another from leather up, each helmet, chestplate, leggings, boots.
fn armor_place(name: &str) -> (u16, u8, String) {
    for (pi, piece) in ARMOR_PIECES.iter().enumerate() {
        if let Some(set) = name.strip_suffix(piece).and_then(|r| r.strip_suffix('_')) {
            return (rank(&ARMOR_SETS, set), pi as u8, set.to_string());
        }
    }
    (900, 0, name.to_string())
}

/// A talisman or companion tier suffix (`_ii`, `_iii`) sorts after its base.
fn equipment_place(l: &Listing, name: &str) -> (u16, u8, String) {
    let (stem, tier) = if let Some(s) = name.strip_suffix("_iii") {
        (s, 2)
    } else if let Some(s) = name.strip_suffix("_ii") {
        (s, 1)
    } else {
        (name, 0)
    };
    (l.sub as u16, tier, stem.to_string())
}

/// The sort key of a listing: category, family rank, piece, family name (for unknown families), colour, id.
pub fn menu_key(l: &Listing) -> (u8, u16, u8, String, u8, String) {
    let cat = Category::ALL
        .iter()
        .position(|c| *c == l.category)
        .unwrap_or(0) as u8;
    let name = crate::ids::bare(&l.id);
    let colour = split_colour(name).1;
    let (fam, piece, stem) = match l.category {
        Category::Blocks => block_place(name),
        Category::Decor => {
            // Beds, carpets, banners and candles are one set each, in colour order (the natural candle first).
            let (s, _) = split_colour(name);
            let key = ["carpet", "bed", "banner", "candle"]
                .into_iter()
                .find(|k| s == *k)
                .unwrap_or(s);
            (rank(DECOR_FAMILIES, key), 0, key.to_string())
        }
        Category::Tools => tool_place(name),
        Category::Armor => armor_place(name),
        Category::Equipment => equipment_place(l, name),
        Category::Creatures => egg_place(name),
        Category::Food => food_place(name),
        Category::Materials => {
            let (s, _) = split_colour(name);
            let key = if s == "dye" { "dye" } else { name };
            (rank(MATERIAL_FAMILIES, key), 0, key.to_string())
        }
    };
    (cat, fam, piece, stem, colour, l.id.clone())
}

/// Spawn eggs in the order of `Kind::ALL`.
fn egg_place(name: &str) -> (u16, u8, String) {
    let at = crate::creatures::Kind::ALL
        .iter()
        .position(|k| crate::creatures::egg::key(*k).ends_with(name))
        .unwrap_or(99);
    (at as u16, 0, name.to_string())
}
