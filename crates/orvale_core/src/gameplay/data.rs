//! The starter content, as data: materials, stats, items, reforge prefixes and yields.
//!
//! Numbers are placeholders for the balance pass (`docs/game/STAT_GEAR_LOOP.md`). Adding content is
//! adding a row. Each table below is a `const` slice, so it lives in the binary and needs no loading.

use super::action::Action;
use super::effect::{Effect, Target};
use super::inventory::ANY_LOG;
use super::item::{Armour, Cost, ItemDef, Layer, MaterialDef, Trinket};
use super::recipe::{Makes, Recipe};
use super::reforge::{Bonus, Category, Grade, Prefix, PrefixKind};
use super::stat::{Family, StatDef, TrainedBy};
use crate::ids::same_key;
use crate::stats::Stat;
use terrane_core::registry::Tool;

/// Materials. The family is the stat line the material belongs to.
pub const MATERIALS: &[MaterialDef] = &[
    MaterialDef {
        key: "orvale:oak_log",
        name: "Oak Log",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:sap",
        name: "Sap",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:stick",
        name: "Stick",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:bucket",
        name: "Bucket",
        family: Family::Iron,
    },
    MaterialDef {
        key: "orvale:arrow",
        name: "Arrow",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:shears",
        name: "Shears",
        family: Family::Iron,
    },
    // Flint and steel (17 Dec 2026): strikes a spark to light a candle (`candles`).
    MaterialDef {
        key: "orvale:flint_and_steel",
        name: "Flint and Steel",
        family: Family::Iron,
    },
    // Knives (15 Dec 2026): kitchen tools for the cooking stations (`cooking.rs`). They have no use yet.
    MaterialDef {
        key: "orvale:iron_knife",
        name: "Iron Knife",
        family: Family::Iron,
    },
    MaterialDef {
        key: "orvale:gold_knife",
        name: "Gold Knife",
        family: Family::Iron,
    },
    MaterialDef {
        key: "orvale:diamond_knife",
        name: "Diamond Knife",
        family: Family::Iron,
    },
    MaterialDef {
        key: "orvale:water_bucket",
        name: "Water Bucket",
        family: Family::Iron,
    },
    MaterialDef {
        key: "orvale:wheat",
        name: "Wheat",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:wheat_seeds",
        name: "Wheat Seeds",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:barley",
        name: "Barley",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:barley_seeds",
        name: "Barley Seeds",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:rice",
        name: "Rice",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:rice_seeds",
        name: "Rice Seeds",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:corn",
        name: "Corn",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:corn_seeds",
        name: "Corn Seeds",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:onion",
        name: "Onion",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:onion_seeds",
        name: "Onion Seeds",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:carrot",
        name: "Carrot",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:potato",
        name: "Potato",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:wheat_flour",
        name: "Wheat Flour",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:barley_flour",
        name: "Barley Flour",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:wheat_bread",
        name: "Wheat Bread",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:barley_bread",
        name: "Barley Bread",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:golden_carrot",
        name: "Golden Carrot",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:baked_potato",
        name: "Baked Potato",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:carrot_cake_slice",
        name: "Carrot Cake Slice",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:cherry_pie_slice",
        name: "Cherry Pie Slice",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:wheat_pretzel",
        name: "Wheat Pretzel",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:honey_biscuit",
        name: "Honey Biscuit",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:fertilizer",
        name: "Fertilizer",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:gem_dust",
        name: "Glowstone Dust",
        family: Family::Gems,
    },
    MaterialDef {
        key: "orvale:hearth_mark",
        name: "Hearth Mark",
        family: Family::Gems,
    },
    MaterialDef {
        key: "orvale:xp_bottle",
        name: "Experience Bottle",
        family: Family::Gems,
    },
    MaterialDef {
        key: "orvale:coal",
        name: "Coal",
        family: Family::Mineral,
    },
    MaterialDef {
        key: "orvale:iron_bars",
        name: "Iron Bars",
        family: Family::Mineral,
    },
    MaterialDef {
        key: "orvale:gold_bars",
        name: "Gold Bars",
        family: Family::Mineral,
    },
    MaterialDef {
        key: "orvale:lapis_lazuli",
        name: "Lapis Lazuli",
        family: Family::Mineral,
    },
    MaterialDef {
        // Named Redspark by Nate (7 Dec). The key stays orvale:redspark_dust so saves stay valid.
        key: "orvale:redspark_dust",
        name: "Redspark",
        family: Family::Mineral,
    },
    MaterialDef {
        key: "orvale:diamond",
        name: "Diamond",
        family: Family::Mineral,
    },
    // The first two metals of the ore chain (docs/plans/ore-progression.md, tier 3): refined from the bars an ore
    // gives, with coal. They feed the alloys below.
    MaterialDef {
        key: "orvale:iron_ingot",
        name: "Iron Ingot",
        family: Family::Mineral,
    },
    MaterialDef {
        key: "orvale:gold_ingot",
        name: "Gold Ingot",
        family: Family::Mineral,
    },
    MaterialDef {
        key: "orvale:sunbrass_ingot",
        name: "Sunbrass Ingot",
        family: Family::Mineral,
    },
    MaterialDef {
        key: "orvale:azure_steel_ingot",
        name: "Azure Steel Ingot",
        family: Family::Mineral,
    },
    MaterialDef {
        key: "orvale:glow_steel_ingot",
        name: "Glow Steel Ingot",
        family: Family::Mineral,
    },
    MaterialDef {
        key: "orvale:rime_diamond_ingot",
        name: "Rime Diamond Ingot",
        family: Family::Mineral,
    },
    MaterialDef {
        key: "orvale:verdant_ingot",
        name: "Verdant Ingot",
        family: Family::Mineral,
    },
    MaterialDef {
        key: "orvale:emerald",
        name: "Emerald",
        family: Family::Mineral,
    },
    // Collection drops. Awaiting Nate's numbers; no recipe or drop source yet.
    MaterialDef {
        key: "orvale:honeycomb",
        name: "Honeycomb",
        family: Family::Honey,
    },
    MaterialDef {
        key: "orvale:pearl",
        name: "Pearl",
        family: Family::Pearl,
    },
    MaterialDef {
        key: "orvale:wool",
        name: "Wool",
        family: Family::Wool,
    },
    // The sixteen dyes (`dyes`): pressed from flowers, mixed from each other, and dropped into the grid with white wool.
    MaterialDef {
        key: "orvale:white_dye",
        name: "White Dye",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:light_gray_dye",
        name: "Light Gray Dye",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:gray_dye",
        name: "Gray Dye",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:black_dye",
        name: "Black Dye",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:brown_dye",
        name: "Brown Dye",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:red_dye",
        name: "Red Dye",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:orange_dye",
        name: "Orange Dye",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:yellow_dye",
        name: "Yellow Dye",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:lime_dye",
        name: "Lime Dye",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:green_dye",
        name: "Green Dye",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:cyan_dye",
        name: "Cyan Dye",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:light_blue_dye",
        name: "Light Blue Dye",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:blue_dye",
        name: "Blue Dye",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:purple_dye",
        name: "Purple Dye",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:magenta_dye",
        name: "Magenta Dye",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:pink_dye",
        name: "Pink Dye",
        family: Family::Wool,
    },
    // Cloth (13 Dec): woven from wool or patched from tattered cloth; banners are made of it.
    MaterialDef {
        key: "orvale:cloth",
        name: "Cloth",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:apple",
        name: "Apple",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:pear",
        name: "Pear",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:cherry",
        name: "Cherry",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:hide",
        name: "Hide",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:antler",
        name: "Antler",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:rotting_flesh",
        name: "Rotting Flesh",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:tattered_cloth",
        name: "Tattered Cloth",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:bone",
        name: "Bone",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:feather",
        name: "Feather",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:flint",
        name: "Flint",
        family: Family::Mineral,
    },
    MaterialDef {
        key: "orvale:sheep_spawn_egg",
        name: "Sheep Spawn Egg",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:zombie_spawn_egg",
        name: "Zombie Spawn Egg",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:skeleton_spawn_egg",
        name: "Skeleton Spawn Egg",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:hare_spawn_egg",
        name: "Hare Spawn Egg",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:deer_spawn_egg",
        name: "Deer Spawn Egg",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:fox_spawn_egg",
        name: "Fox Spawn Egg",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:chicken_spawn_egg",
        name: "Chicken Spawn Egg",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:pig_spawn_egg",
        name: "Pig Spawn Egg",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:fox_tail",
        name: "Fox Tail",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:white_tipped_arrow",
        name: "White Tipped Arrow",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:light_gray_tipped_arrow",
        name: "Light Gray Tipped Arrow",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:gray_tipped_arrow",
        name: "Gray Tipped Arrow",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:black_tipped_arrow",
        name: "Black Tipped Arrow",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:brown_tipped_arrow",
        name: "Brown Tipped Arrow",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:red_tipped_arrow",
        name: "Red Tipped Arrow",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:orange_tipped_arrow",
        name: "Orange Tipped Arrow",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:yellow_tipped_arrow",
        name: "Yellow Tipped Arrow",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:lime_tipped_arrow",
        name: "Lime Tipped Arrow",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:green_tipped_arrow",
        name: "Green Tipped Arrow",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:cyan_tipped_arrow",
        name: "Cyan Tipped Arrow",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:light_blue_tipped_arrow",
        name: "Light Blue Tipped Arrow",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:blue_tipped_arrow",
        name: "Blue Tipped Arrow",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:purple_tipped_arrow",
        name: "Purple Tipped Arrow",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:magenta_tipped_arrow",
        name: "Magenta Tipped Arrow",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:pink_tipped_arrow",
        name: "Pink Tipped Arrow",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:leather",
        name: "Leather",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:paper",
        name: "Paper",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:bone_meal",
        name: "Bone Meal",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:raw_venison",
        name: "Raw Venison",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:cooked_venison",
        name: "Cooked Venison",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:raw_rabbit",
        name: "Raw Rabbit",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:cooked_rabbit",
        name: "Cooked Rabbit",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:raw_chicken",
        name: "Raw Chicken",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:cooked_chicken",
        name: "Cooked Chicken",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:raw_mutton",
        name: "Raw Mutton",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:cooked_mutton",
        name: "Cooked Mutton",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:raw_pork",
        name: "Raw Pork",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:cooked_pork",
        name: "Cooked Pork",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:egg",
        name: "Egg",
        family: Family::Wool,
    },
    MaterialDef {
        key: "orvale:fishing_rod",
        name: "Fishing Rod",
        family: Family::Oak,
    },
    MaterialDef {
        key: "orvale:raw_carp",
        name: "Raw Meadow Carp",
        family: Family::Pearl,
    },
    MaterialDef {
        key: "orvale:cooked_carp",
        name: "Cooked Carp",
        family: Family::Pearl,
    },
    MaterialDef {
        key: "orvale:raw_perch",
        name: "Raw Amber Perch",
        family: Family::Pearl,
    },
    MaterialDef {
        key: "orvale:cooked_perch",
        name: "Cooked Perch",
        family: Family::Pearl,
    },
    MaterialDef {
        key: "orvale:raw_trout",
        name: "Raw Brook Trout",
        family: Family::Pearl,
    },
    MaterialDef {
        key: "orvale:cooked_trout",
        name: "Cooked Trout",
        family: Family::Pearl,
    },
    MaterialDef {
        key: "orvale:raw_char",
        name: "Raw Frost Char",
        family: Family::Pearl,
    },
    MaterialDef {
        key: "orvale:cooked_char",
        name: "Cooked Char",
        family: Family::Pearl,
    },
    MaterialDef {
        key: "orvale:raw_catfish",
        name: "Raw Dune Catfish",
        family: Family::Pearl,
    },
    MaterialDef {
        key: "orvale:cooked_catfish",
        name: "Cooked Catfish",
        family: Family::Pearl,
    },
    MaterialDef {
        key: "orvale:raw_pike",
        name: "Raw Reed Pike",
        family: Family::Pearl,
    },
    MaterialDef {
        key: "orvale:cooked_pike",
        name: "Cooked Pike",
        family: Family::Pearl,
    },
    MaterialDef {
        key: "orvale:raw_cod",
        name: "Raw Dusk Cod",
        family: Family::Pearl,
    },
    MaterialDef {
        key: "orvale:cooked_cod",
        name: "Cooked Cod",
        family: Family::Pearl,
    },
    MaterialDef {
        key: "orvale:raw_bream",
        name: "Raw Sunset Bream",
        family: Family::Pearl,
    },
    MaterialDef {
        key: "orvale:cooked_bream",
        name: "Cooked Bream",
        family: Family::Pearl,
    },
    MaterialDef {
        key: "orvale:ember",
        name: "Ember",
        family: Family::Elements,
    },
];

/// Starter stats: the Oak chain's Grain and Knot, one Iron stat, and two Gems. The design doc lists 50.
/// A stat with no effects, or with `TrainedBy::Pending`, is data only until its trigger exists.
pub const STATS: &[StatDef] = &[
    StatDef {
        key: "grain",
        name: "Grain",
        family: Family::Oak,
        trained_by: TrainedBy::Press(Action::Chop),
        text: "+1% chop power per level. The base that other chop bonuses multiply.",
        effects: &[Effect::ScalePerLevel {
            target: Target::Power(Action::Chop),
            per_level: 0.01,
            cap: None,
        }],
    },
    StatDef {
        key: "knot",
        name: "Knot",
        family: Family::Oak,
        trained_by: TrainedBy::Press(Action::Chop),
        text: "+1% chance per level that a Good press becomes Perfect.",
        effects: &[Effect::ScalePerLevel {
            target: Target::PerfectChance,
            per_level: 0.01,
            cap: None,
        }],
    },
    StatDef {
        key: "hardness",
        name: "Hardness",
        family: Family::Iron,
        trained_by: TrainedBy::Press(Action::Mine),
        text: "+1% mining power per level.",
        effects: &[Effect::ScalePerLevel {
            target: Target::Power(Action::Mine),
            per_level: 0.01,
            cap: None,
        }],
    },
    StatDef {
        key: "padding",
        name: "Padding",
        family: Family::Wool,
        trained_by: TrainedBy::Pending("being hurt"),
        text: "Adds Chill buffer per level. Chill is not built yet, so only gear levels count.",
        effects: &[],
    },
    StatDef {
        key: "ruby",
        name: "Ruby",
        family: Family::Gems,
        trained_by: TrainedBy::AnyPress,
        text: "Perfect presses yield 2% more per level, on top of their double.",
        effects: &[Effect::ScalePerLevel {
            target: Target::PerfectYield,
            per_level: 0.02,
            cap: None,
        }],
    },
    StatDef {
        key: "sapphire",
        name: "Sapphire",
        family: Family::Gems,
        trained_by: TrainedBy::AnyPress,
        text: "+0.5% XP to every stat per level, capped at +25%.",
        effects: &[Effect::ScalePerLevel {
            target: Target::XpAll,
            per_level: 0.005,
            cap: Some(0.25),
        }],
    },
];

/// A break tool: a pickaxe, axe, shovel or hoe of a class and a tier (1 wood, 2 stone, 3 iron, 4 to 8 the alloys). Its power is zero:
/// a break tool's strength is its tier (`breaking::SPEED_PER_TIER`), not a press power.
const fn breaker(
    key: &'static str,
    name: &'static str,
    class: Tool,
    tier: u8,
    recipe: &'static [Cost],
) -> ItemDef {
    ItemDef {
        key,
        name,
        layer: Layer::Break(class),
        tier,
        power: 0.0,
        recipe,
        // Break tools roll attribute prefixes (Tool category). Their reforge cost is empty: see the Nate question in the PR.
        reforge_cost: &[],
        effects: &[],
    }
}

/// A sword of a tier, 1 to 8: a Fight tool. Its power climbs three a tier from 4 (placeholder numbers until Nate
/// sets them; combat is not built yet). Its recipe is its tier's material, as for the pickaxe of that tier.
const fn sword(
    key: &'static str,
    name: &'static str,
    tier: u8,
    recipe: &'static [Cost],
) -> ItemDef {
    weapon(super::weapons::Kind::Sword, key, name, tier, recipe)
}

/// A fighting weapon of a line (`gameplay/weapons.rs`): the same layer as a sword, with the line's own power.
const fn weapon(
    kind: super::weapons::Kind,
    key: &'static str,
    name: &'static str,
    tier: u8,
    recipe: &'static [Cost],
) -> ItemDef {
    ItemDef {
        key,
        name,
        layer: Layer::Tool(Action::Fight),
        tier,
        power: super::weapons::power(kind, tier),
        recipe,
        reforge_cost: &[],
        effects: &[],
    }
}

/// A bow item from its row in `crate::bow::BOWS`: the table owns the numbers, this only files it with the gear.
pub const fn bow_item(def: &'static crate::bow::BowDef) -> ItemDef {
    ItemDef {
        key: def.key,
        name: def.name,
        layer: Layer::Bow,
        tier: def.tier,
        power: 0.0,
        recipe: def.recipe,
        reforge_cost: &[],
        effects: &[],
    }
}

/// Items: tools (one per action), armour and accessories, and the break tools.
pub const ITEMS: &[ItemDef] = &[
    bow_item(&crate::bow::OAK_BOW),
    ItemDef {
        key: "orvale:oak_axe",
        name: "Oak Axe",
        layer: Layer::Tool(Action::Chop),
        tier: 1,
        power: 4.0,
        recipe: &[("orvale:oak_log", 8), ("orvale:sap", 2)],
        reforge_cost: &[("orvale:gem_dust", 1), ("orvale:oak_log", 3)],
        effects: &[],
    },
    ItemDef {
        key: "orvale:hearth_cloak",
        name: "Hearth Cloak",
        layer: Layer::Accessory(Trinket::Cloak),
        tier: 1,
        power: 0.0,
        recipe: &[("orvale:oak_log", 4), ("orvale:sap", 4)],
        reforge_cost: &[("orvale:gem_dust", 1), ("orvale:sap", 3)],
        // The design gives +4% Warmth; Warmth is not built, so the cloak adds two Padding levels for now.
        effects: &[Effect::StatLevels {
            stat: "padding",
            levels: 2,
        }],
    },
    // Break tools, tiers 1 to 3. Recipes are placeholders from existing materials until the crafting rows land.
    // The eight swords (7 Dec 2026), one per tier, in the item forge's style.
    sword(
        "orvale:wood_sword",
        "Wood Sword",
        1,
        &[("orvale:stick", 2), ("orvale:sap", 1)],
    ),
    sword(
        "orvale:stone_sword",
        "Stone Sword",
        2,
        &[("orvale:stick", 1), ("orvale:sap", 1), ("cobble", 2)],
    ),
    sword(
        "orvale:iron_sword",
        "Iron Sword",
        3,
        &[
            ("orvale:stick", 1),
            ("orvale:sap", 1),
            ("orvale:iron_bars", 2),
        ],
    ),
    sword(
        "orvale:sunbrass_sword",
        "Sunbrass Sword",
        4,
        &[
            ("orvale:sunbrass_ingot", 2),
            ("orvale:stick", 1),
            ("orvale:sap", 1),
        ],
    ),
    sword(
        "orvale:azure_sword",
        "Azure Sword",
        5,
        &[
            ("orvale:azure_steel_ingot", 2),
            ("orvale:stick", 1),
            ("orvale:sap", 1),
        ],
    ),
    sword(
        "orvale:glow_steel_sword",
        "Glow Steel Sword",
        6,
        &[
            ("orvale:glow_steel_ingot", 2),
            ("orvale:stick", 1),
            ("orvale:sap", 1),
        ],
    ),
    sword(
        "orvale:rime_sword",
        "Rime Sword",
        7,
        &[
            ("orvale:rime_diamond_ingot", 2),
            ("orvale:stick", 1),
            ("orvale:sap", 1),
        ],
    ),
    sword(
        "orvale:verdant_sword",
        "Verdant Sword",
        8,
        &[
            ("orvale:verdant_ingot", 2),
            ("orvale:stick", 1),
            ("orvale:sap", 1),
        ],
    ),
    // Weapon lines beside the sword: spears (long), four tiers.
    weapon(
        super::weapons::Kind::Spear,
        "orvale:hunters_spear",
        "Hunter's Spear",
        1,
        &[("orvale:stick", 3), ("orvale:antler", 1)],
    ),
    weapon(
        super::weapons::Kind::Spear,
        "orvale:iron_spear",
        "Iron Spear",
        3,
        &[("orvale:iron_bars", 2), ("orvale:stick", 2)],
    ),
    weapon(
        super::weapons::Kind::Spear,
        "orvale:azure_spear",
        "Azure Spear",
        5,
        &[("orvale:azure_steel_ingot", 2), ("orvale:stick", 2)],
    ),
    weapon(
        super::weapons::Kind::Spear,
        "orvale:rime_spear",
        "Rime Spear",
        7,
        &[("orvale:rime_diamond_ingot", 2), ("orvale:stick", 2)],
    ),
    breaker(
        "orvale:wood_pickaxe",
        "Wood Pickaxe",
        Tool::Pick,
        1,
        &[(ANY_LOG, 3), ("orvale:sap", 2)],
    ),
    breaker(
        "orvale:stone_pickaxe",
        "Stone Pickaxe",
        Tool::Pick,
        2,
        &[("orvale:oak_log", 2), ("orvale:sap", 2), ("cobble", 3)],
    ),
    breaker(
        "orvale:sunbrass_pickaxe",
        "Sunbrass Pickaxe",
        Tool::Pick,
        4,
        &[
            ("orvale:sunbrass_ingot", 3),
            ("orvale:oak_log", 2),
            ("orvale:sap", 2),
        ],
    ),
    breaker(
        "orvale:azure_pickaxe",
        "Azure Pickaxe",
        Tool::Pick,
        5,
        &[
            ("orvale:azure_steel_ingot", 3),
            ("orvale:oak_log", 2),
            ("orvale:sap", 2),
        ],
    ),
    breaker(
        "orvale:glow_steel_pickaxe",
        "Glow Steel Pickaxe",
        Tool::Pick,
        6,
        &[
            ("orvale:glow_steel_ingot", 3),
            ("orvale:oak_log", 2),
            ("orvale:sap", 2),
        ],
    ),
    breaker(
        "orvale:rime_pickaxe",
        "Rime Pickaxe",
        Tool::Pick,
        7,
        &[
            ("orvale:rime_diamond_ingot", 3),
            ("orvale:oak_log", 2),
            ("orvale:sap", 2),
        ],
    ),
    breaker(
        "orvale:verdant_pickaxe",
        "Verdant Pickaxe",
        Tool::Pick,
        8,
        &[
            ("orvale:verdant_ingot", 3),
            ("orvale:oak_log", 2),
            ("orvale:sap", 2),
        ],
    ),
    breaker(
        "orvale:iron_pickaxe",
        "Iron Pickaxe",
        Tool::Pick,
        3,
        &[
            ("orvale:oak_log", 2),
            ("orvale:sap", 2),
            ("orvale:iron_bars", 3),
        ],
    ),
    breaker(
        "orvale:wood_axe",
        "Wood Axe",
        Tool::Axe,
        1,
        &[(ANY_LOG, 4), ("orvale:sap", 1)],
    ),
    breaker(
        "orvale:stone_axe",
        "Stone Axe",
        Tool::Axe,
        2,
        &[("orvale:oak_log", 2), ("orvale:sap", 1), ("cobble", 3)],
    ),
    breaker(
        "orvale:iron_axe",
        "Iron Axe",
        Tool::Axe,
        3,
        &[
            ("orvale:oak_log", 2),
            ("orvale:sap", 1),
            ("orvale:iron_bars", 3),
        ],
    ),
    breaker(
        "orvale:sunbrass_axe",
        "Sunbrass Axe",
        Tool::Axe,
        4,
        &[
            ("orvale:sunbrass_ingot", 3),
            ("orvale:oak_log", 2),
            ("orvale:sap", 1),
        ],
    ),
    breaker(
        "orvale:azure_axe",
        "Azure Axe",
        Tool::Axe,
        5,
        &[
            ("orvale:azure_steel_ingot", 3),
            ("orvale:oak_log", 2),
            ("orvale:sap", 1),
        ],
    ),
    breaker(
        "orvale:glow_steel_axe",
        "Glow Steel Axe",
        Tool::Axe,
        6,
        &[
            ("orvale:glow_steel_ingot", 3),
            ("orvale:oak_log", 2),
            ("orvale:sap", 1),
        ],
    ),
    breaker(
        "orvale:rime_axe",
        "Rime Axe",
        Tool::Axe,
        7,
        &[
            ("orvale:rime_diamond_ingot", 3),
            ("orvale:oak_log", 2),
            ("orvale:sap", 1),
        ],
    ),
    breaker(
        "orvale:verdant_axe",
        "Verdant Axe",
        Tool::Axe,
        8,
        &[
            ("orvale:verdant_ingot", 3),
            ("orvale:oak_log", 2),
            ("orvale:sap", 1),
        ],
    ),
    breaker(
        "orvale:wood_shovel",
        "Wood Shovel",
        Tool::Shovel,
        1,
        &[(ANY_LOG, 2), ("orvale:sap", 1)],
    ),
    breaker(
        "orvale:stone_shovel",
        "Stone Shovel",
        Tool::Shovel,
        2,
        &[("orvale:oak_log", 1), ("orvale:sap", 1), ("cobble", 2)],
    ),
    breaker(
        "orvale:iron_shovel",
        "Iron Shovel",
        Tool::Shovel,
        3,
        &[
            ("orvale:oak_log", 1),
            ("orvale:sap", 1),
            ("orvale:iron_bars", 2),
        ],
    ),
    breaker(
        "orvale:sunbrass_shovel",
        "Sunbrass Shovel",
        Tool::Shovel,
        4,
        &[
            ("orvale:sunbrass_ingot", 2),
            ("orvale:oak_log", 1),
            ("orvale:sap", 1),
        ],
    ),
    breaker(
        "orvale:azure_shovel",
        "Azure Shovel",
        Tool::Shovel,
        5,
        &[
            ("orvale:azure_steel_ingot", 2),
            ("orvale:oak_log", 1),
            ("orvale:sap", 1),
        ],
    ),
    breaker(
        "orvale:glow_steel_shovel",
        "Glow Steel Shovel",
        Tool::Shovel,
        6,
        &[
            ("orvale:glow_steel_ingot", 2),
            ("orvale:oak_log", 1),
            ("orvale:sap", 1),
        ],
    ),
    breaker(
        "orvale:rime_shovel",
        "Rime Shovel",
        Tool::Shovel,
        7,
        &[
            ("orvale:rime_diamond_ingot", 2),
            ("orvale:oak_log", 1),
            ("orvale:sap", 1),
        ],
    ),
    breaker(
        "orvale:verdant_shovel",
        "Verdant Shovel",
        Tool::Shovel,
        8,
        &[
            ("orvale:verdant_ingot", 2),
            ("orvale:oak_log", 1),
            ("orvale:sap", 1),
        ],
    ),
    breaker(
        "orvale:wood_hoe",
        "Wood Hoe",
        Tool::Hoe,
        1,
        &[("orvale:stick", 3), ("orvale:sap", 2)],
    ),
    breaker(
        "orvale:stone_hoe",
        "Stone Hoe",
        Tool::Hoe,
        2,
        &[("orvale:stick", 2), ("orvale:sap", 2), ("cobble", 3)],
    ),
    breaker(
        "orvale:iron_hoe",
        "Iron Hoe",
        Tool::Hoe,
        3,
        &[
            ("orvale:stick", 2),
            ("orvale:sap", 2),
            ("orvale:iron_bars", 3),
        ],
    ),
    breaker(
        "orvale:sunbrass_hoe",
        "Sunbrass Hoe",
        Tool::Hoe,
        4,
        &[
            ("orvale:sunbrass_ingot", 3),
            ("orvale:stick", 2),
            ("orvale:sap", 2),
        ],
    ),
    breaker(
        "orvale:azure_hoe",
        "Azure Hoe",
        Tool::Hoe,
        5,
        &[
            ("orvale:azure_steel_ingot", 3),
            ("orvale:stick", 2),
            ("orvale:sap", 2),
        ],
    ),
    breaker(
        "orvale:glow_steel_hoe",
        "Glow Steel Hoe",
        Tool::Hoe,
        6,
        &[
            ("orvale:glow_steel_ingot", 3),
            ("orvale:stick", 2),
            ("orvale:sap", 2),
        ],
    ),
    breaker(
        "orvale:rime_hoe",
        "Rime Hoe",
        Tool::Hoe,
        7,
        &[
            ("orvale:rime_diamond_ingot", 3),
            ("orvale:stick", 2),
            ("orvale:sap", 2),
        ],
    ),
    breaker(
        "orvale:verdant_hoe",
        "Verdant Hoe",
        Tool::Hoe,
        8,
        &[
            ("orvale:verdant_ingot", 3),
            ("orvale:stick", 2),
            ("orvale:sap", 2),
        ],
    ),
    ItemDef {
        key: "orvale:seedling_charm",
        name: "Seedling Charm",
        layer: Layer::Talisman,
        tier: 1,
        power: 0.0,
        recipe: &[("orvale:oak_log", 2), ("orvale:gem_dust", 1)],
        reforge_cost: &[("orvale:gem_dust", 1), ("orvale:oak_log", 3)],
        effects: &[Effect::EveryNthPress {
            action: Action::Chop,
            n: 10,
            drop: "oak_sapling",
        }],
    },
    // Ore chain armour sets, tiers 2 to 8 (docs/plans/ore-progression.md). Each piece carries no stats of its own:
    // the set's two-piece bonus lives in `gameplay/sets.rs`.
    ItemDef {
        key: "orvale:slate_helmet",
        name: "Slate Helmet",
        layer: Layer::Armour(Armour::Helmet),
        tier: 2,
        power: 0.0,
        recipe: &[("cobble", 5)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:slate_chestplate",
        name: "Slate Chestplate",
        layer: Layer::Armour(Armour::Chestplate),
        tier: 2,
        power: 0.0,
        recipe: &[("cobble", 8)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:slate_leggings",
        name: "Slate Leggings",
        layer: Layer::Armour(Armour::Leggings),
        tier: 2,
        power: 0.0,
        recipe: &[("cobble", 7)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:slate_boots",
        name: "Slate Boots",
        layer: Layer::Armour(Armour::Boots),
        tier: 2,
        power: 0.0,
        recipe: &[("cobble", 4)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:forgeplate_helmet",
        name: "Forgeplate Helmet",
        layer: Layer::Armour(Armour::Helmet),
        tier: 3,
        power: 0.0,
        recipe: &[("orvale:iron_bars", 5)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:forgeplate_chestplate",
        name: "Forgeplate Chestplate",
        layer: Layer::Armour(Armour::Chestplate),
        tier: 3,
        power: 0.0,
        recipe: &[("orvale:iron_bars", 8)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:forgeplate_leggings",
        name: "Forgeplate Leggings",
        layer: Layer::Armour(Armour::Leggings),
        tier: 3,
        power: 0.0,
        recipe: &[("orvale:iron_bars", 7)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:forgeplate_boots",
        name: "Forgeplate Boots",
        layer: Layer::Armour(Armour::Boots),
        tier: 3,
        power: 0.0,
        recipe: &[("orvale:iron_bars", 4)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:sunbrass_helmet",
        name: "Sunbrass Helmet",
        layer: Layer::Armour(Armour::Helmet),
        tier: 4,
        power: 0.0,
        recipe: &[("orvale:sunbrass_ingot", 5)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:sunbrass_chestplate",
        name: "Sunbrass Chestplate",
        layer: Layer::Armour(Armour::Chestplate),
        tier: 4,
        power: 0.0,
        recipe: &[("orvale:sunbrass_ingot", 8)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:sunbrass_leggings",
        name: "Sunbrass Leggings",
        layer: Layer::Armour(Armour::Leggings),
        tier: 4,
        power: 0.0,
        recipe: &[("orvale:sunbrass_ingot", 7)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:sunbrass_boots",
        name: "Sunbrass Boots",
        layer: Layer::Armour(Armour::Boots),
        tier: 4,
        power: 0.0,
        recipe: &[("orvale:sunbrass_ingot", 4)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:azure_helmet",
        name: "Azure Helmet",
        layer: Layer::Armour(Armour::Helmet),
        tier: 5,
        power: 0.0,
        recipe: &[("orvale:azure_steel_ingot", 5)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:azure_chestplate",
        name: "Azure Chestplate",
        layer: Layer::Armour(Armour::Chestplate),
        tier: 5,
        power: 0.0,
        recipe: &[("orvale:azure_steel_ingot", 8)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:azure_leggings",
        name: "Azure Leggings",
        layer: Layer::Armour(Armour::Leggings),
        tier: 5,
        power: 0.0,
        recipe: &[("orvale:azure_steel_ingot", 7)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:azure_boots",
        name: "Azure Boots",
        layer: Layer::Armour(Armour::Boots),
        tier: 5,
        power: 0.0,
        recipe: &[("orvale:azure_steel_ingot", 4)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:glow_steel_helmet",
        name: "Glow Steel Helmet",
        layer: Layer::Armour(Armour::Helmet),
        tier: 6,
        power: 0.0,
        recipe: &[("orvale:glow_steel_ingot", 5)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:glow_steel_chestplate",
        name: "Glow Steel Chestplate",
        layer: Layer::Armour(Armour::Chestplate),
        tier: 6,
        power: 0.0,
        recipe: &[("orvale:glow_steel_ingot", 8)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:glow_steel_leggings",
        name: "Glow Steel Leggings",
        layer: Layer::Armour(Armour::Leggings),
        tier: 6,
        power: 0.0,
        recipe: &[("orvale:glow_steel_ingot", 7)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:glow_steel_boots",
        name: "Glow Steel Boots",
        layer: Layer::Armour(Armour::Boots),
        tier: 6,
        power: 0.0,
        recipe: &[("orvale:glow_steel_ingot", 4)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:rime_helmet",
        name: "Rime Helmet",
        layer: Layer::Armour(Armour::Helmet),
        tier: 7,
        power: 0.0,
        recipe: &[("orvale:rime_diamond_ingot", 5)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:rime_chestplate",
        name: "Rime Chestplate",
        layer: Layer::Armour(Armour::Chestplate),
        tier: 7,
        power: 0.0,
        recipe: &[("orvale:rime_diamond_ingot", 8)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:rime_leggings",
        name: "Rime Leggings",
        layer: Layer::Armour(Armour::Leggings),
        tier: 7,
        power: 0.0,
        recipe: &[("orvale:rime_diamond_ingot", 7)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:rime_boots",
        name: "Rime Boots",
        layer: Layer::Armour(Armour::Boots),
        tier: 7,
        power: 0.0,
        recipe: &[("orvale:rime_diamond_ingot", 4)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:verdant_helmet",
        name: "Verdant Helmet",
        layer: Layer::Armour(Armour::Helmet),
        tier: 8,
        power: 0.0,
        recipe: &[("orvale:verdant_ingot", 5)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:verdant_chestplate",
        name: "Verdant Chestplate",
        layer: Layer::Armour(Armour::Chestplate),
        tier: 8,
        power: 0.0,
        recipe: &[("orvale:verdant_ingot", 8)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:verdant_leggings",
        name: "Verdant Leggings",
        layer: Layer::Armour(Armour::Leggings),
        tier: 8,
        power: 0.0,
        recipe: &[("orvale:verdant_ingot", 7)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:verdant_boots",
        name: "Verdant Boots",
        layer: Layer::Armour(Armour::Boots),
        tier: 8,
        power: 0.0,
        recipe: &[("orvale:verdant_ingot", 4)],
        reforge_cost: &[],
        effects: &[],
    },
    // Leather: tier 1, sewn from the hide of hares and deer.
    ItemDef {
        key: "orvale:leather_helmet",
        name: "Leather Helmet",
        layer: Layer::Armour(Armour::Helmet),
        tier: 1,
        power: 0.0,
        recipe: &[("orvale:hide", 3)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:leather_chestplate",
        name: "Leather Chestplate",
        layer: Layer::Armour(Armour::Chestplate),
        tier: 1,
        power: 0.0,
        recipe: &[("orvale:hide", 5)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:leather_leggings",
        name: "Leather Leggings",
        layer: Layer::Armour(Armour::Leggings),
        tier: 1,
        power: 0.0,
        recipe: &[("orvale:hide", 4)],
        reforge_cost: &[],
        effects: &[],
    },
    ItemDef {
        key: "orvale:leather_boots",
        name: "Leather Boots",
        layer: Layer::Armour(Armour::Boots),
        tier: 1,
        power: 0.0,
        recipe: &[("orvale:hide", 2)],
        reforge_cost: &[],
        effects: &[],
    },
    // Wood armour, the first set: logs bound with sap. Its stats are by set tier in `stats.rs`.
    armour(
        "orvale:wood_helmet",
        "Wood Helmet",
        Armour::Helmet,
        &[(ANY_LOG, 5), ("orvale:sap", 2)],
    ),
    armour(
        "orvale:wood_chestplate",
        "Wood Chestplate",
        Armour::Chestplate,
        &[(ANY_LOG, 9), ("orvale:sap", 3)],
    ),
    armour(
        "orvale:wood_leggings",
        "Wood Leggings",
        Armour::Leggings,
        &[(ANY_LOG, 7), ("orvale:sap", 3)],
    ),
    armour(
        "orvale:wood_boots",
        "Wood Boots",
        Armour::Boots,
        &[(ANY_LOG, 4), ("orvale:sap", 2)],
    ),
    // Equipment: three tiers per slot (stats and lore in `gameplay/equipment.rs`). The Hearth Cloak above is the
    // first cloak.
    trinket(
        "orvale:bead_necklace",
        "Bead Necklace",
        Trinket::Necklace,
        1,
        &[("orvale:stick", 2), ("orvale:sap", 2)],
    ),
    trinket(
        "orvale:amber_pendant",
        "Amber Pendant",
        Trinket::Necklace,
        2,
        &[("orvale:sap", 12), ("orvale:gold_ingot", 1)],
    ),
    trinket(
        "orvale:hearthstone_amulet",
        "Hearthstone Amulet",
        Trinket::Necklace,
        3,
        &[
            ("orvale:gold_ingot", 3),
            ("orvale:gem_dust", 6),
            ("orvale:coal", 8),
        ],
    ),
    trinket(
        "orvale:wayfarer_cloak",
        "Wayfarer Cloak",
        Trinket::Cloak,
        2,
        &[
            ("orvale:wheat", 10),
            ("orvale:sap", 6),
            ("orvale:iron_ingot", 1),
        ],
    ),
    trinket(
        "orvale:dusk_mantle",
        "Dusk Mantle",
        Trinket::Cloak,
        3,
        &[
            ("orvale:wheat", 20),
            ("orvale:lapis_lazuli", 6),
            ("orvale:gold_ingot", 2),
        ],
    ),
    trinket(
        "orvale:twine_belt",
        "Twine Belt",
        Trinket::Belt,
        1,
        &[("orvale:wheat", 6), ("orvale:sap", 1)],
    ),
    trinket(
        "orvale:brass_buckle_belt",
        "Brass Buckle Belt",
        Trinket::Belt,
        2,
        &[("orvale:oak_log", 4), ("orvale:sunbrass_ingot", 1)],
    ),
    trinket(
        "orvale:ironbound_girdle",
        "Ironbound Girdle",
        Trinket::Belt,
        3,
        &[
            ("orvale:iron_ingot", 6),
            ("orvale:oak_log", 4),
            ("orvale:gem_dust", 3),
        ],
    ),
    trinket(
        "orvale:bark_gloves",
        "Bark Gloves",
        Trinket::Gloves,
        1,
        &[("orvale:oak_log", 3), ("orvale:sap", 2)],
    ),
    trinket(
        "orvale:delver_gloves",
        "Delver Gloves",
        Trinket::Gloves,
        2,
        &[("orvale:iron_ingot", 3), ("orvale:sap", 4)],
    ),
    trinket(
        "orvale:ember_gauntlets",
        "Ember Gauntlets",
        Trinket::Gloves,
        3,
        &[
            ("orvale:iron_ingot", 8),
            ("orvale:coal", 12),
            ("orvale:gem_dust", 4),
        ],
    ),
    // Talismans (`gameplay/talisman.rs` holds their family, rarity, stats and model). The tier is the rank.
    talisman(
        "orvale:ember_shard",
        "Ember Shard",
        1,
        &[("orvale:coal", 6), ("orvale:gem_dust", 1)],
    ),
    talisman(
        "orvale:hearth_lantern",
        "Hearth Lantern",
        2,
        &[
            ("orvale:coal", 5),
            ("orvale:gem_dust", 2),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:undying_hearth",
        "Undying Hearth",
        3,
        &[
            ("orvale:coal", 8),
            ("orvale:gem_dust", 4),
            ("orvale:glow_steel_ingot", 1),
        ],
    ),
    // The Hearth Mark: no recipe, Hearth Level hands it over.
    talisman("orvale:hearth_mark_1", "Faded Hearth Mark", 1, &[]),
    talisman("orvale:hearth_mark_2", "Lit Hearth Mark", 2, &[]),
    talisman("orvale:hearth_mark_3", "Kindled Hearth Mark", 3, &[]),
    talisman("orvale:hearth_mark_4", "Blazing Hearth Mark", 4, &[]),
    talisman("orvale:hearth_mark_5", "Radiant Hearth Mark", 5, &[]),
    talisman(
        "orvale:pebble_cairn",
        "Pebble Cairn",
        1,
        &[("pebble", 3), ("cobble", 3)],
    ),
    talisman(
        "orvale:cairn_totem",
        "Cairn Totem",
        2,
        &[
            ("mossy_cobble", 5),
            ("orvale:gem_dust", 2),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:ward_cairn",
        "Ward Cairn",
        3,
        &[
            ("mossy_cobble", 8),
            ("orvale:gem_dust", 4),
            ("orvale:glow_steel_ingot", 1),
        ],
    ),
    talisman(
        "orvale:wolf_fang",
        "Wolf Fang",
        1,
        &[("orvale:antler", 3), ("orvale:gem_dust", 1)],
    ),
    talisman(
        "orvale:fang_necklace",
        "Fang Necklace",
        2,
        &[
            ("orvale:antler", 5),
            ("orvale:gem_dust", 2),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:moon_fang",
        "Moon Fang",
        3,
        &[
            ("orvale:antler", 8),
            ("orvale:gem_dust", 4),
            ("orvale:glow_steel_ingot", 1),
        ],
    ),
    talisman(
        "orvale:stag_charm",
        "Stag Charm",
        1,
        &[
            ("orvale:antler", 3),
            ("orvale:hide", 1),
            ("orvale:gem_dust", 1),
        ],
    ),
    talisman(
        "orvale:fox_tail_charm",
        "Fox Tail Charm",
        1,
        &[
            ("orvale:fox_tail", 1),
            ("orvale:hide", 1),
            ("orvale:gem_dust", 1),
        ],
    ),
    talisman(
        "orvale:cracked_geode",
        "Cracked Geode",
        1,
        &[("orvale:lapis_lazuli", 4), ("orvale:gem_dust", 2)],
    ),
    talisman(
        "orvale:banded_geode",
        "Banded Geode",
        2,
        &[
            ("orvale:lapis_lazuli", 5),
            ("orvale:gem_dust", 2),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:heart_geode",
        "Heart Geode",
        3,
        &[
            ("orvale:lapis_lazuli", 8),
            ("orvale:gem_dust", 4),
            ("orvale:glow_steel_ingot", 1),
        ],
    ),
    talisman(
        "orvale:copper_pick_charm",
        "Copper Pick Charm",
        1,
        &[("orvale:iron_ingot", 2), ("orvale:stick", 1)],
    ),
    talisman(
        "orvale:silver_pick_charm",
        "Silver Pick Charm",
        2,
        &[
            ("orvale:iron_ingot", 5),
            ("orvale:gem_dust", 2),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:delvers_pick",
        "Delver's Pick",
        3,
        &[
            ("orvale:iron_ingot", 8),
            ("orvale:gem_dust", 4),
            ("orvale:glow_steel_ingot", 1),
        ],
    ),
    talisman(
        "orvale:acorn_charm",
        "Acorn Charm",
        1,
        &[("orvale:oak_log", 2), ("orvale:sap", 2)],
    ),
    talisman(
        "orvale:oakleaf_acorn",
        "Oakleaf Acorn",
        2,
        &[
            ("orvale:oak_log", 5),
            ("orvale:gem_dust", 2),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:elder_seed",
        "Elder Seed",
        3,
        &[
            ("orvale:oak_log", 8),
            ("orvale:gem_dust", 4),
            ("orvale:glow_steel_ingot", 1),
        ],
    ),
    talisman(
        "orvale:twine_sheaf",
        "Twine Sheaf",
        1,
        &[("orvale:wheat", 8), ("orvale:sap", 1)],
    ),
    talisman(
        "orvale:harvest_sheaf",
        "Harvest Sheaf",
        2,
        &[
            ("orvale:wheat", 5),
            ("orvale:gem_dust", 2),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:golden_sheaf",
        "Golden Sheaf",
        3,
        &[
            ("orvale:wheat", 8),
            ("orvale:gem_dust", 4),
            ("orvale:glow_steel_ingot", 1),
        ],
    ),
    talisman(
        "orvale:cork_bobber",
        "Cork Bobber",
        1,
        &[("plank", 2), ("orvale:gem_dust", 1)],
    ),
    talisman(
        "orvale:gilded_bobber",
        "Gilded Bobber",
        2,
        &[
            ("plank", 5),
            ("orvale:gem_dust", 2),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:tidal_pearl",
        "Tidal Pearl",
        1,
        &[("orvale:raw_cod", 3), ("orvale:gem_dust", 1)],
    ),
    talisman(
        "orvale:dusk_pearl",
        "Dusk Pearl",
        2,
        &[
            ("orvale:raw_cod", 5),
            ("orvale:gem_dust", 2),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:swift_feather",
        "Swift Feather",
        1,
        &[("orvale:feather", 3), ("orvale:gem_dust", 1)],
    ),
    talisman(
        "orvale:wind_plume",
        "Wind Plume",
        2,
        &[
            ("orvale:feather", 5),
            ("orvale:gem_dust", 2),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:gale_wing",
        "Gale Wing",
        3,
        &[
            ("orvale:feather", 8),
            ("orvale:gem_dust", 4),
            ("orvale:glow_steel_ingot", 1),
        ],
    ),
    talisman(
        "orvale:brass_compass",
        "Brass Compass",
        1,
        &[("orvale:iron_ingot", 2), ("orvale:gem_dust", 1)],
    ),
    talisman(
        "orvale:explorers_compass",
        "Explorer's Compass",
        2,
        &[
            ("granite", 5),
            ("orvale:gem_dust", 2),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:star_compass",
        "Star Compass",
        3,
        &[
            ("granite", 8),
            ("orvale:gem_dust", 4),
            ("orvale:glow_steel_ingot", 1),
        ],
    ),
    talisman(
        "orvale:copper_bell",
        "Copper Bell",
        1,
        &[("orvale:iron_ingot", 3), ("orvale:gem_dust", 1)],
    ),
    talisman(
        "orvale:silver_bell",
        "Silver Bell",
        2,
        &[
            ("orvale:diamond", 5),
            ("orvale:gem_dust", 2),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:dusk_bell",
        "Dusk Bell",
        3,
        &[
            ("orvale:diamond", 8),
            ("orvale:gem_dust", 4),
            ("orvale:glow_steel_ingot", 1),
        ],
    ),
    talisman(
        "orvale:bone_horn",
        "Bone Horn",
        1,
        &[
            ("orvale:antler", 2),
            ("orvale:hide", 1),
            ("orvale:gem_dust", 1),
        ],
    ),
    talisman(
        "orvale:silver_horn",
        "Silver Horn",
        2,
        &[
            ("orvale:antler", 4),
            ("orvale:hide", 2),
            ("orvale:gem_dust", 2),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:war_horn",
        "War Horn",
        3,
        &[
            ("orvale:antler", 6),
            ("orvale:hide", 3),
            ("orvale:gem_dust", 4),
            ("orvale:glow_steel_ingot", 1),
        ],
    ),
    talisman(
        "orvale:straw_skep",
        "Straw Skep",
        1,
        &[
            ("orvale:wheat", 6),
            ("orvale:stick", 2),
            ("orvale:gem_dust", 1),
        ],
    ),
    talisman(
        "orvale:honey_skep",
        "Honey Skep",
        2,
        &[
            ("orvale:wheat", 10),
            ("orvale:stick", 3),
            ("orvale:gem_dust", 2),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:golden_skep",
        "Golden Skep",
        3,
        &[
            ("orvale:wheat", 16),
            ("orvale:stick", 4),
            ("orvale:gem_dust", 4),
            ("orvale:glow_steel_ingot", 1),
        ],
    ),
    talisman(
        "orvale:pine_cone",
        "Pine Cone",
        1,
        &[("spruce_log", 3), ("orvale:gem_dust", 1)],
    ),
    talisman(
        "orvale:sugar_cone",
        "Sugar Cone",
        2,
        &[
            ("spruce_log", 5),
            ("orvale:gem_dust", 2),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:elder_cone",
        "Elder Cone",
        3,
        &[
            ("spruce_log", 8),
            ("orvale:gem_dust", 4),
            ("orvale:glow_steel_ingot", 1),
        ],
    ),
    talisman(
        "orvale:tiny_hammer",
        "Tiny Hammer",
        1,
        &[("stone", 6), ("orvale:gem_dust", 1), ("orvale:stick", 1)],
    ),
    talisman(
        "orvale:sledge_charm",
        "Sledge Charm",
        2,
        &[
            ("stone", 10),
            ("orvale:gem_dust", 2),
            ("orvale:gold_ingot", 1),
            ("orvale:stick", 1),
        ],
    ),
    talisman(
        "orvale:titans_hammer",
        "Titan's Hammer",
        3,
        &[
            ("stone", 16),
            ("orvale:gem_dust", 4),
            ("orvale:glow_steel_ingot", 1),
            ("orvale:stick", 1),
        ],
    ),
    talisman(
        "orvale:painted_lure",
        "Painted Lure",
        1,
        &[
            ("orvale:raw_perch", 3),
            ("orvale:gem_dust", 1),
            ("orvale:wool", 1),
        ],
    ),
    talisman(
        "orvale:silver_lure",
        "Silver Lure",
        2,
        &[
            ("orvale:raw_perch", 5),
            ("orvale:gem_dust", 2),
            ("orvale:gold_ingot", 1),
            ("orvale:wool", 1),
        ],
    ),
    talisman(
        "orvale:moonlit_lure",
        "Moonlit Lure",
        3,
        &[
            ("orvale:raw_perch", 8),
            ("orvale:gem_dust", 4),
            ("orvale:glow_steel_ingot", 1),
            ("orvale:wool", 1),
        ],
    ),
    talisman(
        "orvale:lucky_die",
        "Lucky Die",
        1,
        &[("calcite", 2), ("orvale:gem_dust", 1)],
    ),
    talisman(
        "orvale:gilded_die",
        "Gilded Die",
        2,
        &[
            ("calcite", 5),
            ("orvale:gem_dust", 2),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:seers_eye",
        "Seer's Eye",
        1,
        &[("orvale:emerald", 3), ("orvale:gem_dust", 1)],
    ),
    talisman(
        "orvale:starlit_eye",
        "Starlit Eye",
        2,
        &[
            ("orvale:emerald", 5),
            ("orvale:gem_dust", 2),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:sandglass",
        "Sandglass",
        1,
        &[("sand", 3), ("orvale:gem_dust", 1)],
    ),
    talisman(
        "orvale:gilded_sandglass",
        "Gilded Sandglass",
        2,
        &[
            ("sand", 5),
            ("orvale:gem_dust", 2),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:brass_spyglass",
        "Brass Spyglass",
        1,
        &[("orvale:gold_bars", 3), ("orvale:gem_dust", 1)],
    ),
    talisman(
        "orvale:gilded_spyglass",
        "Gilded Spyglass",
        2,
        &[
            ("orvale:gold_bars", 5),
            ("orvale:gem_dust", 2),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:blade_shard",
        "Blade Shard",
        1,
        &[("orvale:iron_bars", 3), ("orvale:gem_dust", 1)],
    ),
    talisman(
        "orvale:azure_shard",
        "Azure Shard",
        2,
        &[
            ("orvale:iron_bars", 5),
            ("orvale:gem_dust", 2),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:health_sigil",
        "Health Sigil",
        1,
        &[("poppy", 2), ("orvale:gem_dust", 2), ("cobble", 2)],
    ),
    talisman(
        "orvale:defense_sigil",
        "Defense Sigil",
        1,
        &[("andesite", 2), ("orvale:gem_dust", 2), ("cobble", 2)],
    ),
    talisman(
        "orvale:strength_sigil",
        "Strength Sigil",
        1,
        &[("rose", 2), ("orvale:gem_dust", 2), ("cobble", 2)],
    ),
    talisman(
        "orvale:intelligence_sigil",
        "Intelligence Sigil",
        1,
        &[("bluebell", 2), ("orvale:gem_dust", 2), ("cobble", 2)],
    ),
    talisman(
        "orvale:speed_sigil",
        "Speed Sigil",
        1,
        &[("daisy_white", 2), ("orvale:gem_dust", 2), ("cobble", 2)],
    ),
    talisman(
        "orvale:crit_chance_sigil",
        "Crit Chance Sigil",
        1,
        &[("lavender", 2), ("orvale:gem_dust", 2), ("cobble", 2)],
    ),
    talisman(
        "orvale:crit_damage_sigil",
        "Crit Damage Sigil",
        1,
        &[("foxglove", 2), ("orvale:gem_dust", 2), ("cobble", 2)],
    ),
    talisman(
        "orvale:attack_speed_sigil",
        "Attack Speed Sigil",
        1,
        &[("marigold", 2), ("orvale:gem_dust", 2), ("cobble", 2)],
    ),
    talisman(
        "orvale:mining_speed_sigil",
        "Mining Speed Sigil",
        1,
        &[("slate", 2), ("orvale:gem_dust", 2), ("cobble", 2)],
    ),
    talisman(
        "orvale:mining_fortune_sigil",
        "Mining Fortune Sigil",
        1,
        &[("diorite", 2), ("orvale:gem_dust", 2), ("cobble", 2)],
    ),
    talisman(
        "orvale:farming_fortune_sigil",
        "Farming Fortune Sigil",
        1,
        &[("sunflower", 2), ("orvale:gem_dust", 2), ("cobble", 2)],
    ),
    talisman(
        "orvale:foraging_fortune_sigil",
        "Foraging Fortune Sigil",
        1,
        &[("mushroom", 2), ("orvale:gem_dust", 2), ("cobble", 2)],
    ),
    talisman(
        "orvale:fishing_speed_sigil",
        "Fishing Speed Sigil",
        1,
        &[
            ("orvale:raw_bream", 2),
            ("orvale:gem_dust", 2),
            ("cobble", 2),
        ],
    ),
    talisman(
        "orvale:regeneration_sigil",
        "Regeneration Sigil",
        1,
        &[("clover", 2), ("orvale:gem_dust", 2), ("cobble", 2)],
    ),
    talisman(
        "orvale:combat_crest",
        "Combat Crest",
        1,
        &[
            ("orvale:hide", 4),
            ("orvale:gem_dust", 2),
            ("orvale:iron_bars", 1),
        ],
    ),
    talisman(
        "orvale:combat_crest_ii",
        "Combat Crest II",
        2,
        &[
            ("orvale:hide", 6),
            ("orvale:gem_dust", 3),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:combat_crest_iii",
        "Combat Crest III",
        3,
        &[
            ("orvale:hide", 8),
            ("orvale:gem_dust", 5),
            ("orvale:glow_steel_ingot", 1),
        ],
    ),
    talisman(
        "orvale:mining_crest",
        "Mining Crest",
        1,
        &[
            ("dark_stone", 4),
            ("orvale:gem_dust", 2),
            ("orvale:iron_bars", 1),
        ],
    ),
    talisman(
        "orvale:mining_crest_ii",
        "Mining Crest II",
        2,
        &[
            ("dark_stone", 6),
            ("orvale:gem_dust", 3),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:mining_crest_iii",
        "Mining Crest III",
        3,
        &[
            ("dark_stone", 8),
            ("orvale:gem_dust", 5),
            ("orvale:glow_steel_ingot", 1),
        ],
    ),
    talisman(
        "orvale:foraging_crest",
        "Foraging Crest",
        1,
        &[
            ("birch", 4),
            ("orvale:gem_dust", 2),
            ("orvale:iron_bars", 1),
        ],
    ),
    talisman(
        "orvale:foraging_crest_ii",
        "Foraging Crest II",
        2,
        &[
            ("birch", 6),
            ("orvale:gem_dust", 3),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:foraging_crest_iii",
        "Foraging Crest III",
        3,
        &[
            ("birch", 8),
            ("orvale:gem_dust", 5),
            ("orvale:glow_steel_ingot", 1),
        ],
    ),
    talisman(
        "orvale:farming_crest",
        "Farming Crest",
        1,
        &[
            ("yarrow", 4),
            ("orvale:gem_dust", 2),
            ("orvale:iron_bars", 1),
        ],
    ),
    talisman(
        "orvale:farming_crest_ii",
        "Farming Crest II",
        2,
        &[
            ("yarrow", 6),
            ("orvale:gem_dust", 3),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:farming_crest_iii",
        "Farming Crest III",
        3,
        &[
            ("yarrow", 8),
            ("orvale:gem_dust", 5),
            ("orvale:glow_steel_ingot", 1),
        ],
    ),
    talisman(
        "orvale:fishing_crest",
        "Fishing Crest",
        1,
        &[
            ("orvale:raw_trout", 4),
            ("orvale:gem_dust", 2),
            ("orvale:iron_bars", 1),
        ],
    ),
    talisman(
        "orvale:fishing_crest_ii",
        "Fishing Crest II",
        2,
        &[
            ("orvale:raw_trout", 6),
            ("orvale:gem_dust", 3),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:fishing_crest_iii",
        "Fishing Crest III",
        3,
        &[
            ("orvale:raw_trout", 8),
            ("orvale:gem_dust", 5),
            ("orvale:glow_steel_ingot", 1),
        ],
    ),
    talisman(
        "orvale:hearth_crest",
        "Hearth Crest",
        1,
        &[
            ("sandstone", 4),
            ("orvale:gem_dust", 2),
            ("orvale:iron_bars", 1),
        ],
    ),
    talisman(
        "orvale:hearth_crest_ii",
        "Hearth Crest II",
        2,
        &[
            ("sandstone", 6),
            ("orvale:gem_dust", 3),
            ("orvale:gold_ingot", 1),
        ],
    ),
    talisman(
        "orvale:hearth_crest_iii",
        "Hearth Crest III",
        3,
        &[
            ("sandstone", 8),
            ("orvale:gem_dust", 5),
            ("orvale:glow_steel_ingot", 1),
        ],
    ),
    // Companions (`gameplay/companion.rs` holds their skill, rarity, stats, perks and model). Until critters roam the
    // world, each is befriended at the Workbench with its favourite treats.
    companion(
        "orvale:hearth_cat",
        "Hearth Cat",
        &[("orvale:wheat", 6), ("clay", 2)],
    ),
    companion(
        "orvale:cairn_owl",
        "Cairn Owl",
        &[("orvale:diamond", 2), ("orvale:gem_dust", 8), ("birch", 8)],
    ),
    companion(
        "orvale:ember_fox",
        "Ember Fox",
        &[
            ("orvale:oak_log", 16),
            ("orvale:sap", 4),
            ("orvale:gem_dust", 1),
        ],
    ),
    companion(
        "orvale:moss_tortoise",
        "Moss Tortoise",
        &[
            ("spruce_log", 16),
            ("mossy_cobble", 8),
            ("orvale:emerald", 1),
        ],
    ),
    companion(
        "orvale:burrow_hedgehog",
        "Burrow Hedgehog",
        &[("cobble", 16), ("pebble", 6), ("orvale:coal", 4)],
    ),
    companion(
        "orvale:deep_mole",
        "Deep Mole",
        &[
            ("orvale:iron_ingot", 6),
            ("orvale:gold_ingot", 3),
            ("orvale:diamond", 1),
        ],
    ),
    companion(
        "orvale:meadow_bee",
        "Meadow Bee",
        &[("orvale:wheat", 12), ("orvale:sap", 2)],
    ),
    companion(
        "orvale:harvest_hen",
        "Harvest Hen",
        &[("orvale:wheat", 24), ("orvale:gold_ingot", 1)],
    ),
    companion(
        "orvale:pond_frog",
        "Pond Frog",
        &[("clay", 6), ("sand", 6), ("orvale:wheat", 2)],
    ),
    companion(
        "orvale:river_otter",
        "River Otter",
        &[
            ("orvale:lapis_lazuli", 6),
            ("glass", 4),
            ("orvale:iron_ingot", 2),
        ],
    ),
    companion(
        "orvale:ridge_wolf",
        "Ridge Wolf",
        &[("orvale:iron_ingot", 8), ("granite", 8), ("orvale:coal", 6)],
    ),
    companion(
        "orvale:ember_drake",
        "Ember Drake",
        &[
            ("orvale:gold_ingot", 6),
            ("orvale:diamond", 2),
            ("orvale:coal", 16),
        ],
    ),
    book("orvale:enchanted_book", "Enchanted Book"),
];

/// The enchanted book: one item, never crafted. The table binds an enchant onto it (`gameplay/book.rs`).
const fn book(key: &'static str, name: &'static str) -> ItemDef {
    ItemDef {
        key,
        name,
        layer: Layer::Book,
        tier: 1,
        power: 0.0,
        recipe: &[],
        reforge_cost: &[],
        effects: &[],
    }
}

/// A companion's item: tier 1 (its rarity is in `companion.rs`), no reforge.
const fn companion(key: &'static str, name: &'static str, recipe: &'static [Cost]) -> ItemDef {
    ItemDef {
        key,
        name,
        layer: Layer::Companion,
        tier: 1,
        power: 0.0,
        recipe,
        reforge_cost: &[],
        effects: &[],
    }
}

/// A talisman's item: its rank is its tier; it has no reforge cost yet.
const fn talisman(
    key: &'static str,
    name: &'static str,
    rank: u8,
    recipe: &'static [Cost],
) -> ItemDef {
    ItemDef {
        key,
        name,
        layer: Layer::Talisman,
        tier: rank,
        power: 0.0,
        recipe,
        reforge_cost: &[],
        effects: &[],
    }
}

/// A basic piece of armour: one tier, no stats, no recipe yet.
const fn armour(
    key: &'static str,
    name: &'static str,
    piece: Armour,
    recipe: &'static [Cost],
) -> ItemDef {
    ItemDef {
        key,
        name,
        layer: Layer::Armour(piece),
        tier: 1,
        power: 0.0,
        recipe,
        reforge_cost: &[],
        effects: &[],
    }
}

/// A piece of equipment: its slot, tier and recipe. Its stats are in `gameplay/equipment.rs`; the reforge cost grows
/// with the tier.
const fn trinket(
    key: &'static str,
    name: &'static str,
    slot: Trinket,
    tier: u8,
    recipe: &'static [Cost],
) -> ItemDef {
    ItemDef {
        key,
        name,
        layer: Layer::Accessory(slot),
        tier,
        power: 0.0,
        recipe,
        reforge_cost: match tier {
            1 => &[("orvale:gem_dust", 1), ("orvale:sap", 2)],
            2 => &[("orvale:gem_dust", 2), ("orvale:iron_ingot", 1)],
            _ => &[("orvale:gem_dust", 4), ("orvale:iron_ingot", 2)],
        },
        effects: &[],
    }
}

/// Reforge prefixes. Swift and Keen are the two the Oak chain needs. The rest are attribute prefixes: each adds a
/// stat bonus on some gear categories, scaled by rarity (`Bonus::by_rarity`, index 1 Uncommon to 6 Divine). Weights
/// are relative per category wheel; a category's wheel is the sum of the prefixes that list it.
pub const PREFIXES: &[Prefix] = &[
    Prefix {
        key: "orvale:swift",
        name: "Swift",
        weight: Grade::Common.weight(),
        grade: Grade::Common,
        blurb: "Faster presses for the tool's own action.",
        kind: PrefixKind::ToolSpeed,
        tier1: 0.15,
        tier3: 0.30,
    },
    Prefix {
        key: "orvale:keen",
        name: "Keen",
        weight: Grade::Common.weight(),
        grade: Grade::Common,
        blurb: "A Good press is more often Perfect.",
        kind: PrefixKind::PerfectChance,
        tier1: 0.04,
        tier3: 0.08,
    },
    Prefix {
        key: "orvale:cinder",
        name: "Cinder",
        weight: Grade::Common.weight(),
        grade: Grade::Common,
        blurb: "Plain hitting power.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Weapon],
            bonuses: &[Bonus {
                stat: Stat::Strength,
                by_rarity: [0.0, 3.0, 6.0, 9.0, 13.0, 18.0, 24.0],
            }],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:ardent",
        name: "Ardent",
        weight: Grade::Common.weight(),
        grade: Grade::Common,
        blurb: "Bigger crits for builds that already land them.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Weapon],
            bonuses: &[Bonus {
                stat: Stat::CritDamage,
                by_rarity: [0.0, 2.0, 3.0, 4.0, 6.0, 8.0, 10.0],
            }],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:flintedge",
        name: "Flintedge",
        weight: Grade::Common.weight(),
        grade: Grade::Common,
        blurb: "More crits, for builds short on Crit Chance.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Weapon],
            bonuses: &[Bonus {
                stat: Stat::CritChance,
                by_rarity: [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
            }],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:quick",
        name: "Quick",
        weight: Grade::Common.weight(),
        grade: Grade::Common,
        blurb: "Faster swings with any held tool.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Weapon, Category::Tool],
            bonuses: &[Bonus {
                stat: Stat::AttackSpeed,
                by_rarity: [0.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0],
            }],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:vesper",
        name: "Vesper",
        weight: Grade::Uncommon.weight(),
        grade: Grade::Uncommon,
        blurb: "An even spread: the safe pick while gear is still mixed.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Weapon],
            bonuses: &[
                Bonus {
                    stat: Stat::Strength,
                    by_rarity: [0.0, 2.0, 4.0, 6.0, 9.0, 12.0, 16.0],
                },
                Bonus {
                    stat: Stat::CritChance,
                    by_rarity: [0.0, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:lancing",
        name: "Lancing",
        weight: Grade::Uncommon.weight(),
        grade: Grade::Uncommon,
        blurb: "Hit from further off at the cost of a slower swing.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Weapon],
            bonuses: &[
                Bonus {
                    stat: Stat::Reach,
                    by_rarity: [0.0, 0.2, 0.4, 0.6, 0.9, 1.2, 1.6],
                },
                Bonus {
                    stat: Stat::AttackSpeed,
                    by_rarity: [0.0, -1.0, -1.0, -1.0, -1.0, -1.0, -2.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:brutish",
        name: "Brutish",
        weight: Grade::Rare.weight(),
        grade: Grade::Rare,
        blurb: "Heavy, slow blows: best on slam and charged attacks.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Weapon],
            bonuses: &[
                Bonus {
                    stat: Stat::Strength,
                    by_rarity: [0.0, 6.0, 12.0, 18.0, 27.0, 36.0, 48.0],
                },
                Bonus {
                    stat: Stat::AttackSpeed,
                    by_rarity: [0.0, -1.0, -1.0, -1.0, -2.0, -2.0, -3.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:needlepoint",
        name: "Needlepoint",
        weight: Grade::Rare.weight(),
        grade: Grade::Rare,
        blurb: "Fishes for crits, gives up base damage.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Weapon],
            bonuses: &[
                Bonus {
                    stat: Stat::CritChance,
                    by_rarity: [0.0, 3.0, 6.0, 9.0, 14.0, 18.0, 24.0],
                },
                Bonus {
                    stat: Stat::Strength,
                    by_rarity: [0.0, -2.0, -4.0, -6.0, -9.0, -12.0, -16.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:parrying",
        name: "Parrying",
        weight: Grade::Rare.weight(),
        grade: Grade::Rare,
        blurb: "A guard-minded blade that also hardens you.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Weapon],
            bonuses: &[
                Bonus {
                    stat: Stat::Defense,
                    by_rarity: [0.0, 3.0, 6.0, 9.0, 14.0, 18.0, 24.0],
                },
                Bonus {
                    stat: Stat::Strength,
                    by_rarity: [0.0, 2.0, 4.0, 6.0, 9.0, 12.0, 16.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:runed",
        name: "Runed",
        weight: Grade::Epic.weight(),
        grade: Grade::Epic,
        blurb: "More mana for sword abilities.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Weapon],
            bonuses: &[
                Bonus {
                    stat: Stat::Intelligence,
                    by_rarity: [0.0, 8.0, 16.0, 24.0, 36.0, 48.0, 64.0],
                },
                Bonus {
                    stat: Stat::Strength,
                    by_rarity: [0.0, 2.0, 4.0, 6.0, 9.0, 12.0, 16.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:stormcall",
        name: "Stormcall",
        weight: Grade::Epic.weight(),
        grade: Grade::Epic,
        blurb: "Fast crit flurries for combo chains.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Weapon],
            bonuses: &[
                Bonus {
                    stat: Stat::AttackSpeed,
                    by_rarity: [0.0, 1.0, 1.0, 2.0, 2.0, 3.0, 4.0],
                },
                Bonus {
                    stat: Stat::CritChance,
                    by_rarity: [0.0, 2.0, 4.0, 6.0, 9.0, 12.0, 16.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:bloodmoon",
        name: "Bloodmoon",
        weight: Grade::Epic.weight(),
        grade: Grade::Epic,
        blurb: "A glass cannon: huge crits, thinner life.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Weapon],
            bonuses: &[
                Bonus {
                    stat: Stat::CritDamage,
                    by_rarity: [0.0, 6.0, 12.0, 18.0, 27.0, 36.0, 48.0],
                },
                Bonus {
                    stat: Stat::Health,
                    by_rarity: [0.0, -5.0, -10.0, -15.0, -22.0, -30.0, -40.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:kingsfall",
        name: "Kingsfall",
        weight: Grade::Legendary.weight(),
        grade: Grade::Legendary,
        blurb: "The top damage roll, paid for in armour.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Weapon],
            bonuses: &[
                Bonus {
                    stat: Stat::Strength,
                    by_rarity: [0.0, 6.0, 12.0, 18.0, 27.0, 36.0, 48.0],
                },
                Bonus {
                    stat: Stat::CritDamage,
                    by_rarity: [0.0, 5.0, 10.0, 15.0, 22.0, 30.0, 40.0],
                },
                Bonus {
                    stat: Stat::CritChance,
                    by_rarity: [0.0, 2.0, 4.0, 6.0, 9.0, 12.0, 16.0],
                },
                Bonus {
                    stat: Stat::Defense,
                    by_rarity: [0.0, -3.0, -6.0, -9.0, -14.0, -18.0, -24.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:tireless",
        name: "Tireless",
        weight: Grade::Uncommon.weight(),
        grade: Grade::Uncommon,
        blurb: "Move and work a little faster on long trips.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Tool],
            bonuses: &[
                Bonus {
                    stat: Stat::AttackSpeed,
                    by_rarity: [0.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0],
                },
                Bonus {
                    stat: Stat::Speed,
                    by_rarity: [0.0, 2.0, 4.0, 6.0, 9.0, 12.0, 16.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:seeking",
        name: "Seeking",
        weight: Grade::Rare.weight(),
        grade: Grade::Rare,
        blurb: "Rare drops come up more often, whatever you gather.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Tool],
            bonuses: &[Bonus {
                stat: Stat::MagicFind,
                by_rarity: [0.0, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0],
            }],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:masterwork",
        name: "Masterwork",
        weight: Grade::Epic.weight(),
        grade: Grade::Epic,
        blurb: "For press play: more Perfects, and each one pays more.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Tool],
            bonuses: &[
                Bonus {
                    stat: Stat::PerfectChance,
                    by_rarity: [0.0, 2.0, 4.0, 6.0, 9.0, 12.0, 16.0],
                },
                Bonus {
                    stat: Stat::PerfectYield,
                    by_rarity: [0.0, 2.0, 4.0, 6.0, 9.0, 12.0, 16.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:cragged",
        name: "Cragged",
        weight: Grade::Common.weight(),
        grade: Grade::Common,
        blurb: "Breaks stone faster.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Mining],
            bonuses: &[Bonus {
                stat: Stat::MiningSpeed,
                by_rarity: [0.0, 3.0, 6.0, 9.0, 12.0, 15.0, 18.0],
            }],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:verge",
        name: "Verge",
        weight: Grade::Common.weight(),
        grade: Grade::Common,
        blurb: "Reaches harder blocks a step sooner.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Mining, Category::Digging],
            bonuses: &[Bonus {
                stat: Stat::BreakingPower,
                by_rarity: [0.0, 1.0, 2.0, 2.0, 3.0, 4.0, 5.0],
            }],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:deepcut",
        name: "Deepcut",
        weight: Grade::Uncommon.weight(),
        grade: Grade::Uncommon,
        blurb: "Speed and reach together for the early climb.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Mining],
            bonuses: &[
                Bonus {
                    stat: Stat::MiningSpeed,
                    by_rarity: [0.0, 4.0, 8.0, 12.0, 18.0, 24.0, 32.0],
                },
                Bonus {
                    stat: Stat::BreakingPower,
                    by_rarity: [0.0, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:delver",
        name: "Delver",
        weight: Grade::Rare.weight(),
        grade: Grade::Rare,
        blurb: "Built for Deepdelve: tougher hide for the dark below.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Mining],
            bonuses: &[
                Bonus {
                    stat: Stat::Defense,
                    by_rarity: [0.0, 4.0, 8.0, 12.0, 18.0, 24.0, 32.0],
                },
                Bonus {
                    stat: Stat::MiningSpeed,
                    by_rarity: [0.0, 3.0, 6.0, 9.0, 14.0, 18.0, 24.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:veinseeker",
        name: "Veinseeker",
        weight: Grade::Rare.weight(),
        grade: Grade::Rare,
        blurb: "Slower, but every ore gives more.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Mining],
            bonuses: &[
                Bonus {
                    stat: Stat::MiningFortune,
                    by_rarity: [0.0, 6.0, 12.0, 18.0, 27.0, 36.0, 48.0],
                },
                Bonus {
                    stat: Stat::MiningSpeed,
                    by_rarity: [0.0, -4.0, -8.0, -12.0, -18.0, -24.0, -32.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:quarryborn",
        name: "Quarryborn",
        weight: Grade::Epic.weight(),
        grade: Grade::Epic,
        blurb: "Clears stone fast for tunnels, not for ore.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Mining],
            bonuses: &[
                Bonus {
                    stat: Stat::MiningSpeed,
                    by_rarity: [0.0, 10.0, 20.0, 30.0, 45.0, 60.0, 80.0],
                },
                Bonus {
                    stat: Stat::MiningFortune,
                    by_rarity: [0.0, -3.0, -6.0, -9.0, -14.0, -18.0, -24.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:motherlode",
        name: "Motherlode",
        weight: Grade::Legendary.weight(),
        grade: Grade::Legendary,
        blurb: "The best pickaxe roll with no catch.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Mining],
            bonuses: &[
                Bonus {
                    stat: Stat::MiningFortune,
                    by_rarity: [0.0, 10.0, 20.0, 30.0, 45.0, 60.0, 80.0],
                },
                Bonus {
                    stat: Stat::MiningSpeed,
                    by_rarity: [0.0, 6.0, 12.0, 18.0, 27.0, 36.0, 48.0],
                },
                Bonus {
                    stat: Stat::MagicFind,
                    by_rarity: [0.0, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:trenching",
        name: "Trenching",
        weight: Grade::Uncommon.weight(),
        grade: Grade::Uncommon,
        blurb: "Fast earthworks and quick footing.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Digging],
            bonuses: &[
                Bonus {
                    stat: Stat::MiningSpeed,
                    by_rarity: [0.0, 4.0, 8.0, 12.0, 18.0, 24.0, 32.0],
                },
                Bonus {
                    stat: Stat::Speed,
                    by_rarity: [0.0, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:sifting",
        name: "Sifting",
        weight: Grade::Rare.weight(),
        grade: Grade::Rare,
        blurb: "Finds more in sand and gravel.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Digging],
            bonuses: &[
                Bonus {
                    stat: Stat::MagicFind,
                    by_rarity: [0.0, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0],
                },
                Bonus {
                    stat: Stat::MiningFortune,
                    by_rarity: [0.0, 3.0, 6.0, 9.0, 14.0, 18.0, 24.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:earthmover",
        name: "Earthmover",
        weight: Grade::Epic.weight(),
        grade: Grade::Epic,
        blurb: "Moves hills; clumsy for anything else.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Digging],
            bonuses: &[
                Bonus {
                    stat: Stat::MiningSpeed,
                    by_rarity: [0.0, 10.0, 20.0, 30.0, 45.0, 60.0, 80.0],
                },
                Bonus {
                    stat: Stat::AttackSpeed,
                    by_rarity: [0.0, -1.0, -1.0, -1.0, -1.0, -2.0, -2.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:wildwood",
        name: "Wildwood",
        weight: Grade::Common.weight(),
        grade: Grade::Common,
        blurb: "Fells trees faster.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Chopping],
            bonuses: &[Bonus {
                stat: Stat::ChopPower,
                by_rarity: [0.0, 0.2, 0.4, 0.6, 0.9, 1.2, 1.5],
            }],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:greenway",
        name: "Greenway",
        weight: Grade::Common.weight(),
        grade: Grade::Common,
        blurb: "More logs from each tree.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Chopping],
            bonuses: &[Bonus {
                stat: Stat::ForagingFortune,
                by_rarity: [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
            }],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:timberline",
        name: "Timberline",
        weight: Grade::Uncommon.weight(),
        grade: Grade::Uncommon,
        blurb: "An all-round woodcutter's edge.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Chopping],
            bonuses: &[
                Bonus {
                    stat: Stat::ChopPower,
                    by_rarity: [0.0, 0.3, 0.6, 0.9, 1.4, 1.8, 2.4],
                },
                Bonus {
                    stat: Stat::ForagingFortune,
                    by_rarity: [0.0, 2.0, 4.0, 6.0, 9.0, 12.0, 16.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:splitgrain",
        name: "Splitgrain",
        weight: Grade::Rare.weight(),
        grade: Grade::Rare,
        blurb: "Big chops, slow swing.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Chopping],
            bonuses: &[
                Bonus {
                    stat: Stat::ChopPower,
                    by_rarity: [0.0, 0.8, 1.6, 2.4, 3.6, 4.8, 6.4],
                },
                Bonus {
                    stat: Stat::AttackSpeed,
                    by_rarity: [0.0, -1.0, -1.0, -1.0, -1.0, -2.0, -2.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:elderbough",
        name: "Elderbough",
        weight: Grade::Epic.weight(),
        grade: Grade::Epic,
        blurb: "Logs, and now and then a rare find in the canopy.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Chopping],
            bonuses: &[
                Bonus {
                    stat: Stat::ForagingFortune,
                    by_rarity: [0.0, 8.0, 16.0, 24.0, 36.0, 48.0, 64.0],
                },
                Bonus {
                    stat: Stat::MagicFind,
                    by_rarity: [0.0, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:oldgrowth",
        name: "Oldgrowth",
        weight: Grade::Legendary.weight(),
        grade: Grade::Legendary,
        blurb: "The top axe roll; you walk a touch slower.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Chopping],
            bonuses: &[
                Bonus {
                    stat: Stat::ChopPower,
                    by_rarity: [0.0, 1.0, 2.0, 3.0, 4.5, 6.0, 8.0],
                },
                Bonus {
                    stat: Stat::ForagingFortune,
                    by_rarity: [0.0, 8.0, 16.0, 24.0, 36.0, 48.0, 64.0],
                },
                Bonus {
                    stat: Stat::Speed,
                    by_rarity: [0.0, -3.0, -6.0, -9.0, -14.0, -18.0, -24.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:furrowed",
        name: "Furrowed",
        weight: Grade::Common.weight(),
        grade: Grade::Common,
        blurb: "More crops per harvest.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Farming],
            bonuses: &[Bonus {
                stat: Stat::FarmingFortune,
                by_rarity: [0.0, 2.0, 3.0, 5.0, 6.0, 8.0, 10.0],
            }],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:harvestide",
        name: "Harvestide",
        weight: Grade::Uncommon.weight(),
        grade: Grade::Uncommon,
        blurb: "Crops and Perfect pay both rise.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Farming],
            bonuses: &[
                Bonus {
                    stat: Stat::FarmingFortune,
                    by_rarity: [0.0, 3.0, 6.0, 9.0, 14.0, 18.0, 24.0],
                },
                Bonus {
                    stat: Stat::PerfectYield,
                    by_rarity: [0.0, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:rainfed",
        name: "Rainfed",
        weight: Grade::Rare.weight(),
        grade: Grade::Rare,
        blurb: "Patient farming: big harvests, slow feet.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Farming],
            bonuses: &[
                Bonus {
                    stat: Stat::FarmingFortune,
                    by_rarity: [0.0, 6.0, 12.0, 18.0, 27.0, 36.0, 48.0],
                },
                Bonus {
                    stat: Stat::Speed,
                    by_rarity: [0.0, -3.0, -6.0, -9.0, -14.0, -18.0, -24.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:sowsong",
        name: "Sowsong",
        weight: Grade::Epic.weight(),
        grade: Grade::Epic,
        blurb: "For players who land Perfect presses in the field.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Farming],
            bonuses: &[
                Bonus {
                    stat: Stat::PerfectYield,
                    by_rarity: [0.0, 3.0, 6.0, 9.0, 14.0, 18.0, 24.0],
                },
                Bonus {
                    stat: Stat::PerfectChance,
                    by_rarity: [0.0, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:cornucopian",
        name: "Cornucopian",
        weight: Grade::Legendary.weight(),
        grade: Grade::Legendary,
        blurb: "The top farming roll, with a farmhand's toughness.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Farming],
            bonuses: &[
                Bonus {
                    stat: Stat::FarmingFortune,
                    by_rarity: [0.0, 10.0, 20.0, 30.0, 45.0, 60.0, 80.0],
                },
                Bonus {
                    stat: Stat::PerfectYield,
                    by_rarity: [0.0, 4.0, 8.0, 12.0, 18.0, 24.0, 32.0],
                },
                Bonus {
                    stat: Stat::Health,
                    by_rarity: [0.0, 5.0, 10.0, 15.0, 22.0, 30.0, 40.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:tidewise",
        name: "Tidewise",
        weight: Grade::Common.weight(),
        grade: Grade::Common,
        blurb: "Bites come sooner.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Fishing],
            bonuses: &[Bonus {
                stat: Stat::FishingSpeed,
                by_rarity: [0.0, 2.0, 4.0, 6.0, 8.0, 10.0, 12.0],
            }],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:driftline",
        name: "Driftline",
        weight: Grade::Uncommon.weight(),
        grade: Grade::Uncommon,
        blurb: "Quicker bites, now and then a rare one.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Fishing],
            bonuses: &[
                Bonus {
                    stat: Stat::FishingSpeed,
                    by_rarity: [0.0, 3.0, 6.0, 9.0, 14.0, 18.0, 24.0],
                },
                Bonus {
                    stat: Stat::TreasureChance,
                    by_rarity: [0.0, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:stillwater",
        name: "Stillwater",
        weight: Grade::Rare.weight(),
        grade: Grade::Rare,
        blurb: "Waits longer for better catches.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Fishing],
            bonuses: &[
                Bonus {
                    stat: Stat::TreasureChance,
                    by_rarity: [0.0, 2.0, 4.0, 6.0, 9.0, 12.0, 16.0],
                },
                Bonus {
                    stat: Stat::FishingSpeed,
                    by_rarity: [0.0, -4.0, -8.0, -12.0, -18.0, -24.0, -32.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:brineborn",
        name: "Brineborn",
        weight: Grade::Epic.weight(),
        grade: Grade::Epic,
        blurb: "For fishing from under the surface.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Fishing],
            bonuses: &[
                Bonus {
                    stat: Stat::FishingSpeed,
                    by_rarity: [0.0, 8.0, 16.0, 24.0, 36.0, 48.0, 64.0],
                },
                Bonus {
                    stat: Stat::Respiration,
                    by_rarity: [0.0, 5.0, 10.0, 15.0, 22.0, 30.0, 40.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:leviathan",
        name: "Leviathan",
        weight: Grade::Legendary.weight(),
        grade: Grade::Legendary,
        blurb: "The top rod roll; hits back at what it hooks.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Fishing],
            bonuses: &[
                Bonus {
                    stat: Stat::FishingSpeed,
                    by_rarity: [0.0, 10.0, 20.0, 30.0, 45.0, 60.0, 80.0],
                },
                Bonus {
                    stat: Stat::TreasureChance,
                    by_rarity: [0.0, 3.0, 6.0, 9.0, 14.0, 18.0, 24.0],
                },
                Bonus {
                    stat: Stat::Strength,
                    by_rarity: [0.0, 3.0, 6.0, 9.0, 14.0, 18.0, 24.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:hearty",
        name: "Hearty",
        weight: Grade::Common.weight(),
        grade: Grade::Common,
        blurb: "More life.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Armour],
            bonuses: &[Bonus {
                stat: Stat::Health,
                by_rarity: [0.0, 5.0, 10.0, 15.0, 20.0, 25.0, 30.0],
            }],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:stoneheart",
        name: "Stoneheart",
        weight: Grade::Common.weight(),
        grade: Grade::Common,
        blurb: "Takes less from each hit.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Armour],
            bonuses: &[Bonus {
                stat: Stat::Defense,
                by_rarity: [0.0, 2.0, 3.0, 5.0, 7.0, 9.0, 11.0],
            }],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:ironbark",
        name: "Ironbark",
        weight: Grade::Common.weight(),
        grade: Grade::Common,
        blurb: "A little life and a little armour.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Armour],
            bonuses: &[
                Bonus {
                    stat: Stat::Health,
                    by_rarity: [0.0, 3.0, 5.0, 8.0, 10.0, 13.0, 15.0],
                },
                Bonus {
                    stat: Stat::Defense,
                    by_rarity: [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:mossy",
        name: "Mossy",
        weight: Grade::Common.weight(),
        grade: Grade::Common,
        blurb: "Heals faster between fights.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Armour, Category::Accessory],
            bonuses: &[Bonus {
                stat: Stat::Regeneration,
                by_rarity: [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
            }],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:sunlit",
        name: "Sunlit",
        weight: Grade::Common.weight(),
        grade: Grade::Common,
        blurb: "Walks faster.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Armour, Category::Accessory],
            bonuses: &[Bonus {
                stat: Stat::Speed,
                by_rarity: [0.0, 2.0, 3.0, 5.0, 7.0, 9.0, 11.0],
            }],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:wayfarer",
        name: "Wayfarer",
        weight: Grade::Uncommon.weight(),
        grade: Grade::Uncommon,
        blurb: "For explorers: pace and a cushion.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Armour],
            bonuses: &[
                Bonus {
                    stat: Stat::Speed,
                    by_rarity: [0.0, 3.0, 6.0, 9.0, 14.0, 18.0, 24.0],
                },
                Bonus {
                    stat: Stat::Health,
                    by_rarity: [0.0, 3.0, 6.0, 9.0, 14.0, 18.0, 24.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:tidebound",
        name: "Tidebound",
        weight: Grade::Uncommon.weight(),
        grade: Grade::Uncommon,
        blurb: "Longer under water and deeper down.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Armour],
            bonuses: &[Bonus {
                stat: Stat::Respiration,
                by_rarity: [0.0, 6.0, 12.0, 18.0, 27.0, 36.0, 48.0],
            }],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:rampart",
        name: "Rampart",
        weight: Grade::Rare.weight(),
        grade: Grade::Rare,
        blurb: "A wall: much harder to hurt, slower to move.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Armour],
            bonuses: &[
                Bonus {
                    stat: Stat::Defense,
                    by_rarity: [0.0, 6.0, 12.0, 18.0, 27.0, 36.0, 48.0],
                },
                Bonus {
                    stat: Stat::Speed,
                    by_rarity: [0.0, -3.0, -6.0, -9.0, -14.0, -18.0, -24.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:featherstep",
        name: "Featherstep",
        weight: Grade::Rare.weight(),
        grade: Grade::Rare,
        blurb: "Light kit for runners.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Armour],
            bonuses: &[
                Bonus {
                    stat: Stat::Speed,
                    by_rarity: [0.0, 6.0, 12.0, 18.0, 27.0, 36.0, 48.0],
                },
                Bonus {
                    stat: Stat::Defense,
                    by_rarity: [0.0, -2.0, -4.0, -6.0, -9.0, -12.0, -16.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:cragmantle",
        name: "Cragmantle",
        weight: Grade::Rare.weight(),
        grade: Grade::Rare,
        blurb: "Mining gear that still blocks.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Armour],
            bonuses: &[
                Bonus {
                    stat: Stat::MiningSpeed,
                    by_rarity: [0.0, 3.0, 6.0, 9.0, 14.0, 18.0, 24.0],
                },
                Bonus {
                    stat: Stat::Defense,
                    by_rarity: [0.0, 2.0, 4.0, 6.0, 9.0, 12.0, 16.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:fieldworn",
        name: "Fieldworn",
        weight: Grade::Rare.weight(),
        grade: Grade::Rare,
        blurb: "Farm clothes with some padding.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Armour],
            bonuses: &[
                Bonus {
                    stat: Stat::FarmingFortune,
                    by_rarity: [0.0, 3.0, 6.0, 9.0, 14.0, 18.0, 24.0],
                },
                Bonus {
                    stat: Stat::Health,
                    by_rarity: [0.0, 3.0, 6.0, 9.0, 14.0, 18.0, 24.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:warcrest",
        name: "Warcrest",
        weight: Grade::Epic.weight(),
        grade: Grade::Epic,
        blurb: "Armour that hits: for fighters who trust their dodge.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Armour],
            bonuses: &[
                Bonus {
                    stat: Stat::Strength,
                    by_rarity: [0.0, 4.0, 8.0, 12.0, 18.0, 24.0, 32.0],
                },
                Bonus {
                    stat: Stat::CritDamage,
                    by_rarity: [0.0, 3.0, 6.0, 9.0, 14.0, 18.0, 24.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:sagewoven",
        name: "Sagewoven",
        weight: Grade::Epic.weight(),
        grade: Grade::Epic,
        blurb: "Mana over armour, for ability users.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Armour],
            bonuses: &[
                Bonus {
                    stat: Stat::Intelligence,
                    by_rarity: [0.0, 8.0, 16.0, 24.0, 36.0, 48.0, 64.0],
                },
                Bonus {
                    stat: Stat::Defense,
                    by_rarity: [0.0, -2.0, -4.0, -6.0, -9.0, -12.0, -16.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:dawnward",
        name: "Dawnward",
        weight: Grade::Legendary.weight(),
        grade: Grade::Legendary,
        blurb: "The top armour roll.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Armour],
            bonuses: &[
                Bonus {
                    stat: Stat::Health,
                    by_rarity: [0.0, 10.0, 20.0, 30.0, 45.0, 60.0, 80.0],
                },
                Bonus {
                    stat: Stat::Defense,
                    by_rarity: [0.0, 6.0, 12.0, 18.0, 27.0, 36.0, 48.0],
                },
                Bonus {
                    stat: Stat::Regeneration,
                    by_rarity: [0.0, 2.0, 4.0, 6.0, 9.0, 12.0, 16.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:thrifty",
        name: "Thrifty",
        weight: Grade::Common.weight(),
        grade: Grade::Common,
        blurb: "More skill XP.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Accessory],
            bonuses: &[Bonus {
                stat: Stat::XpGain,
                by_rarity: [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
            }],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:brassleaf",
        name: "Brassleaf",
        weight: Grade::Common.weight(),
        grade: Grade::Common,
        blurb: "Perfect presses pay more.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Accessory],
            bonuses: &[Bonus {
                stat: Stat::PerfectYield,
                by_rarity: [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
            }],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:trefoil",
        name: "Trefoil",
        weight: Grade::Common.weight(),
        grade: Grade::Common,
        blurb: "More from foraging.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Accessory],
            bonuses: &[Bonus {
                stat: Stat::ForagingFortune,
                by_rarity: [0.0, 3.0, 5.0, 8.0, 10.0, 12.0, 15.0],
            }],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:dusk",
        name: "Dusk",
        weight: Grade::Common.weight(),
        grade: Grade::Common,
        blurb: "More mana.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Accessory],
            bonuses: &[Bonus {
                stat: Stat::Intelligence,
                by_rarity: [0.0, 10.0, 20.0, 30.0, 40.0, 50.0, 60.0],
            }],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:glimmer",
        name: "Glimmer",
        weight: Grade::Common.weight(),
        grade: Grade::Common,
        blurb: "More ore.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Mining, Category::Accessory],
            bonuses: &[Bonus {
                stat: Stat::MiningFortune,
                by_rarity: [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
            }],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:starlit",
        name: "Starlit",
        weight: Grade::Uncommon.weight(),
        grade: Grade::Uncommon,
        blurb: "A small nudge to rare drops.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Accessory],
            bonuses: &[Bonus {
                stat: Stat::MagicFind,
                by_rarity: [0.0, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0],
            }],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:wandering",
        name: "Wandering",
        weight: Grade::Rare.weight(),
        grade: Grade::Rare,
        blurb: "Travel fast and learn on the way.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Accessory],
            bonuses: &[
                Bonus {
                    stat: Stat::Speed,
                    by_rarity: [0.0, 4.0, 8.0, 12.0, 18.0, 24.0, 32.0],
                },
                Bonus {
                    stat: Stat::XpGain,
                    by_rarity: [0.0, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:whetted",
        name: "Whetted",
        weight: Grade::Rare.weight(),
        grade: Grade::Rare,
        blurb: "A fighter's charm.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Accessory],
            bonuses: &[
                Bonus {
                    stat: Stat::CritChance,
                    by_rarity: [0.0, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0],
                },
                Bonus {
                    stat: Stat::Strength,
                    by_rarity: [0.0, 2.0, 4.0, 6.0, 9.0, 12.0, 16.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:lodestone",
        name: "Lodestone",
        weight: Grade::Epic.weight(),
        grade: Grade::Epic,
        blurb: "A miner's charm.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Accessory],
            bonuses: &[
                Bonus {
                    stat: Stat::MiningFortune,
                    by_rarity: [0.0, 3.0, 6.0, 9.0, 14.0, 18.0, 24.0],
                },
                Bonus {
                    stat: Stat::MiningSpeed,
                    by_rarity: [0.0, 3.0, 6.0, 9.0, 14.0, 18.0, 24.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:twinfate",
        name: "Twinfate",
        weight: Grade::Epic.weight(),
        grade: Grade::Epic,
        blurb: "Luck at a price.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Accessory],
            bonuses: &[
                Bonus {
                    stat: Stat::MagicFind,
                    by_rarity: [0.0, 3.0, 6.0, 9.0, 14.0, 18.0, 24.0],
                },
                Bonus {
                    stat: Stat::Health,
                    by_rarity: [0.0, -5.0, -10.0, -15.0, -22.0, -30.0, -40.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
    Prefix {
        key: "orvale:hearthbound",
        name: "Hearthbound",
        weight: Grade::Legendary.weight(),
        grade: Grade::Legendary,
        blurb: "The top charm roll: learn faster, and a bit of everything.",
        kind: PrefixKind::Attribute {
            categories: &[Category::Accessory],
            bonuses: &[
                Bonus {
                    stat: Stat::XpGain,
                    by_rarity: [0.0, 3.0, 6.0, 9.0, 14.0, 18.0, 24.0],
                },
                Bonus {
                    stat: Stat::Intelligence,
                    by_rarity: [0.0, 5.0, 10.0, 15.0, 22.0, 30.0, 40.0],
                },
                Bonus {
                    stat: Stat::Health,
                    by_rarity: [0.0, 5.0, 10.0, 15.0, 22.0, 30.0, 40.0],
                },
            ],
        },
        tier1: 0.0,
        tier3: 0.0,
    },
];

/// Recipes that make blocks or materials (gear recipes are each item's `recipe`, see `recipe::all`). The first
/// craft a player can make is the plank, from a log they chopped. Each recipe's ingredients are blocks or
/// materials the player can get from the world: a block is in the bag when it breaks (`loot`), and a material
/// comes from `loot::bonus_for_block` or a press.
pub const BLOCK_RECIPES: &[Recipe] = &[
    // The station blocks (12 Dec 2026). Each ingredient has a source in `hub::recipes::source`.
    Recipe {
        key: "crafting_table",
        name: "Crafting Table",
        makes: Makes::Items {
            key: "crafting_table",
            count: 1,
        },
        ingredients: &[("plank", 4)],
    },
    Recipe {
        key: "anvil",
        name: "Anvil",
        makes: Makes::Items {
            key: "anvil",
            count: 1,
        },
        ingredients: &[("orvale:iron_bars", 6), ("cobble", 2)],
    },
    Recipe {
        key: "enchanting_table",
        name: "Enchanting Table",
        makes: Makes::Items {
            key: "enchanting_table",
            count: 1,
        },
        ingredients: &[
            ("orvale:gem_dust", 3),
            ("orvale:lapis_lazuli", 2),
            ("dark_stone", 2),
        ],
    },
    Recipe {
        key: "plank",
        name: "Plank",
        makes: Makes::Items {
            key: "plank",
            count: 4,
        },
        ingredients: &[("orvale:oak_log", 1)],
    },
    Recipe {
        key: "orvale:stick",
        name: "Stick",
        makes: Makes::Items {
            key: "orvale:stick",
            count: 4,
        },
        ingredients: &[("plank", 2)],
    },
    Recipe {
        key: "orvale:bucket",
        name: "Bucket",
        makes: Makes::Items {
            key: "orvale:bucket",
            count: 1,
        },
        ingredients: &[("orvale:iron_bars", 3)],
    },
    // Shears: two iron bars, bent into a spring. Right-click a sheep with them for its wool.
    Recipe {
        key: "orvale:shears",
        name: "Shears",
        makes: Makes::Items {
            key: "orvale:shears",
            count: 1,
        },
        ingredients: &[("orvale:iron_bars", 2)],
    },
    // Flint and steel: a flint struck on an iron bar. Right-click an unlit candle with it to light it.
    Recipe {
        key: "orvale:flint_and_steel",
        name: "Flint and Steel",
        makes: Makes::Items {
            key: "orvale:flint_and_steel",
            count: 1,
        },
        ingredients: &[("orvale:flint", 1), ("orvale:iron_bars", 1)],
    },
    // Knives: a metal blade on a stick handle. One recipe per metal, from `cooking::KNIVES`.
    Recipe {
        key: "orvale:iron_knife",
        name: "Iron Knife",
        makes: Makes::Items {
            key: "orvale:iron_knife",
            count: 1,
        },
        ingredients: &[("orvale:iron_ingot", 2), ("orvale:stick", 1), ("plank", 1)],
    },
    Recipe {
        key: "orvale:gold_knife",
        name: "Gold Knife",
        makes: Makes::Items {
            key: "orvale:gold_knife",
            count: 1,
        },
        ingredients: &[("orvale:gold_ingot", 2), ("orvale:stick", 1), ("plank", 1)],
    },
    Recipe {
        key: "orvale:diamond_knife",
        name: "Diamond Knife",
        makes: Makes::Items {
            key: "orvale:diamond_knife",
            count: 1,
        },
        ingredients: &[("orvale:diamond", 2), ("orvale:stick", 1), ("plank", 1)],
    },
    // A fishing rod: the bow's own wood and wool (no string exists yet). Right-click casts, right-click again reels.
    Recipe {
        key: "orvale:fishing_rod",
        name: "Fishing Rod",
        makes: Makes::Items {
            key: "orvale:fishing_rod",
            count: 1,
        },
        ingredients: crate::fishing::ROD_RECIPE,
    },
    // Arrows: ammo for any bow. The head is stone, the tail wool tufts.
    Recipe {
        key: "orvale:arrow",
        name: "Arrow",
        makes: Makes::Items {
            key: "orvale:arrow",
            count: crate::bow::FLINT_ARROW.makes,
        },
        ingredients: crate::bow::FLINT_ARROW.recipe,
    },
    // Paper: three sugarcane press into three sheets. With leather it binds a book at the enchanting table.
    Recipe {
        key: "orvale:paper",
        name: "Paper",
        makes: Makes::Items {
            key: "orvale:paper",
            count: 3,
        },
        ingredients: &[("sugarcane", 3)],
    },
    Recipe {
        key: "orvale:white_tipped_arrow",
        name: "White Tipped Arrow",
        makes: Makes::Items {
            key: "orvale:white_tipped_arrow",
            count: crate::bow::ARROWS[1].makes,
        },
        ingredients: crate::bow::ARROWS[1].recipe,
    },
    Recipe {
        key: "orvale:light_gray_tipped_arrow",
        name: "Light Gray Tipped Arrow",
        makes: Makes::Items {
            key: "orvale:light_gray_tipped_arrow",
            count: crate::bow::ARROWS[2].makes,
        },
        ingredients: crate::bow::ARROWS[2].recipe,
    },
    Recipe {
        key: "orvale:gray_tipped_arrow",
        name: "Gray Tipped Arrow",
        makes: Makes::Items {
            key: "orvale:gray_tipped_arrow",
            count: crate::bow::ARROWS[3].makes,
        },
        ingredients: crate::bow::ARROWS[3].recipe,
    },
    Recipe {
        key: "orvale:black_tipped_arrow",
        name: "Black Tipped Arrow",
        makes: Makes::Items {
            key: "orvale:black_tipped_arrow",
            count: crate::bow::ARROWS[4].makes,
        },
        ingredients: crate::bow::ARROWS[4].recipe,
    },
    Recipe {
        key: "orvale:brown_tipped_arrow",
        name: "Brown Tipped Arrow",
        makes: Makes::Items {
            key: "orvale:brown_tipped_arrow",
            count: crate::bow::ARROWS[5].makes,
        },
        ingredients: crate::bow::ARROWS[5].recipe,
    },
    Recipe {
        key: "orvale:red_tipped_arrow",
        name: "Red Tipped Arrow",
        makes: Makes::Items {
            key: "orvale:red_tipped_arrow",
            count: crate::bow::ARROWS[6].makes,
        },
        ingredients: crate::bow::ARROWS[6].recipe,
    },
    Recipe {
        key: "orvale:orange_tipped_arrow",
        name: "Orange Tipped Arrow",
        makes: Makes::Items {
            key: "orvale:orange_tipped_arrow",
            count: crate::bow::ARROWS[7].makes,
        },
        ingredients: crate::bow::ARROWS[7].recipe,
    },
    Recipe {
        key: "orvale:yellow_tipped_arrow",
        name: "Yellow Tipped Arrow",
        makes: Makes::Items {
            key: "orvale:yellow_tipped_arrow",
            count: crate::bow::ARROWS[8].makes,
        },
        ingredients: crate::bow::ARROWS[8].recipe,
    },
    Recipe {
        key: "orvale:lime_tipped_arrow",
        name: "Lime Tipped Arrow",
        makes: Makes::Items {
            key: "orvale:lime_tipped_arrow",
            count: crate::bow::ARROWS[9].makes,
        },
        ingredients: crate::bow::ARROWS[9].recipe,
    },
    Recipe {
        key: "orvale:green_tipped_arrow",
        name: "Green Tipped Arrow",
        makes: Makes::Items {
            key: "orvale:green_tipped_arrow",
            count: crate::bow::ARROWS[10].makes,
        },
        ingredients: crate::bow::ARROWS[10].recipe,
    },
    Recipe {
        key: "orvale:cyan_tipped_arrow",
        name: "Cyan Tipped Arrow",
        makes: Makes::Items {
            key: "orvale:cyan_tipped_arrow",
            count: crate::bow::ARROWS[11].makes,
        },
        ingredients: crate::bow::ARROWS[11].recipe,
    },
    Recipe {
        key: "orvale:light_blue_tipped_arrow",
        name: "Light Blue Tipped Arrow",
        makes: Makes::Items {
            key: "orvale:light_blue_tipped_arrow",
            count: crate::bow::ARROWS[12].makes,
        },
        ingredients: crate::bow::ARROWS[12].recipe,
    },
    Recipe {
        key: "orvale:blue_tipped_arrow",
        name: "Blue Tipped Arrow",
        makes: Makes::Items {
            key: "orvale:blue_tipped_arrow",
            count: crate::bow::ARROWS[13].makes,
        },
        ingredients: crate::bow::ARROWS[13].recipe,
    },
    Recipe {
        key: "orvale:purple_tipped_arrow",
        name: "Purple Tipped Arrow",
        makes: Makes::Items {
            key: "orvale:purple_tipped_arrow",
            count: crate::bow::ARROWS[14].makes,
        },
        ingredients: crate::bow::ARROWS[14].recipe,
    },
    Recipe {
        key: "orvale:magenta_tipped_arrow",
        name: "Magenta Tipped Arrow",
        makes: Makes::Items {
            key: "orvale:magenta_tipped_arrow",
            count: crate::bow::ARROWS[15].makes,
        },
        ingredients: crate::bow::ARROWS[15].recipe,
    },
    Recipe {
        key: "orvale:pink_tipped_arrow",
        name: "Pink Tipped Arrow",
        makes: Makes::Items {
            key: "orvale:pink_tipped_arrow",
            count: crate::bow::ARROWS[16].makes,
        },
        ingredients: crate::bow::ARROWS[16].recipe,
    },
    Recipe {
        key: "orvale:fertilizer",
        name: "Fertilizer",
        makes: Makes::Items {
            key: "orvale:fertilizer",
            count: 2,
        },
        ingredients: &[("orvale:sap", 2), ("dirt", 1)],
    },
    Recipe {
        key: "glass",
        name: "Glass",
        makes: Makes::Items {
            key: "glass",
            count: 2,
        },
        ingredients: &[("sand", 2)],
    },
    Recipe {
        key: "brick",
        name: "Brick",
        makes: Makes::Items {
            key: "brick",
            count: 4,
        },
        ingredients: &[("clay", 4)],
    },
    Recipe {
        key: "chiselled_stone",
        name: "Chiselled Stone",
        makes: Makes::Items {
            key: "chiselled_stone",
            count: 2,
        },
        ingredients: &[("stone", 2)],
    },
    Recipe {
        key: "glass_pane",
        name: "Glass Pane",
        makes: Makes::Items {
            key: "glass_pane",
            count: 16,
        },
        ingredients: &[("glass", 6)],
    },
    // Stained glass panes (13 Dec 2026): six cubes of one colour make sixteen panes, like the plain ones.
    Recipe {
        key: "white_glass_pane",
        name: "White Glass Pane",
        makes: Makes::Items {
            key: "white_glass_pane",
            count: 16,
        },
        ingredients: &[("white_glass", 6)],
    },
    Recipe {
        key: "light_gray_glass_pane",
        name: "Light Gray Glass Pane",
        makes: Makes::Items {
            key: "light_gray_glass_pane",
            count: 16,
        },
        ingredients: &[("light_gray_glass", 6)],
    },
    Recipe {
        key: "gray_glass_pane",
        name: "Gray Glass Pane",
        makes: Makes::Items {
            key: "gray_glass_pane",
            count: 16,
        },
        ingredients: &[("gray_glass", 6)],
    },
    Recipe {
        key: "black_glass_pane",
        name: "Black Glass Pane",
        makes: Makes::Items {
            key: "black_glass_pane",
            count: 16,
        },
        ingredients: &[("black_glass", 6)],
    },
    Recipe {
        key: "brown_glass_pane",
        name: "Brown Glass Pane",
        makes: Makes::Items {
            key: "brown_glass_pane",
            count: 16,
        },
        ingredients: &[("brown_glass", 6)],
    },
    Recipe {
        key: "red_glass_pane",
        name: "Red Glass Pane",
        makes: Makes::Items {
            key: "red_glass_pane",
            count: 16,
        },
        ingredients: &[("red_glass", 6)],
    },
    Recipe {
        key: "orange_glass_pane",
        name: "Orange Glass Pane",
        makes: Makes::Items {
            key: "orange_glass_pane",
            count: 16,
        },
        ingredients: &[("orange_glass", 6)],
    },
    Recipe {
        key: "yellow_glass_pane",
        name: "Yellow Glass Pane",
        makes: Makes::Items {
            key: "yellow_glass_pane",
            count: 16,
        },
        ingredients: &[("yellow_glass", 6)],
    },
    Recipe {
        key: "lime_glass_pane",
        name: "Lime Glass Pane",
        makes: Makes::Items {
            key: "lime_glass_pane",
            count: 16,
        },
        ingredients: &[("lime_glass", 6)],
    },
    Recipe {
        key: "green_glass_pane",
        name: "Green Glass Pane",
        makes: Makes::Items {
            key: "green_glass_pane",
            count: 16,
        },
        ingredients: &[("green_glass", 6)],
    },
    Recipe {
        key: "cyan_glass_pane",
        name: "Cyan Glass Pane",
        makes: Makes::Items {
            key: "cyan_glass_pane",
            count: 16,
        },
        ingredients: &[("cyan_glass", 6)],
    },
    Recipe {
        key: "light_blue_glass_pane",
        name: "Light Blue Glass Pane",
        makes: Makes::Items {
            key: "light_blue_glass_pane",
            count: 16,
        },
        ingredients: &[("light_blue_glass", 6)],
    },
    Recipe {
        key: "blue_glass_pane",
        name: "Blue Glass Pane",
        makes: Makes::Items {
            key: "blue_glass_pane",
            count: 16,
        },
        ingredients: &[("blue_glass", 6)],
    },
    Recipe {
        key: "purple_glass_pane",
        name: "Purple Glass Pane",
        makes: Makes::Items {
            key: "purple_glass_pane",
            count: 16,
        },
        ingredients: &[("purple_glass", 6)],
    },
    Recipe {
        key: "magenta_glass_pane",
        name: "Magenta Glass Pane",
        makes: Makes::Items {
            key: "magenta_glass_pane",
            count: 16,
        },
        ingredients: &[("magenta_glass", 6)],
    },
    Recipe {
        key: "pink_glass_pane",
        name: "Pink Glass Pane",
        makes: Makes::Items {
            key: "pink_glass_pane",
            count: 16,
        },
        ingredients: &[("pink_glass", 6)],
    },
    // Coal and a stick make four torches (13 Dec 2026).
    Recipe {
        key: "torch",
        name: "Torch",
        makes: Makes::Items {
            key: "torch",
            count: 4,
        },
        ingredients: &[("orvale:coal", 1), ("orvale:stick", 1)],
    },
    Recipe {
        key: "lantern",
        name: "Lantern",
        makes: Makes::Items {
            key: "lantern",
            count: 1,
        },
        ingredients: &[("glass", 1), ("orvale:stick", 2)],
    },
    Recipe {
        key: "birch_plank",
        name: "Birch Plank",
        makes: Makes::Items {
            key: "birch_plank",
            count: 4,
        },
        ingredients: &[("birch", 1)],
    },
    Recipe {
        key: "plank_slab",
        name: "Plank Slab",
        makes: Makes::Items {
            key: "plank_slab",
            count: 6,
        },
        ingredients: &[("plank", 3)],
    },
    Recipe {
        key: "birch_plank_slab",
        name: "Birch Plank Slab",
        makes: Makes::Items {
            key: "birch_plank_slab",
            count: 6,
        },
        ingredients: &[("birch_plank", 3)],
    },
    Recipe {
        key: "dark_plank_slab",
        name: "Dark Plank Slab",
        makes: Makes::Items {
            key: "dark_plank_slab",
            count: 6,
        },
        ingredients: &[("dark_plank", 3)],
    },
    Recipe {
        key: "grass_slab",
        name: "Grass Slab",
        makes: Makes::Items {
            key: "grass_slab",
            count: 6,
        },
        ingredients: &[("grass", 3)],
    },
    Recipe {
        key: "forest_grass_slab",
        name: "Forest Grass Slab",
        makes: Makes::Items {
            key: "forest_grass_slab",
            count: 6,
        },
        ingredients: &[("forest_grass", 3)],
    },
    Recipe {
        key: "pine_grass_slab",
        name: "Pine Grass Slab",
        makes: Makes::Items {
            key: "pine_grass_slab",
            count: 6,
        },
        ingredients: &[("pine_grass", 3)],
    },
    Recipe {
        key: "dirt_slab",
        name: "Dirt Slab",
        makes: Makes::Items {
            key: "dirt_slab",
            count: 6,
        },
        ingredients: &[("dirt", 3)],
    },
    Recipe {
        key: "sand_slab",
        name: "Sand Slab",
        makes: Makes::Items {
            key: "sand_slab",
            count: 6,
        },
        ingredients: &[("sand", 3)],
    },
    Recipe {
        key: "snow_slab",
        name: "Snow Slab",
        makes: Makes::Items {
            key: "snow_slab",
            count: 6,
        },
        ingredients: &[("snow", 3)],
    },
    Recipe {
        key: "path_slab",
        name: "Path Slab",
        makes: Makes::Items {
            key: "path_slab",
            count: 6,
        },
        ingredients: &[("path", 3)],
    },
    Recipe {
        key: "gravel_slab",
        name: "Gravel Slab",
        makes: Makes::Items {
            key: "gravel_slab",
            count: 6,
        },
        ingredients: &[("gravel", 3)],
    },
    Recipe {
        key: "clay_slab",
        name: "Clay Slab",
        makes: Makes::Items {
            key: "clay_slab",
            count: 6,
        },
        ingredients: &[("clay", 3)],
    },
    Recipe {
        key: "packed_earth_slab",
        name: "Packed Earth Slab",
        makes: Makes::Items {
            key: "packed_earth_slab",
            count: 6,
        },
        ingredients: &[("packed_earth", 3)],
    },
    Recipe {
        key: "peat_slab",
        name: "Peat Slab",
        makes: Makes::Items {
            key: "peat_slab",
            count: 6,
        },
        ingredients: &[("peat", 3)],
    },
    Recipe {
        key: "stone_slab",
        name: "Stone Slab",
        makes: Makes::Items {
            key: "stone_slab",
            count: 6,
        },
        ingredients: &[("stone", 3)],
    },
    Recipe {
        key: "cobble_slab",
        name: "Cobble Slab",
        makes: Makes::Items {
            key: "cobble_slab",
            count: 6,
        },
        ingredients: &[("cobble", 3)],
    },
    Recipe {
        key: "mossy_cobble_slab",
        name: "Mossy Cobble Slab",
        makes: Makes::Items {
            key: "mossy_cobble_slab",
            count: 6,
        },
        ingredients: &[("mossy_cobble", 3)],
    },
    Recipe {
        key: "dark_stone_slab",
        name: "Dark Stone Slab",
        makes: Makes::Items {
            key: "dark_stone_slab",
            count: 6,
        },
        ingredients: &[("dark_stone", 3)],
    },
    Recipe {
        key: "sandstone_slab",
        name: "Sandstone Slab",
        makes: Makes::Items {
            key: "sandstone_slab",
            count: 6,
        },
        ingredients: &[("sandstone", 3)],
    },
    Recipe {
        key: "plank_fence",
        name: "Plank Fence",
        makes: Makes::Items {
            key: "plank_fence",
            count: 3,
        },
        ingredients: &[("plank", 4), ("orvale:stick", 2)],
    },
    Recipe {
        key: "birch_plank_fence",
        name: "Birch Plank Fence",
        makes: Makes::Items {
            key: "birch_plank_fence",
            count: 3,
        },
        ingredients: &[("birch_plank", 4), ("orvale:stick", 2)],
    },
    Recipe {
        key: "dark_plank_fence",
        name: "Dark Plank Fence",
        makes: Makes::Items {
            key: "dark_plank_fence",
            count: 3,
        },
        ingredients: &[("dark_plank", 4), ("orvale:stick", 2)],
    },
    Recipe {
        key: "spruce_plank",
        name: "Spruce Plank",
        makes: Makes::Items {
            key: "spruce_plank",
            count: 4,
        },
        ingredients: &[("spruce_log", 1)],
    },
    Recipe {
        key: "spruce_plank_slab",
        name: "Spruce Plank Slab",
        makes: Makes::Items {
            key: "spruce_plank_slab",
            count: 6,
        },
        ingredients: &[("spruce_plank", 3)],
    },
    Recipe {
        key: "spruce_plank_fence",
        name: "Spruce Plank Fence",
        makes: Makes::Items {
            key: "spruce_plank_fence",
            count: 3,
        },
        ingredients: &[("spruce_plank", 4), ("orvale:stick", 2)],
    },
    Recipe {
        key: "maple_plank",
        name: "Maple Plank",
        makes: Makes::Items {
            key: "maple_plank",
            count: 4,
        },
        ingredients: &[("maple_log", 1)],
    },
    Recipe {
        key: "maple_plank_slab",
        name: "Maple Plank Slab",
        makes: Makes::Items {
            key: "maple_plank_slab",
            count: 6,
        },
        ingredients: &[("maple_plank", 3)],
    },
    Recipe {
        key: "maple_plank_fence",
        name: "Maple Plank Fence",
        makes: Makes::Items {
            key: "maple_plank_fence",
            count: 3,
        },
        ingredients: &[("maple_plank", 4), ("orvale:stick", 2)],
    },
    Recipe {
        key: "acacia_plank",
        name: "Acacia Plank",
        makes: Makes::Items {
            key: "acacia_plank",
            count: 4,
        },
        ingredients: &[("acacia_log", 1)],
    },
    Recipe {
        key: "acacia_plank_slab",
        name: "Acacia Plank Slab",
        makes: Makes::Items {
            key: "acacia_plank_slab",
            count: 6,
        },
        ingredients: &[("acacia_plank", 3)],
    },
    Recipe {
        key: "acacia_plank_fence",
        name: "Acacia Plank Fence",
        makes: Makes::Items {
            key: "acacia_plank_fence",
            count: 3,
        },
        ingredients: &[("acacia_plank", 4), ("orvale:stick", 2)],
    },
    Recipe {
        key: "willow_plank",
        name: "Willow Plank",
        makes: Makes::Items {
            key: "willow_plank",
            count: 4,
        },
        ingredients: &[("willow_log", 1)],
    },
    Recipe {
        key: "willow_plank_slab",
        name: "Willow Plank Slab",
        makes: Makes::Items {
            key: "willow_plank_slab",
            count: 6,
        },
        ingredients: &[("willow_plank", 3)],
    },
    Recipe {
        key: "willow_plank_fence",
        name: "Willow Plank Fence",
        makes: Makes::Items {
            key: "willow_plank_fence",
            count: 3,
        },
        ingredients: &[("willow_plank", 4), ("orvale:stick", 2)],
    },
    Recipe {
        key: "palm_plank",
        name: "Palm Plank",
        makes: Makes::Items {
            key: "palm_plank",
            count: 4,
        },
        ingredients: &[("palm_log", 1)],
    },
    Recipe {
        key: "palm_plank_slab",
        name: "Palm Plank Slab",
        makes: Makes::Items {
            key: "palm_plank_slab",
            count: 6,
        },
        ingredients: &[("palm_plank", 3)],
    },
    Recipe {
        key: "palm_plank_fence",
        name: "Palm Plank Fence",
        makes: Makes::Items {
            key: "palm_plank_fence",
            count: 3,
        },
        ingredients: &[("palm_plank", 4), ("orvale:stick", 2)],
    },
    Recipe {
        key: "cherry_plank",
        name: "Cherry Plank",
        makes: Makes::Items {
            key: "cherry_plank",
            count: 4,
        },
        ingredients: &[("cherry_log", 1)],
    },
    Recipe {
        key: "cherry_plank_slab",
        name: "Cherry Plank Slab",
        makes: Makes::Items {
            key: "cherry_plank_slab",
            count: 6,
        },
        ingredients: &[("cherry_plank", 3)],
    },
    Recipe {
        key: "cherry_plank_fence",
        name: "Cherry Plank Fence",
        makes: Makes::Items {
            key: "cherry_plank_fence",
            count: 3,
        },
        ingredients: &[("cherry_plank", 4), ("orvale:stick", 2)],
    },
    // The forge (10 Dec 2026). Until the furnace has a menu, the metals are refined at the grid with coal as the
    // fuel, the way the furnace tables in `smelting.rs` make them. Each step needs the metal before it, so the
    // ore chain's order holds (docs/plans/ore-progression.md).
    makes(
        "orvale:iron_ingot",
        "Iron Ingot",
        1,
        &[("orvale:iron_bars", 1), ("orvale:coal", 1)],
    ),
    makes(
        "orvale:gold_ingot",
        "Gold Ingot",
        1,
        &[("orvale:gold_bars", 1), ("orvale:coal", 1)],
    ),
    makes(
        "orvale:sunbrass_ingot",
        "Sunbrass Ingot",
        1,
        &[
            ("orvale:iron_ingot", 2),
            ("orvale:gold_ingot", 1),
            ("orvale:coal", 1),
        ],
    ),
    makes(
        "orvale:azure_steel_ingot",
        "Azure Steel Ingot",
        1,
        &[
            ("orvale:iron_ingot", 1),
            ("orvale:lapis_lazuli", 1),
            ("orvale:sunbrass_ingot", 1),
        ],
    ),
    makes(
        "orvale:glow_steel_ingot",
        "Glow Steel Ingot",
        1,
        &[
            ("orvale:azure_steel_ingot", 1),
            ("orvale:gem_dust", 1),
            ("orvale:sunbrass_ingot", 1),
        ],
    ),
    makes(
        "orvale:rime_diamond_ingot",
        "Rime Diamond Ingot",
        1,
        &[("orvale:glow_steel_ingot", 1), ("orvale:diamond", 1)],
    ),
    makes(
        "orvale:verdant_ingot",
        "Verdant Ingot",
        1,
        &[("orvale:rime_diamond_ingot", 2), ("orvale:emerald", 1)],
    ),
    // Stained glass (13 Dec 2026 panes, dye recipe 21 Dec): eight glass round one dye.
    makes(
        "white_glass",
        "White Glass",
        8,
        &[("glass", 8), ("orvale:white_dye", 1)],
    ),
    makes(
        "light_gray_glass",
        "Light Gray Glass",
        8,
        &[("glass", 8), ("orvale:light_gray_dye", 1)],
    ),
    makes(
        "gray_glass",
        "Gray Glass",
        8,
        &[("glass", 8), ("orvale:gray_dye", 1)],
    ),
    makes(
        "black_glass",
        "Black Glass",
        8,
        &[("glass", 8), ("orvale:black_dye", 1)],
    ),
    makes(
        "brown_glass",
        "Brown Glass",
        8,
        &[("glass", 8), ("orvale:brown_dye", 1)],
    ),
    makes(
        "red_glass",
        "Red Glass",
        8,
        &[("glass", 8), ("orvale:red_dye", 1)],
    ),
    makes(
        "orange_glass",
        "Orange Glass",
        8,
        &[("glass", 8), ("orvale:orange_dye", 1)],
    ),
    makes(
        "yellow_glass",
        "Yellow Glass",
        8,
        &[("glass", 8), ("orvale:yellow_dye", 1)],
    ),
    makes(
        "lime_glass",
        "Lime Glass",
        8,
        &[("glass", 8), ("orvale:lime_dye", 1)],
    ),
    makes(
        "green_glass",
        "Green Glass",
        8,
        &[("glass", 8), ("orvale:green_dye", 1)],
    ),
    makes(
        "cyan_glass",
        "Cyan Glass",
        8,
        &[("glass", 8), ("orvale:cyan_dye", 1)],
    ),
    makes(
        "light_blue_glass",
        "Light Blue Glass",
        8,
        &[("glass", 8), ("orvale:light_blue_dye", 1)],
    ),
    makes(
        "blue_glass",
        "Blue Glass",
        8,
        &[("glass", 8), ("orvale:blue_dye", 1)],
    ),
    makes(
        "purple_glass",
        "Purple Glass",
        8,
        &[("glass", 8), ("orvale:purple_dye", 1)],
    ),
    makes(
        "magenta_glass",
        "Magenta Glass",
        8,
        &[("glass", 8), ("orvale:magenta_dye", 1)],
    ),
    makes(
        "pink_glass",
        "Pink Glass",
        8,
        &[("glass", 8), ("orvale:pink_dye", 1)],
    ),
    // Stone and earth.
    makes("sandstone", "Sandstone", 1, &[("sand", 4)]),
    makes("red_sandstone", "Red Sandstone", 1, &[("red_sand", 4)]),
    makes(
        "mossy_cobble",
        "Mossy Cobble",
        4,
        &[("cobble", 4), ("orvale:sap", 1)],
    ),
    makes(
        "dark_brick",
        "Dark Brick",
        4,
        &[("brick", 4), ("orvale:coal", 1)],
    ),
    makes("tile", "Tiles", 2, &[("brick", 2)]),
    makes("whitewash", "Whitewash", 4, &[("clay", 2), ("sand", 2)]),
    makes(
        "packed_earth",
        "Packed Earth",
        2,
        &[("dirt", 2), ("clay", 1)],
    ),
    makes(
        "coarse_dirt",
        "Coarse Dirt",
        4,
        &[("dirt", 2), ("gravel", 2)],
    ),
    makes("path", "Path", 2, &[("packed_earth", 2)]),
    alt(
        "cobble_from_pebbles",
        "cobble",
        "Cobble",
        1,
        &[("pebble", 4)],
    ),
    makes("glow_stone", "Glow Stone", 1, &[("orvale:gem_dust", 4)]),
    makes(
        "furnace",
        "Furnace",
        1,
        &[("cobble", 8), ("orvale:coal", 1)],
    ),
    // Wood.
    makes("dark_plank", "Dark Plank", 4, &[("stripped_trunk", 1)]),
    makes(
        "timber_frame",
        "Timber Frame",
        2,
        &[("plank", 2), ("orvale:stick", 2)],
    ),
    makes("thatch", "Thatch", 2, &[("orvale:wheat", 4)]),
    // A second way to a lantern: coal for the flame and an iron frame, as mods add.
    alt(
        "lantern_iron",
        "lantern",
        "Lantern",
        2,
        &[("orvale:iron_bars", 1), ("orvale:coal", 1), ("glass", 1)],
    ),
    // The chain (16 Dec 2026): iron links that hang a lantern (`chains.rs`).
    makes("chain", "Chain", 3, &[("orvale:iron_ingot", 1)]),
    // Farming.
    makes(
        "orvale:wheat_seeds",
        "Wheat Seeds",
        2,
        &[("orvale:wheat", 1)],
    ),
    alt(
        "fertilizer_peat",
        "orvale:fertilizer",
        "Fertilizer",
        3,
        &[("peat", 1)],
    ),
    // Bone: ground to meal (a fertilizer that also coaxes flowers), and pressed into blocks that grind back.
    makes("orvale:bone_meal", "Bone Meal", 3, &[("orvale:bone", 1)]),
    makes(
        "orvale:barley_seeds",
        "Barley Seeds",
        2,
        &[("orvale:barley", 1)],
    ),
    makes("orvale:rice_seeds", "Rice Seeds", 2, &[("orvale:rice", 1)]),
    makes("orvale:corn_seeds", "Corn Seeds", 2, &[("orvale:corn", 1)]),
    makes(
        "orvale:onion_seeds",
        "Onion Seeds",
        2,
        &[("orvale:onion", 1)],
    ),
    // Bread (16 Dec 2026): three flour of one kind bake into that loaf at the grid.
    makes(
        "orvale:wheat_bread",
        "Wheat Bread",
        1,
        &[("orvale:wheat_flour", 3)],
    ),
    makes(
        "orvale:barley_bread",
        "Barley Bread",
        1,
        &[("orvale:barley_flour", 3)],
    ),
    // Wheat sweets (17 Dec 2026): a pretzel is two flour baked into two; a honey biscuit is flour and honeycomb baked
    // into four; a cherry pie is a block you put on the floor and eat slice by slice (`cake`).
    makes(
        "orvale:wheat_pretzel",
        "Wheat Pretzel",
        2,
        &[("orvale:wheat_flour", 2)],
    ),
    makes(
        "orvale:honey_biscuit",
        "Honey Biscuit",
        4,
        &[("orvale:wheat_flour", 2), ("orvale:honeycomb", 1)],
    ),
    makes(
        "cherry_pie",
        "Cherry Pie",
        1,
        &[
            ("orvale:wheat_flour", 3),
            ("orvale:cherry", 4),
            ("orvale:sap", 1),
        ],
    ),
    // Golden carrot (17 Dec 2026): a carrot gilded with a gold ingot.
    makes(
        "orvale:golden_carrot",
        "Golden Carrot",
        1,
        &[("orvale:carrot", 1), ("orvale:gold_ingot", 1)],
    ),
    // Carrot cake (17 Dec 2026): a block you put on the floor and eat slice by slice (`cake`). Flour for the sponge,
    // carrots, an egg to bind it and sap to sweeten it.
    makes(
        "carrot_cake",
        "Carrot Cake",
        1,
        &[
            ("orvale:wheat_flour", 3),
            ("orvale:carrot", 3),
            ("orvale:egg", 1),
            ("orvale:sap", 1),
        ],
    ),
    // The Garden's blocks (18 Dec 2026, `garden_blocks`): fixtures a farm is built from.
    makes(
        "sprinkler",
        "Sprinkler",
        1,
        &[("orvale:iron_ingot", 3), ("orvale:stick", 1)],
    ),
    makes(
        "scarecrow",
        "Scarecrow",
        1,
        &[("hay_bale", 1), ("orvale:stick", 3)],
    ),
    makes(
        "trellis",
        "Trellis",
        2,
        &[("orvale:stick", 6), ("orvale:sap", 1)],
    ),
    makes("hedge", "Hedge", 2, &[("grass", 4), ("orvale:sap", 1)]),
    makes(
        "plank_bridge",
        "Plank Bridge",
        4,
        &[("plank", 3), ("orvale:stick", 2)],
    ),
    makes(
        "compost_heap",
        "Compost Heap",
        1,
        &[("plank", 4), ("dirt", 2), ("grass", 2)],
    ),
    makes(
        "seed_bin",
        "Seed Bin",
        1,
        &[("plank", 5), ("orvale:wheat_seeds", 2)],
    ),
    makes(
        "rich_soil",
        "Rich Soil",
        2,
        &[
            ("dirt", 2),
            ("orvale:bone_meal", 2),
            ("orvale:fertilizer", 1),
        ],
    ),
    // Garden batch 2 (18 Dec 2026). Boulder, stump, bramble patch, old trellis and sunflower stalk are wild props you
    // clear: no recipe.
    makes(
        "garden_wicket",
        "Garden Wicket",
        1,
        &[("plank", 3), ("orvale:stick", 3), ("orvale:sap", 1)],
    ),
    makes(
        "irrigation_channel",
        "Irrigation Channel",
        2,
        &[("stone", 3), ("glass_pane", 2), ("orvale:iron_ingot", 1)],
    ),
    makes(
        "shipping_crate",
        "Shipping Crate",
        1,
        &[("plank", 6), ("orvale:iron_ingot", 1)],
    ),
    makes(
        "bookshelf",
        "Bookshelf",
        1,
        &[("plank", 6), ("orvale:paper", 3)],
    ),
    makes(
        "sundial",
        "Sundial",
        1,
        &[("stone", 5), ("orvale:iron_ingot", 1)],
    ),
    makes(
        "bloom_lamp",
        "Bloom Lamp",
        1,
        &[
            ("orvale:gem_dust", 1),
            ("sunflower", 1),
            ("orvale:stick", 1),
        ],
    ),
    // Bales (14 Dec 2026): nine sheaves pack into a bale, and a bale breaks back into nine. Barley straw thatches too.
    makes("hay_bale", "Hay Bale", 1, &[("orvale:wheat", 9)]),
    alt(
        "wheat_from_bale",
        "orvale:wheat",
        "Wheat",
        9,
        &[("hay_bale", 1)],
    ),
    makes("barley_bale", "Barley Bale", 1, &[("orvale:barley", 9)]),
    alt(
        "barley_from_bale",
        "orvale:barley",
        "Barley",
        9,
        &[("barley_bale", 1)],
    ),
    // The barrel (a chest's cousin, its hatch faces the player) and the ladder (climb a wall of blocks), 15 Dec 2026.
    makes("barrel", "Barrel", 1, &[("plank", 6), ("orvale:stick", 2)]),
    makes("ladder", "Ladder", 3, &[("orvale:stick", 6)]),
    // The cooking stations (15 Dec 2026): they only stand, face the player and break for now (`cooking.rs`).
    makes(
        "cutting_board",
        "Cutting Board",
        1,
        &[("plank", 2), ("orvale:stick", 1)],
    ),
    makes("smoker", "Smoker", 1, &[("plank", 6), ("furnace", 1)]),
    // The villager job blocks (15 Dec 2026, `villagers::stations`): a villager claims one as its workplace.
    makes(
        "compost_bin",
        "Compost Bin",
        1,
        &[("plank", 5), ("dirt", 2)],
    ),
    makes(
        "whetwheel",
        "Whetwheel",
        1,
        &[("stone", 3), ("plank", 2), ("orvale:stick", 2)],
    ),
    makes(
        "lectern",
        "Lectern",
        1,
        &[("plank", 5), ("orvale:stick", 3)],
    ),
    makes("loom", "Loom", 1, &[("plank", 4), ("orvale:wool", 2)]),
    makes(
        "fletching_bench",
        "Fletching Bench",
        1,
        &[("plank", 4), ("orvale:stick", 4)],
    ),
    makes(
        "stone_saw",
        "Stone Saw",
        1,
        &[("stone", 2), ("glass", 1), ("orvale:sap", 1)],
    ),
    makes(
        "map_table",
        "Map Table",
        1,
        &[("plank", 4), ("glass_pane", 1)],
    ),
    makes(
        "blast_furnace",
        "Blast Furnace",
        1,
        &[("furnace", 1), ("orvale:iron_ingot", 5), ("stone", 3)],
    ),
    // Storage blocks (15 Dec 2026): nine of an item pack into a block, and a block breaks back into nine.
    makes(
        "iron_bars_block",
        "Iron Bars Block",
        1,
        &[("orvale:iron_bars", 9)],
    ),
    alt(
        "iron_bars_from_iron_bars_block",
        "orvale:iron_bars",
        "Iron Bars",
        9,
        &[("iron_bars_block", 1)],
    ),
    makes("iron_block", "Iron Block", 1, &[("orvale:iron_ingot", 9)]),
    alt(
        "iron_ingot_from_iron_block",
        "orvale:iron_ingot",
        "Iron Ingot",
        9,
        &[("iron_block", 1)],
    ),
    makes(
        "gold_bars_block",
        "Gold Bars Block",
        1,
        &[("orvale:gold_bars", 9)],
    ),
    alt(
        "gold_bars_from_gold_bars_block",
        "orvale:gold_bars",
        "Gold Bars",
        9,
        &[("gold_bars_block", 1)],
    ),
    makes("gold_block", "Gold Block", 1, &[("orvale:gold_ingot", 9)]),
    alt(
        "gold_ingot_from_gold_block",
        "orvale:gold_ingot",
        "Gold Ingot",
        9,
        &[("gold_block", 1)],
    ),
    makes("coal_block", "Coal Block", 1, &[("orvale:coal", 9)]),
    alt(
        "coal_from_coal_block",
        "orvale:coal",
        "Coal",
        9,
        &[("coal_block", 1)],
    ),
    makes(
        "lapis_block",
        "Lapis Block",
        1,
        &[("orvale:lapis_lazuli", 9)],
    ),
    alt(
        "lapis_lazuli_from_lapis_block",
        "orvale:lapis_lazuli",
        "Lapis Lazuli",
        9,
        &[("lapis_block", 1)],
    ),
    makes(
        "redspark_block",
        "Redspark Block",
        1,
        &[("orvale:redspark_dust", 9)],
    ),
    alt(
        "redspark_dust_from_redspark_block",
        "orvale:redspark_dust",
        "Redspark",
        9,
        &[("redspark_block", 1)],
    ),
    makes(
        "diamond_block",
        "Diamond Block",
        1,
        &[("orvale:diamond", 9)],
    ),
    alt(
        "diamond_from_diamond_block",
        "orvale:diamond",
        "Diamond",
        9,
        &[("diamond_block", 1)],
    ),
    makes(
        "emerald_block",
        "Emerald Block",
        1,
        &[("orvale:emerald", 9)],
    ),
    alt(
        "emerald_from_emerald_block",
        "orvale:emerald",
        "Emerald",
        9,
        &[("emerald_block", 1)],
    ),
    makes(
        "sunbrass_block",
        "Sunbrass Block",
        1,
        &[("orvale:sunbrass_ingot", 9)],
    ),
    alt(
        "sunbrass_ingot_from_sunbrass_block",
        "orvale:sunbrass_ingot",
        "Sunbrass Ingot",
        9,
        &[("sunbrass_block", 1)],
    ),
    makes(
        "azure_steel_block",
        "Azure Steel Block",
        1,
        &[("orvale:azure_steel_ingot", 9)],
    ),
    alt(
        "azure_steel_ingot_from_azure_steel_block",
        "orvale:azure_steel_ingot",
        "Azure Steel Ingot",
        9,
        &[("azure_steel_block", 1)],
    ),
    makes(
        "glow_steel_block",
        "Glow Steel Block",
        1,
        &[("orvale:glow_steel_ingot", 9)],
    ),
    alt(
        "glow_steel_ingot_from_glow_steel_block",
        "orvale:glow_steel_ingot",
        "Glow Steel Ingot",
        9,
        &[("glow_steel_block", 1)],
    ),
    makes(
        "rime_diamond_block",
        "Rime Diamond Block",
        1,
        &[("orvale:rime_diamond_ingot", 9)],
    ),
    alt(
        "rime_diamond_ingot_from_rime_diamond_block",
        "orvale:rime_diamond_ingot",
        "Rime Diamond Ingot",
        9,
        &[("rime_diamond_block", 1)],
    ),
    makes(
        "verdant_block",
        "Verdant Block",
        1,
        &[("orvale:verdant_ingot", 9)],
    ),
    alt(
        "verdant_ingot_from_verdant_block",
        "orvale:verdant_ingot",
        "Verdant Ingot",
        9,
        &[("verdant_block", 1)],
    ),
    alt(
        "thatch_barley",
        "thatch",
        "Thatch",
        2,
        &[("orvale:barley", 4)],
    ),
    makes("bone_block", "Bone Block", 1, &[("orvale:bone_meal", 9)]),
    alt(
        "bone_meal_from_block",
        "orvale:bone_meal",
        "Bone Meal",
        9,
        &[("bone_block", 1)],
    ),
];

/// A recipe that makes `count` of `key`, under the output's own key.
const fn makes(
    key: &'static str,
    name: &'static str,
    count: u32,
    ingredients: &'static [Cost],
) -> Recipe {
    alt(key, key, name, count, ingredients)
}

/// A recipe under a key of its own that makes `count` of `output`: a second way to an item another recipe makes
/// (`lantern_iron` makes `lantern`). Recipe keys are unique; outputs need not be.
const fn alt(
    key: &'static str,
    output: &'static str,
    name: &'static str,
    count: u32,
    ingredients: &'static [Cost],
) -> Recipe {
    Recipe {
        key,
        name,
        makes: Makes::Items { key: output, count },
        ingredients,
    }
}

/// What each action yields per press, before the judge's multiplier. Actions not listed yield nothing yet.
pub const YIELDS: &[(Action, &str)] = &[(Action::Chop, "orvale:oak_log")];

pub fn material(key: &str) -> Option<&'static MaterialDef> {
    MATERIALS.iter().find(|m| same_key(m.key, key))
}

pub fn stat_index(key: &str) -> Option<usize> {
    STATS.iter().position(|s| s.key == key)
}

pub fn item(key: &str) -> Option<&'static ItemDef> {
    ITEMS.iter().find(|i| same_key(i.key, key))
}

pub fn prefix(key: &str) -> Option<&'static Prefix> {
    PREFIXES.iter().find(|p| same_key(p.key, key))
}

pub fn yield_for(action: Action) -> Option<&'static str> {
    YIELDS
        .iter()
        .find(|(a, _)| *a == action)
        .map(|(_, key)| *key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::item::Gear;
    use std::collections::HashSet;

    fn unique<'a>(keys: impl Iterator<Item = &'a str>) -> bool {
        let mut seen = HashSet::new();
        keys.into_iter().all(|k| seen.insert(k))
    }

    #[test]
    fn keys_are_unique_within_each_table() {
        assert!(unique(MATERIALS.iter().map(|m| m.key)));
        assert!(unique(STATS.iter().map(|s| s.key)));
        assert!(unique(ITEMS.iter().map(|i| i.key)));
        assert!(unique(PREFIXES.iter().map(|p| p.key)));
    }

    #[test]
    fn every_recipe_and_yield_names_a_real_material() {
        let costs = ITEMS
            .iter()
            .flat_map(|i| i.recipe.iter().chain(i.reforge_cost.iter()));
        // A cost is a material, or a block item (its key is the block's name, such as `cobble`).
        for &(key, _) in costs {
            assert!(
                material(key).is_some()
                    || crate::gameplay::inventory::item_block(key).is_some()
                    || key == ANY_LOG,
                "unknown material {key}"
            );
        }
        for &(_, key) in YIELDS {
            assert!(material(key).is_some(), "unknown yield {key}");
        }
        for stat in STATS {
            for effect in stat.effects {
                if let Effect::EveryNthPress { drop, .. } = effect {
                    assert!(material(drop).is_some(), "unknown drop {drop}");
                }
            }
        }
    }

    #[test]
    fn every_item_effect_names_a_real_stat_or_material() {
        for item in ITEMS {
            for effect in item.effects {
                match effect {
                    Effect::StatLevels { stat, .. } => {
                        assert!(stat_index(stat).is_some(), "unknown stat {stat}")
                    }
                    Effect::EveryNthPress { drop, .. } => {
                        assert!(
                            material(drop).is_some()
                                || crate::blocks::REGISTRY.id_of(drop).is_some(),
                            "unknown drop {drop}"
                        )
                    }
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn tiers_are_one_to_eight_and_tools_have_power() {
        for item in ITEMS {
            assert!(
                (1..=8).contains(&item.tier),
                "{} has tier {}",
                item.key,
                item.tier
            );
            if let Layer::Tool(_) = item.layer {
                assert!(item.power > 0.0, "{} is a tool with no power", item.key);
            }
        }
    }

    #[test]
    fn every_stat_and_material_has_a_family_and_a_theme() {
        for family in Family::ALL {
            assert!(!family.name().is_empty());
            assert!(!family.theme().is_empty());
        }
        for stat in STATS {
            assert!(!stat.text.is_empty(), "{} has no text", stat.key);
        }
    }

    #[test]
    fn the_oak_axe_is_a_chop_tool() {
        let axe = item("orvale:oak_axe").unwrap();
        assert_eq!(axe.layer, Layer::Tool(Action::Chop));
        assert_eq!(Gear::new("orvale:oak_axe").def(), Some(axe));
    }

    #[test]
    fn there_is_one_hoe_per_tier_from_one_to_eight() {
        use terrane_core::registry::Tool;
        for tier in 1..=8u8 {
            let hoes: Vec<_> = ITEMS
                .iter()
                .filter(|i| i.layer == Layer::Break(Tool::Hoe) && i.tier == tier)
                .collect();
            assert_eq!(hoes.len(), 1, "tier {tier}");
            assert!(hoes[0].key.ends_with("_hoe"), "{}", hoes[0].key);
            assert!(hoes[0].power == 0.0, "a break tool has no press power");
        }
    }
}

#[cfg(test)]
mod axe_tier_tests {
    use super::*;

    #[test]
    fn every_tier_has_an_axe_with_more_sweep_than_the_last() {
        let mut last = 0.0;
        for t in 1..=8u8 {
            let axe = ITEMS
                .iter()
                .find(|d| d.layer == Layer::Break(Tool::Axe) && d.tier == t)
                .unwrap_or_else(|| panic!("no axe of tier {t}"));
            let sweep = crate::stats::sweep_of_tier(t);
            assert!(
                sweep > last,
                "{} sweeps no more than tier {}",
                axe.name,
                t - 1
            );
            last = sweep;
        }
    }
}
