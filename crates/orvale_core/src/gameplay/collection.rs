//! The Collections store: how many of each item the player has ever gathered, the highest tier claimed for each item,
//! and which recipes and buffs the claimed tiers have unlocked.
//!
//! Counts are lifetime. Using, crafting, selling or dropping an item does not lower its count. Items are keyed by their
//! stable key (`data::MATERIALS`), and the sets by their own keys, so a save names the same thing in every build.
//! Nothing here reads the bag: the bag is what the player holds, the store is what they have collected.
use std::collections::{BTreeMap, BTreeSet};

/// What a collection tier grants. A tier can grant any number of these. Stat rewards are permanent: they are
/// derived from the claimed tiers on every load (see `pipeline::mining_mods`), not stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reward {
    /// Unlocks a recipe, by its key (see `recipe::all`). No recipe reward is authored yet.
    Recipe(&'static str),
    /// A permanent boost, by stat key (see `MINING_STATS`), with its amount in whole percent.
    Stat { stat: &'static str, amount: u32 },
    /// Farming skill XP, granted once when the tier is claimed (a harvest pays 2 or 3, so this is a big step).
    FarmingXp(u32),
}

/// The rewards for each tier of one item's ladder, in tier order. Shorter than `COLLECTION_TIERS` means the
/// later tiers grant nothing.
pub type Ladder = &'static [&'static [Reward]];

/// A stat reward, in a const context.
pub const fn stat(stat: &'static str, amount: u32) -> Reward {
    Reward::Stat { stat, amount }
}

/// The four Mining stat keys a collection can grant. `pipeline::mining_mods` reads these.
pub const MINING_STATS: [&str; 4] = [
    "mining_speed",
    "breaking_power",
    "mining_fortune",
    "mining_fortune",
];

/// One Mining collectable: the key its count is stored under (`Profile::collections`), its name, its icon, where
/// it comes from, and its tier ladder.
pub struct MiningItem {
    pub key: &'static str,
    pub name: &'static str,
    pub sprite: &'static str,
    pub source: &'static str,
    pub ladder: Ladder,
}

/// The Mining collectables: the first ten are Nate's (7 Dec), the stones, gravel, sandstone and clay came 13 Dec. Keys are stable: other threads build on them, so do not rename one.
/// Block items (`cobble`, `sand`) are keyed by their block name; the rest are `orvale:` materials.
pub const MINING_ITEMS: &[MiningItem] = &[
    MiningItem {
        key: "cobble",
        name: "Cobblestone",
        sprite: "cobble",
        source: "Broken cobblestone blocks.",
        ladder: &[
            &[stat("mining_speed", 1)],
            &[
                stat("mining_speed", 1),
                Reward::Recipe("orvale:slate_boots"),
            ],
            &[
                stat("mining_speed", 2),
                Reward::Recipe("orvale:slate_helmet"),
            ],
            &[
                stat("mining_speed", 2),
                Reward::Recipe("orvale:slate_leggings"),
            ],
            &[
                stat("mining_speed", 3),
                Reward::Recipe("orvale:slate_chestplate"),
            ],
        ],
    },
    MiningItem {
        key: "sand",
        name: "Sand",
        sprite: "sand",
        source: "Broken sand blocks.",
        ladder: &[
            &[stat("mining_fortune", 1)],
            &[stat("mining_fortune", 1)],
            &[stat("mining_fortune", 2)],
            &[stat("mining_fortune", 2)],
            &[stat("mining_fortune", 3)],
        ],
    },
    MiningItem {
        key: "orvale:coal",
        name: "Coal",
        sprite: "coal",
        source: "Broken coal ore.",
        ladder: &[
            &[stat("breaking_power", 1)],
            &[stat("breaking_power", 1)],
            &[stat("breaking_power", 2)],
            &[stat("breaking_power", 2)],
            &[stat("breaking_power", 3)],
        ],
    },
    MiningItem {
        key: "orvale:iron_bars",
        name: "Iron Bars",
        sprite: "ingot_iron",
        source: "Broken iron ore.",
        ladder: &[
            &[stat("breaking_power", 1)],
            &[
                stat("breaking_power", 2),
                Reward::Recipe("orvale:forgeplate_boots"),
            ],
            &[
                stat("breaking_power", 2),
                Reward::Recipe("orvale:forgeplate_helmet"),
            ],
            &[
                stat("breaking_power", 3),
                Reward::Recipe("orvale:forgeplate_leggings"),
            ],
            &[
                stat("breaking_power", 3),
                Reward::Recipe("orvale:forgeplate_chestplate"),
            ],
        ],
    },
    MiningItem {
        key: "orvale:gold_bars",
        name: "Gold Bars",
        sprite: "ingot_gold",
        source: "Broken gold ore.",
        ladder: &[
            &[stat("mining_fortune", 1)],
            &[stat("mining_fortune", 1)],
            &[stat("mining_fortune", 2)],
            &[stat("mining_fortune", 2)],
            &[stat("mining_fortune", 3)],
        ],
    },
    MiningItem {
        key: "orvale:lapis_lazuli",
        name: "Lapis Lazuli",
        sprite: "lapis",
        source: "Gravel, about one in twelve.",
        ladder: &[
            &[stat("mining_fortune", 1)],
            &[stat("mining_fortune", 1)],
            &[stat("mining_fortune", 2)],
            &[stat("mining_fortune", 2)],
            &[stat("mining_fortune", 3)],
        ],
    },
    MiningItem {
        key: "orvale:gem_dust",
        name: "Glowstone Dust",
        sprite: "dust",
        source: "Glowstone, about one in three.",
        ladder: &[
            &[stat("mining_fortune", 1)],
            &[stat("mining_fortune", 1)],
            &[stat("mining_fortune", 1)],
            &[stat("mining_fortune", 2)],
            &[stat("mining_fortune", 2)],
        ],
    },
    MiningItem {
        key: "orvale:redspark_dust",
        name: "Redspark",
        sprite: "spark_dust",
        source: "Dark stone, about one in eight.",
        ladder: &[
            &[stat("mining_fortune", 1)],
            &[stat("mining_fortune", 1)],
            &[stat("mining_fortune", 2)],
            &[stat("mining_fortune", 2)],
            &[stat("mining_fortune", 3)],
        ],
    },
    MiningItem {
        key: "orvale:diamond",
        name: "Diamond",
        sprite: "diamond",
        source: "Dark stone, about one in eighty.",
        ladder: &[
            &[stat("mining_fortune", 1)],
            &[stat("mining_fortune", 1)],
            &[stat("mining_fortune", 2), stat("mining_fortune", 1)],
            &[stat("mining_fortune", 2)],
            &[stat("mining_fortune", 3), stat("mining_fortune", 2)],
        ],
    },
    MiningItem {
        key: "orvale:emerald",
        name: "Emerald",
        sprite: "emerald",
        source: "Gold ore, about one in sixty.",
        ladder: &[
            &[stat("mining_fortune", 2)],
            &[stat("mining_fortune", 2)],
            &[stat("mining_fortune", 3)],
            &[stat("mining_fortune", 3)],
            &[stat("mining_fortune", 4)],
        ],
    },
    MiningItem {
        key: "stone",
        name: "Stone",
        sprite: "stone",
        source: "Broken stone.",
        ladder: &[
            &[],
            &[stat("mining_speed", 1)],
            &[],
            &[],
            &[stat("mining_speed", 1)],
        ],
    },
    MiningItem {
        key: "dark_stone",
        name: "Dark Stone",
        sprite: "dark_stone",
        source: "Broken dark stone.",
        ladder: &[
            &[],
            &[stat("mining_speed", 1)],
            &[],
            &[],
            &[stat("mining_speed", 1)],
        ],
    },
    MiningItem {
        key: "granite",
        name: "Granite",
        sprite: "granite",
        source: "Broken granite.",
        ladder: &[
            &[],
            &[stat("mining_fortune", 1)],
            &[],
            &[],
            &[stat("mining_fortune", 1)],
        ],
    },
    MiningItem {
        key: "diorite",
        name: "Diorite",
        sprite: "diorite",
        source: "Broken diorite.",
        ladder: &[
            &[],
            &[stat("mining_fortune", 1)],
            &[],
            &[],
            &[stat("mining_fortune", 1)],
        ],
    },
    MiningItem {
        key: "andesite",
        name: "Andesite",
        sprite: "andesite",
        source: "Broken andesite.",
        ladder: &[
            &[],
            &[stat("breaking_power", 1)],
            &[],
            &[],
            &[stat("breaking_power", 1)],
        ],
    },
    MiningItem {
        key: "slate",
        name: "Slate",
        sprite: "slate",
        source: "Broken slate.",
        ladder: &[
            &[],
            &[stat("breaking_power", 1)],
            &[],
            &[],
            &[stat("breaking_power", 1)],
        ],
    },
    MiningItem {
        key: "calcite",
        name: "Calcite",
        sprite: "calcite",
        source: "Broken calcite.",
        ladder: &[
            &[],
            &[stat("mining_fortune", 1)],
            &[],
            &[],
            &[stat("mining_fortune", 1)],
        ],
    },
    MiningItem {
        key: "glow_stone",
        name: "Glow Stone",
        sprite: "glow_stone",
        source: "Broken glow stone.",
        ladder: &[
            &[],
            &[stat("mining_fortune", 1)],
            &[],
            &[],
            &[stat("mining_fortune", 1)],
        ],
    },
    MiningItem {
        key: "gravel",
        name: "Gravel",
        sprite: "gravel",
        source: "Dug gravel.",
        ladder: &[
            &[],
            &[stat("mining_speed", 1)],
            &[],
            &[],
            &[stat("mining_speed", 1)],
        ],
    },
    MiningItem {
        key: "sandstone",
        name: "Sandstone",
        sprite: "sandstone",
        source: "Broken sandstone.",
        ladder: &[
            &[],
            &[stat("mining_speed", 1)],
            &[],
            &[],
            &[stat("mining_speed", 1)],
        ],
    },
    MiningItem {
        key: "clay",
        name: "Clay",
        sprite: "clay",
        source: "Dug clay.",
        ladder: &[
            &[],
            &[stat("mining_speed", 1)],
            &[],
            &[],
            &[stat("mining_speed", 1)],
        ],
    },
];

/// A collectable that belongs to a skill other than Mining (or to Special): a real item, its source and its ladder.
/// `skill` is a category key (`foraging`, `farming`, `fishing`, `special`).
pub struct SkillItem {
    pub skill: &'static str,
    pub key: &'static str,
    pub name: &'static str,
    pub source: &'static str,
    pub ladder: Ladder,
}

const fn recipe(key: &'static str) -> Reward {
    Reward::Recipe(key)
}

/// The non-Mining collectables (Nate, 10 Dec: five milestones each). Every key is a real item (`creative::stack_for`
/// resolves it). The ladder holds only what is specific to the skill: milestone 1's +5 Health and milestone 3's
/// +1 Intelligence come from `rewards_at` for every item.
pub const SKILL_ITEMS: &[SkillItem] = &[
    SkillItem {
        skill: "foraging",
        key: "orvale:oak_log",
        name: "Oak Log",
        source: "Chopped from trunks.",
        ladder: &[
            &[],
            &[],
            &[],
            &[recipe("orvale:hearth_cloak")],
            &[stat("chop_power", 1)],
        ],
    },
    SkillItem {
        skill: "foraging",
        key: "orvale:sap",
        name: "Sap",
        source: "Leaves, about one in four.",
        ladder: &[
            &[],
            &[stat("foraging_fortune", 1)],
            &[],
            &[stat("foraging_fortune", 2), recipe("orvale:seedling_charm")],
            &[stat("foraging_fortune", 3)],
        ],
    },
    SkillItem {
        skill: "foraging",
        key: "oak_sapling",
        name: "Sapling",
        source: "Leaves, now and then.",
        ladder: &[
            &[],
            &[stat("foraging_fortune", 1)],
            &[],
            &[stat("foraging_fortune", 2)],
            &[
                stat("foraging_fortune", 3),
                recipe("orvale:sunbrass_helmet"),
            ],
        ],
    },
    SkillItem {
        skill: "farming",
        key: "orvale:wheat_seeds",
        name: "Wheat Seeds",
        source: "Ripe wheat, one to three.",
        ladder: &[
            &[stat("farming_fortune", 1)],
            &[recipe("orvale:barley_seeds")],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 2), recipe("orvale:azure_hoe")],
        ],
    },
    SkillItem {
        skill: "farming",
        key: "orvale:wool",
        name: "Wool",
        source: "Shorn from sheep, or dropped when one is hunted.",
        ladder: &[
            &[],
            &[stat("farming_fortune", 1)],
            &[],
            &[stat("farming_fortune", 2), recipe("orvale:verdant_helmet")],
            &[
                stat("farming_fortune", 3),
                recipe("orvale:verdant_chestplate"),
            ],
        ],
    },
    SkillItem {
        skill: "farming",
        key: "orvale:honeycomb",
        name: "Honeycomb",
        source: "Cut from the hives.",
        ladder: &[
            &[],
            &[stat("farming_fortune", 1)],
            &[],
            &[stat("farming_fortune", 2)],
            &[stat("farming_fortune", 3)],
        ],
    },
    SkillItem {
        skill: "fishing",
        key: "orvale:pearl",
        name: "Pearl",
        source: "Pulled from the cove.",
        ladder: &[
            &[],
            &[stat("fishing_speed", 1)],
            &[],
            &[stat("fishing_speed", 2), recipe("orvale:azure_boots")],
            &[stat("fishing_speed", 3), recipe("orvale:azure_helmet")],
        ],
    },
    SkillItem {
        skill: "fishing",
        key: "orvale:raw_carp",
        name: "Meadow Carp",
        source: "Caught with a rod in meadow, steppe and marsh water.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "fishing",
        key: "orvale:cooked_carp",
        name: "Cooked Carp",
        source: "Raw carp, cooked in a furnace.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "fishing",
        key: "orvale:raw_perch",
        name: "Amber Perch",
        source: "Caught with a rod in forest, autumn and meadow water.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "fishing",
        key: "orvale:cooked_perch",
        name: "Cooked Perch",
        source: "Raw perch, cooked in a furnace.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "fishing",
        key: "orvale:raw_trout",
        name: "Brook Trout",
        source: "Caught with a rod in forest, pine and highland streams.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "fishing",
        key: "orvale:cooked_trout",
        name: "Cooked Trout",
        source: "Raw trout, cooked in a furnace.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "fishing",
        key: "orvale:raw_char",
        name: "Frost Char",
        source: "Caught with a rod in cold water: pine woods, snow and highland.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "fishing",
        key: "orvale:cooked_char",
        name: "Cooked Char",
        source: "Raw char, cooked in a furnace.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "fishing",
        key: "orvale:raw_catfish",
        name: "Dune Catfish",
        source: "Caught with a rod in desert pools, steppe and marsh.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "fishing",
        key: "orvale:cooked_catfish",
        name: "Cooked Catfish",
        source: "Raw catfish, cooked in a furnace.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "fishing",
        key: "orvale:raw_pike",
        name: "Reed Pike",
        source: "Caught with a rod in marsh and autumn water.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "fishing",
        key: "orvale:cooked_pike",
        name: "Cooked Pike",
        source: "Raw pike, cooked in a furnace.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "fishing",
        key: "orvale:raw_cod",
        name: "Dusk Cod",
        source: "Caught with a rod in the sea and its beaches.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "fishing",
        key: "orvale:cooked_cod",
        name: "Cooked Cod",
        source: "Raw cod, cooked in a furnace.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "fishing",
        key: "orvale:raw_bream",
        name: "Sunset Bream",
        source: "Caught with a rod in the sea and its beaches.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "fishing",
        key: "orvale:cooked_bream",
        name: "Cooked Bream",
        source: "Raw bream, cooked in a furnace.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "combat",
        key: "orvale:hide",
        name: "Hide",
        source: "Taken from deer and hares.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "combat",
        key: "orvale:antler",
        name: "Antler",
        source: "Shed by the deer of pine woods and highlands.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "combat",
        key: "orvale:rotting_flesh",
        name: "Rotting Flesh",
        source: "Dropped by zombies.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "combat",
        key: "orvale:tattered_cloth",
        name: "Tattered Cloth",
        source: "Torn from zombies' clothes.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "combat",
        key: "orvale:bone",
        name: "Bone",
        source: "Dropped by skeletons.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "combat",
        key: "orvale:fox_tail",
        name: "Fox Tail",
        source: "Taken from foxes.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "mining",
        key: "orvale:flint",
        name: "Flint",
        source: "Found in broken gravel, about one in four.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "foraging",
        key: "orvale:feather",
        name: "Feather",
        source: "Shed by birds startled into flight.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "combat",
        key: "orvale:raw_venison",
        name: "Raw Venison",
        source: "Cut from a deer.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "combat",
        key: "orvale:cooked_venison",
        name: "Cooked Venison",
        source: "Raw venison, cooked in a furnace.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "combat",
        key: "orvale:raw_rabbit",
        name: "Raw Rabbit",
        source: "Cut from a hare.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "combat",
        key: "orvale:cooked_rabbit",
        name: "Cooked Rabbit",
        source: "Raw rabbit, cooked in a furnace.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "combat",
        key: "orvale:raw_chicken",
        name: "Raw Chicken",
        source: "Cut from a chicken.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "combat",
        key: "orvale:cooked_chicken",
        name: "Cooked Chicken",
        source: "Raw chicken, cooked in a furnace.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "farming",
        key: "orvale:raw_mutton",
        name: "Raw Mutton",
        source: "Cut from a sheep.",
        ladder: &[
            &[],
            &[stat("farming_fortune", 1)],
            &[],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "combat",
        key: "orvale:cooked_mutton",
        name: "Cooked Mutton",
        source: "Raw mutton, cooked in a furnace.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "combat",
        key: "orvale:raw_pork",
        name: "Raw Pork",
        source: "Cut from a pig.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "combat",
        key: "orvale:cooked_pork",
        name: "Cooked Pork",
        source: "Raw pork, cooked in a furnace.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "combat",
        key: "orvale:egg",
        name: "Egg",
        source: "Sometimes laid when a chicken is struck down.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "special",
        key: "orvale:ember",
        name: "Ember",
        source: "A rare drop from zombies and skeletons of Lv. 10 and up.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "foraging",
        key: "birch",
        name: "Birch Log",
        source: "Chopped from trunks.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "foraging",
        key: "spruce_log",
        name: "Spruce Log",
        source: "Chopped from trunks.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "foraging",
        key: "maple_log",
        name: "Maple Log",
        source: "Chopped from trunks.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "foraging",
        key: "cherry_log",
        name: "Cherry Log",
        source: "Chopped from trunks.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "foraging",
        key: "acacia_log",
        name: "Acacia Log",
        source: "Chopped from trunks.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "foraging",
        key: "willow_log",
        name: "Willow Log",
        source: "Chopped from trunks.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "foraging",
        key: "palm_log",
        name: "Palm Log",
        source: "Chopped from trunks.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
    SkillItem {
        skill: "foraging",
        key: "mushroom",
        name: "Mushroom",
        source: "Picked from the forest floor.",
        ladder: &[
            &[],
            &[stat("foraging_fortune", 1)],
            &[],
            &[],
            &[stat("foraging_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "foraging",
        key: "moss_block",
        name: "Moss Block",
        source: "Dug from mossy ground.",
        ladder: &[
            &[],
            &[stat("foraging_fortune", 1)],
            &[],
            &[],
            &[stat("foraging_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "foraging",
        key: "flower_yellow",
        name: "Buttercup",
        source: "Picked wild. Each one also makes a dye.",
        ladder: &[
            &[],
            &[stat("foraging_fortune", 1)],
            &[],
            &[],
            &[stat("foraging_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "foraging",
        key: "flower_blue",
        name: "Cornflower",
        source: "Picked wild. Each one also makes a dye.",
        ladder: &[
            &[],
            &[stat("foraging_fortune", 1)],
            &[],
            &[],
            &[stat("foraging_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "foraging",
        key: "poppy",
        name: "Poppy",
        source: "Picked wild. Each one also makes a dye.",
        ladder: &[
            &[],
            &[stat("foraging_fortune", 1)],
            &[],
            &[],
            &[stat("foraging_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "foraging",
        key: "rose",
        name: "Rose",
        source: "Picked wild. Each one also makes a dye.",
        ladder: &[
            &[],
            &[stat("foraging_fortune", 1)],
            &[],
            &[],
            &[stat("foraging_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "foraging",
        key: "daisy_white",
        name: "White Daisy",
        source: "Picked wild. Each one also makes a dye.",
        ladder: &[
            &[],
            &[stat("foraging_fortune", 1)],
            &[],
            &[],
            &[stat("foraging_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "foraging",
        key: "daisy_pink",
        name: "Pink Daisy",
        source: "Picked wild. Each one also makes a dye.",
        ladder: &[
            &[],
            &[stat("foraging_fortune", 1)],
            &[],
            &[],
            &[stat("foraging_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "foraging",
        key: "aster",
        name: "Aster",
        source: "Picked wild. Each one also makes a dye.",
        ladder: &[
            &[],
            &[stat("foraging_fortune", 1)],
            &[],
            &[],
            &[stat("foraging_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "foraging",
        key: "poppy_orange",
        name: "Orange Poppy",
        source: "Picked wild. Each one also makes a dye.",
        ladder: &[
            &[],
            &[stat("foraging_fortune", 1)],
            &[],
            &[],
            &[stat("foraging_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "foraging",
        key: "heather",
        name: "Heather",
        source: "Picked wild. Each one also makes a dye.",
        ladder: &[
            &[],
            &[stat("foraging_fortune", 1)],
            &[],
            &[],
            &[stat("foraging_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "foraging",
        key: "marigold",
        name: "Marigold",
        source: "Picked wild. Each one also makes a dye.",
        ladder: &[
            &[],
            &[stat("foraging_fortune", 1)],
            &[],
            &[],
            &[stat("foraging_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "foraging",
        key: "sunflower",
        name: "Sunflower",
        source: "Picked wild. Each one also makes a dye.",
        ladder: &[
            &[],
            &[stat("foraging_fortune", 1)],
            &[],
            &[],
            &[stat("foraging_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "foraging",
        key: "lavender",
        name: "Lavender",
        source: "Picked wild. Each one also makes a dye.",
        ladder: &[
            &[],
            &[stat("foraging_fortune", 1)],
            &[],
            &[],
            &[stat("foraging_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "foraging",
        key: "foxglove",
        name: "Foxglove",
        source: "Picked wild. Each one also makes a dye.",
        ladder: &[
            &[],
            &[stat("foraging_fortune", 1)],
            &[],
            &[],
            &[stat("foraging_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "foraging",
        key: "clover",
        name: "Clover",
        source: "Picked wild. Each one also makes a dye.",
        ladder: &[
            &[],
            &[stat("foraging_fortune", 1)],
            &[],
            &[],
            &[stat("foraging_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "foraging",
        key: "yarrow",
        name: "Yarrow",
        source: "Picked wild. Each one also makes a dye.",
        ladder: &[
            &[],
            &[stat("foraging_fortune", 1)],
            &[],
            &[],
            &[stat("foraging_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "foraging",
        key: "bluebell",
        name: "Bluebell",
        source: "Picked wild. Each one also makes a dye.",
        ladder: &[
            &[],
            &[stat("foraging_fortune", 1)],
            &[],
            &[],
            &[stat("foraging_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "farming",
        key: "orvale:wheat",
        name: "Wheat",
        source: "Cut ripe from the field.",
        ladder: &[
            &[recipe("thatch")],
            &[stat("farming_fortune", 1)],
            &[recipe("orvale:wheat_bread")],
            &[recipe("hay_bale")],
            &[stat("farming_fortune", 1), recipe("orvale:wheat_pretzel")],
            &[stat("farming_fortune", 1), recipe("wheat_from_bale")],
            &[recipe("orvale:honey_biscuit")],
            &[stat("farming_fortune", 1)],
            &[recipe("orvale:verdant_hoe")],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "farming",
        key: "orvale:barley",
        name: "Barley",
        source: "Cut ripe from the field.",
        ladder: &[
            &[recipe("orvale:barley_seeds")],
            &[stat("farming_fortune", 1)],
            &[recipe("orvale:barley_bread")],
            &[recipe("barley_bale")],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1), recipe("barley_from_bale")],
            &[recipe("thatch_barley")],
            &[stat("farming_fortune", 1)],
            &[recipe("orvale:sunbrass_hoe")],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "farming",
        key: "orvale:rice",
        name: "Rice",
        source: "Cut ripe from the paddy.",
        ladder: &[
            &[recipe("orvale:rice_seeds")],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "farming",
        key: "orvale:corn",
        name: "Corn",
        source: "Cut ripe from the stalk.",
        ladder: &[
            &[recipe("orvale:corn_seeds")],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "farming",
        key: "orvale:cherry",
        name: "Cherry",
        source: "Picked from cherry bushes.",
        ladder: &[
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "farming",
        key: "orvale:onion",
        name: "Onion",
        source: "Pulled ripe from the row.",
        ladder: &[
            &[recipe("orvale:onion_seeds")],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "farming",
        key: "orvale:apple",
        name: "Apple",
        source: "Shaken from orchard trees.",
        ladder: &[
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "farming",
        key: "orvale:pear",
        name: "Pear",
        source: "Shaken from orchard trees.",
        ladder: &[
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "farming",
        key: "orvale:carrot",
        name: "Carrot",
        source: "Pulled ripe from the field.",
        ladder: &[
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 2)],
            &[Reward::FarmingXp(10000)],
        ],
    },
    SkillItem {
        skill: "farming",
        key: "orvale:potato",
        name: "Potato",
        source: "Dug ripe from the field.",
        ladder: &[
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 2)],
            &[Reward::FarmingXp(10000)],
        ],
    },
    SkillItem {
        skill: "farming",
        key: "dirt",
        name: "Dirt",
        source: "Dug, or turned over by the hoe.",
        ladder: &[
            &[],
            &[stat("farming_fortune", 1)],
            &[],
            &[],
            &[stat("farming_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "farming",
        key: "cactus",
        name: "Cactus",
        source: "Cut from the desert sand.",
        ladder: &[
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[Reward::FarmingXp(5000)],
        ],
    },
    SkillItem {
        skill: "farming",
        key: "sugarcane",
        name: "Sugarcane",
        source: "Cut from the shores, where it grows beside water.",
        ladder: &[
            &[stat("farming_fortune", 1)],
            &[recipe("orvale:paper")],
            &[Reward::FarmingXp(500)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 1)],
            &[Reward::FarmingXp(10000)],
            &[stat("farming_fortune", 1)],
            &[stat("farming_fortune", 2)],
        ],
    },
    SkillItem {
        skill: "farming",
        key: "orvale:paper",
        name: "Paper",
        source: "Pressed from sugarcane.",
        ladder: &[&[], &[], &[], &[], &[]],
    },
];

/// The name and ladder of any collectable, by key.
pub fn ladder_for(key: &str) -> Option<(&'static str, Ladder)> {
    MINING_ITEMS
        .iter()
        .find(|i| i.key == key)
        .map(|i| (i.name, i.ladder))
        .or_else(|| {
            SKILL_ITEMS
                .iter()
                .find(|i| i.key == key)
                .map(|i| (i.name, i.ladder))
        })
}

/// Everything milestone `index` (0 for the first) grants: +5 Health at the first, +1 Intelligence at the third, for
/// every item, then what the item's own ladder adds.
pub fn rewards_at(key: &str, index: usize) -> Vec<Reward> {
    let mut out = Vec::new();
    match index {
        0 => out.push(stat("health", 5)),
        2 => out.push(stat("intelligence", 1)),
        _ => {}
    }
    if let Some((_, ladder)) = ladder_for(key) {
        out.extend(ladder.get(index).copied().unwrap_or(&[]).iter().copied());
    }
    out
}

/// Hearth XP every milestone gives, for every item (Nate, 10 Dec). Shown as a dark gray "+" and an aqua amount; the
/// Hearth Level adds it up from the milestones reached (`hub::hearth_sources`).
pub const HEARTH_XP_PER_MILESTONE: u32 = 5;

/// The counts the Farming crops need, tier by tier (Nate, 18 Dec: the reference table's numbers). Wheat is the baseline
/// for barley. Everything not listed uses `COLLECTION_TIERS`.
const WHEAT_TIERS: [u32; 11] = [
    50, 100, 250, 500, 1000, 2500, 10_000, 15_000, 25_000, 50_000, 100_000,
];
const CARROT_TIERS: [u32; 9] = [100, 250, 500, 1750, 5000, 10_000, 25_000, 50_000, 100_000];
const POTATO_TIERS: [u32; 9] = [100, 200, 500, 1750, 5000, 10_000, 25_000, 50_000, 100_000];
const SEED_TIERS: [u32; 7] = [50, 100, 250, 1000, 2500, 5000, 25_000];
const CANE_TIERS: [u32; 9] = [100, 250, 500, 1000, 2000, 5000, 10_000, 20_000, 50_000];
/// Raw chicken's counts in the reference; mutton has none there, so it borrows them (Nate's coordinator, 18 Dec).
const MEAT_TIERS: [u32; 10] = [
    50, 100, 250, 1000, 2500, 5000, 10_000, 25_000, 50_000, 100_000,
];
const CACTUS_TIERS: [u32; 9] = [100, 250, 500, 1000, 2500, 5000, 10_000, 25_000, 50_000];

/// The counts `key` needs for each tier. Most items use `COLLECTION_TIERS`; the Farming crops have their own.
pub fn tiers_for(key: &str) -> &'static [u32] {
    match key {
        "orvale:wheat" | "orvale:barley" | "orvale:rice" | "orvale:corn" | "orvale:cherry"
        | "orvale:onion" | "orvale:apple" | "orvale:pear" => &WHEAT_TIERS,
        "orvale:carrot" => &CARROT_TIERS,
        "orvale:potato" => &POTATO_TIERS,
        "orvale:wheat_seeds" => &SEED_TIERS,
        "sugarcane" => &CANE_TIERS,
        "cactus" => &CACTUS_TIERS,
        "orvale:raw_mutton" => &MEAT_TIERS,
        _ => &COLLECTION_TIERS,
    }
}

/// Hearth XP one tier of `key` gives: 4 for the Farming crops, 5 for everything else.
pub fn hearth_xp_for(key: &str) -> u32 {
    match key {
        "orvale:wheat" | "orvale:barley" | "orvale:rice" | "orvale:corn" | "orvale:cherry"
        | "orvale:onion" | "orvale:apple" | "orvale:pear" | "orvale:carrot" | "orvale:potato"
        | "orvale:wheat_seeds" | "sugarcane" | "cactus" | "orvale:raw_mutton" => 4,
        _ => HEARTH_XP_PER_MILESTONE,
    }
}

/// The tier `key` reaches at `count`, and the count its next tier needs (None at the top).
pub fn tier_of(key: &str, count: u32) -> (u32, Option<u32>) {
    let t = tiers_for(key);
    let reached = t.iter().filter(|&&n| count >= n).count();
    (reached as u32, t.get(reached).copied())
}

/// The count an item needs for each tier, I to V. The tier shown on a collection is how many of these it has reached.
pub const COLLECTION_TIERS: [u32; 5] = [10, 40, 150, 400, 1000];

/// The tier reached for `count`, and the count the next tier needs (None at the top).
pub fn collection_tier(count: u32) -> (u32, Option<u32>) {
    let reached = COLLECTION_TIERS.iter().filter(|&&n| count >= n).count() as u32;
    (reached, COLLECTION_TIERS.get(reached as usize).copied())
}

/// The collected counts, the claimed tiers and the unlocked recipes and buffs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Collections {
    counts: BTreeMap<String, u32>,
    /// The highest tier claimed for each item (0 = none). Claimed once; a later save never lowers it.
    claimed: BTreeMap<String, u32>,
    recipes: BTreeSet<String>,
    buffs: BTreeSet<String>,
    /// Items the player starred in the Hearthbook's recipe viewer, by key, for a quick list.
    favourites: BTreeSet<String>,
    /// Farming XP from claimed tiers, waiting for the game to add it to the skill (not saved).
    pending_xp: u64,
}

impl Collections {
    /// Lifetime count of one item. Zero for an item never gathered.
    pub fn count(&self, key: &str) -> u32 {
        self.counts.get(key).copied().unwrap_or(0)
    }

    /// The highest tier claimed for one item (0 for none).
    pub fn claimed_tier(&self, key: &str) -> u32 {
        self.claimed.get(key).copied().unwrap_or(0)
    }

    /// Adds `n` gathered of `key`. Returns the tiers newly claimed by this gain, in order, so the caller can grant
    /// their rewards. Counts saturate instead of wrapping.
    pub fn record(&mut self, key: &str, n: u32) -> Vec<u32> {
        let count = self.counts.entry(key.to_owned()).or_insert(0);
        *count = count.saturating_add(n);
        let count = *count;
        self.claim_up_to(key, count)
    }

    /// Claims every tier the counts already reach. Run after a load, so a save written before a tier existed still
    /// gets it. Returns (item, tier) for each tier newly claimed.
    pub fn settle(&mut self) -> Vec<(String, u32)> {
        let items: Vec<(String, u32)> = self.counts.iter().map(|(k, &c)| (k.clone(), c)).collect();
        let mut claimed = Vec::new();
        for (key, count) in items {
            for tier in self.claim_up_to(&key, count) {
                claimed.push((key.clone(), tier));
            }
        }
        claimed
    }

    fn claim_up_to(&mut self, key: &str, count: u32) -> Vec<u32> {
        let reached = tier_of(key, count).0;
        let mut newly = Vec::new();
        let current = self.claimed.entry(key.to_owned()).or_insert(0);
        while *current < reached {
            *current += 1;
            newly.push(*current);
        }
        newly
    }

    /// Restores one saved item: its count and claimed tier. Used by the save loader only.
    pub fn restore(&mut self, key: &str, count: u32, tier: u32) {
        if count > 0 {
            self.counts.insert(key.to_owned(), count);
        }
        if tier > 0 {
            self.claimed
                .insert(key.to_owned(), tier.min(tiers_for(key).len() as u32));
        }
    }

    /// Every item with a count or a claimed tier, in key order, for the save.
    pub fn items(&self) -> Vec<(&str, u32, u32)> {
        let mut keys: BTreeSet<&str> = self.counts.keys().map(String::as_str).collect();
        keys.extend(self.claimed.keys().map(String::as_str));
        keys.into_iter()
            .map(|k| (k, self.count(k), self.claimed_tier(k)))
            .filter(|&(_, c, t)| c > 0 || t > 0)
            .collect()
    }

    /// Queues Farming XP from a claimed tier.
    pub fn add_pending_xp(&mut self, xp: u32) {
        self.pending_xp += u64::from(xp);
    }

    /// The queued Farming XP, emptied.
    pub fn take_pending_xp(&mut self) -> u64 {
        std::mem::take(&mut self.pending_xp)
    }

    /// Unlocks a recipe. Returns false if it was already unlocked.
    pub fn unlock_recipe(&mut self, key: &str) -> bool {
        self.recipes.insert(key.to_owned())
    }

    pub fn recipe_unlocked(&self, key: &str) -> bool {
        self.recipes.contains(key)
    }

    /// Unlocks a buff. Returns false if it was already unlocked.
    pub fn unlock_buff(&mut self, key: &str) -> bool {
        self.buffs.insert(key.to_owned())
    }

    pub fn buff_unlocked(&self, key: &str) -> bool {
        self.buffs.contains(key)
    }

    /// Stars an item in the recipe viewer, or takes the star off. Returns true when it is starred now.
    pub fn toggle_favourite(&mut self, key: &str) -> bool {
        if self.favourites.remove(key) {
            false
        } else {
            self.favourites.insert(key.to_owned());
            true
        }
    }

    /// Stars an item or takes the star off, so the same request twice leaves the same list.
    pub fn set_favourite(&mut self, key: &str, on: bool) {
        if on {
            self.favourites.insert(key.to_owned());
        } else {
            self.favourites.remove(key);
        }
    }

    pub fn is_favourite(&self, key: &str) -> bool {
        self.favourites.contains(key)
    }

    /// Starred item keys, in key order.
    pub fn favourites(&self) -> impl Iterator<Item = &str> {
        self.favourites.iter().map(String::as_str)
    }

    /// Unlocked recipe keys, in key order.
    pub fn recipes(&self) -> impl Iterator<Item = &str> {
        self.recipes.iter().map(String::as_str)
    }

    /// Unlocked buff keys, in key order.
    pub fn buffs(&self) -> impl Iterator<Item = &str> {
        self.buffs.iter().map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_are_lifetime_and_claim_each_tier_once() {
        let mut c = Collections::default();
        assert_eq!(c.record("orvale:sap", 9), Vec::<u32>::new());
        assert_eq!(c.record("orvale:sap", 1), vec![1]);
        assert_eq!(c.record("orvale:sap", 40), vec![2]);
        assert_eq!(c.count("orvale:sap"), 50);
        assert_eq!(c.claimed_tier("orvale:sap"), 2);
        assert!(c.record("orvale:sap", 1).is_empty());
    }

    #[test]
    fn one_gain_can_claim_several_tiers() {
        let mut c = Collections::default();
        assert_eq!(c.record("orvale:oak_log", 600), vec![1, 2, 3, 4]);
        assert_eq!(c.claimed_tier("orvale:oak_log"), 4);
    }

    #[test]
    fn restore_then_settle_claims_what_the_counts_reach() {
        let mut c = Collections::default();
        c.restore("orvale:sap", 60, 0);
        assert_eq!(
            c.settle(),
            vec![("orvale:sap".to_owned(), 1), ("orvale:sap".to_owned(), 2)]
        );
        assert!(c.settle().is_empty());
    }

    #[test]
    fn the_mining_items_are_unique_and_every_key_resolves() {
        assert_eq!(MINING_ITEMS.len(), 21);
        let mut keys = std::collections::HashSet::new();
        for item in MINING_ITEMS {
            assert!(keys.insert(item.key), "duplicate key {}", item.key);
            assert!(
                crate::ids::resolves(item.key),
                "{} names nothing in the game",
                item.key
            );
            assert!(
                item.ladder.len() <= tiers_for(item.key).len(),
                "{} has too many tiers",
                item.name
            );
        }
        for stat in MINING_ITEMS
            .iter()
            .flat_map(|i| i.ladder.iter())
            .flat_map(|r| r.iter())
        {
            let Reward::Stat { stat, .. } = *stat else {
                continue;
            };
            assert!(MINING_STATS.contains(&stat), "unknown Mining stat {stat}");
        }
    }

    #[test]
    fn every_skill_item_is_unique_and_resolves() {
        let mut keys = std::collections::HashSet::new();
        for k in MINING_ITEMS
            .iter()
            .map(|i| i.key)
            .chain(SKILL_ITEMS.iter().map(|i| i.key))
        {
            assert!(keys.insert(k), "duplicate key {k}");
            assert!(crate::ids::resolves(k), "{k} names nothing in the game");
        }
        for item in SKILL_ITEMS {
            assert!(
                item.ladder.len() <= tiers_for(item.key).len(),
                "{} has too many tiers",
                item.name
            );
        }
    }

    #[test]
    fn saturates_and_keeps_sets_apart() {
        let mut c = Collections::default();
        c.restore("a", u32::MAX, 0);
        c.record("a", 5);
        assert_eq!(c.count("a"), u32::MAX);
        assert!(c.unlock_recipe("wood_plank"));
        assert!(!c.unlock_recipe("wood_plank"));
        assert!(c.unlock_buff("wood_plank"));
        assert!(c.recipe_unlocked("wood_plank") && c.buff_unlocked("wood_plank"));
    }

    #[test]
    fn farming_crops_use_the_reference_counts_and_every_reward_resolves() {
        assert_eq!(tiers_for("orvale:wheat").len(), 11);
        assert_eq!(tiers_for("orvale:barley"), tiers_for("orvale:wheat"));
        assert_eq!(tiers_for("orvale:rice"), tiers_for("orvale:wheat"));
        assert_eq!(tiers_for("orvale:carrot")[3], 1750);
        assert_eq!(tiers_for("orvale:potato")[1], 200);
        assert_eq!(tiers_for("orvale:wheat_seeds").len(), 7);
        assert_eq!(tiers_for("orvale:raw_mutton").len(), 10);
        assert_eq!(tiers_for("orvale:oak_log"), &COLLECTION_TIERS);
        assert_eq!(hearth_xp_for("orvale:wheat"), 4);
        assert_eq!(hearth_xp_for("orvale:coal"), 5);
        for item in SKILL_ITEMS.iter().filter(|i| i.skill == "farming") {
            for tier in item.ladder.iter() {
                for r in tier.iter() {
                    if let Reward::Recipe(k) = r {
                        assert!(
                            crate::gameplay::recipe::by_key(k).is_some(),
                            "{} rewards unknown recipe {k}",
                            item.name
                        );
                    }
                }
            }
        }
        let mut c = Collections::default();
        assert_eq!(c.record("orvale:wheat", 250), vec![1, 2, 3]);
        assert_eq!(tier_of("orvale:wheat", 250), (3, Some(500)));
        assert_eq!(c.record("orvale:carrot", 99), Vec::<u32>::new());
    }
}
