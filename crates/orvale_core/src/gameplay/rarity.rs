//! Rarity: how rare an item is. It sets the name colour and the glow of a dropped item.
//!
//! Each material has its own rarity, listed in `MATERIAL_RARITY` below (every material in `data::MATERIALS`
//! must have a row, and a test checks it). Gear climbs with its tier, and a reforge prefix adds one step: a tier 1
//! piece is Common, with a prefix Uncommon; tier 2 is Rare; tier 3 is Epic; a tier 3 piece with a prefix is
//! Legendary.

use super::inventory::Stack;
use super::item::Gear;
use crate::theme::{self, Rgb};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
    Mythic,
    Divine,
}

/// Every rarity, lowest first.
pub const ALL: [Rarity; 7] = [
    Rarity::Common,
    Rarity::Uncommon,
    Rarity::Rare,
    Rarity::Epic,
    Rarity::Legendary,
    Rarity::Mythic,
    Rarity::Divine,
];

impl Rarity {
    pub const fn name(self) -> &'static str {
        match self {
            Rarity::Common => "Common",
            Rarity::Uncommon => "Uncommon",
            Rarity::Rare => "Rare",
            Rarity::Epic => "Epic",
            Rarity::Legendary => "Legendary",
            Rarity::Mythic => "Mythic",
            Rarity::Divine => "Divine",
        }
    }

    pub const fn colour(self) -> Rgb {
        match self {
            Rarity::Common => theme::RARITY_COMMON,
            Rarity::Uncommon => theme::RARITY_UNCOMMON,
            Rarity::Rare => theme::RARITY_RARE,
            Rarity::Epic => theme::RARITY_EPIC,
            Rarity::Legendary => theme::RARITY_LEGENDARY,
            Rarity::Mythic => theme::RARITY_MYTHIC,
            Rarity::Divine => theme::RARITY_DIVINE,
        }
    }
}

/// The rarity of each material (the bag's blocks). A material not listed here is Common.
pub const MATERIAL_RARITY: &[(&str, Rarity)] = &[
    ("orvale:oak_log", Rarity::Common),
    ("orvale:sap", Rarity::Common),
    ("orvale:stick", Rarity::Common),
    ("orvale:bucket", Rarity::Common),
    ("orvale:shears", Rarity::Common),
    ("orvale:flint_and_steel", Rarity::Common),
    ("orvale:iron_knife", Rarity::Common),
    ("orvale:gold_knife", Rarity::Uncommon),
    ("orvale:diamond_knife", Rarity::Rare),
    ("orvale:arrow", Rarity::Common),
    ("orvale:water_bucket", Rarity::Common),
    ("orvale:wheat", Rarity::Common),
    ("orvale:wheat_seeds", Rarity::Common),
    ("orvale:barley", Rarity::Common),
    ("orvale:barley_seeds", Rarity::Common),
    ("orvale:rice", Rarity::Common),
    ("orvale:rice_seeds", Rarity::Common),
    ("orvale:corn", Rarity::Common),
    ("orvale:corn_seeds", Rarity::Common),
    ("orvale:onion", Rarity::Uncommon),
    ("orvale:onion_seeds", Rarity::Uncommon),
    ("orvale:carrot", Rarity::Common),
    ("orvale:potato", Rarity::Common),
    ("orvale:wheat_flour", Rarity::Common),
    ("orvale:barley_flour", Rarity::Common),
    ("orvale:wheat_bread", Rarity::Common),
    ("orvale:barley_bread", Rarity::Common),
    ("orvale:golden_carrot", Rarity::Uncommon),
    ("orvale:baked_potato", Rarity::Common),
    ("orvale:carrot_cake_slice", Rarity::Uncommon),
    ("orvale:cherry_pie_slice", Rarity::Uncommon),
    ("orvale:wheat_pretzel", Rarity::Common),
    ("orvale:honey_biscuit", Rarity::Uncommon),
    ("orvale:fertilizer", Rarity::Common),
    // Saplings by tree (Nate, 14 Dec): the showy trees are the rare ones.
    ("oak_sapling", Rarity::Common),
    ("birch_sapling", Rarity::Common),
    ("spruce_sapling", Rarity::Uncommon),
    ("acacia_sapling", Rarity::Uncommon),
    ("giant_spruce_sapling", Rarity::Rare),
    ("willow_sapling", Rarity::Rare),
    ("palm_sapling", Rarity::Rare),
    ("maple_sapling", Rarity::Epic),
    ("cherry_sapling", Rarity::Epic),
    ("orvale:hearth_mark", Rarity::Uncommon),
    ("orvale:gem_dust", Rarity::Rare),
    ("orvale:coal", Rarity::Common),
    ("orvale:iron_bars", Rarity::Uncommon),
    ("orvale:gold_bars", Rarity::Uncommon),
    ("orvale:iron_ingot", Rarity::Uncommon),
    ("orvale:gold_ingot", Rarity::Uncommon),
    ("orvale:lapis_lazuli", Rarity::Uncommon),
    ("orvale:redspark_dust", Rarity::Uncommon),
    ("orvale:xp_bottle", Rarity::Rare),
    ("orvale:diamond", Rarity::Epic),
    ("orvale:emerald", Rarity::Epic),
    ("orvale:honeycomb", Rarity::Uncommon),
    ("orvale:pearl", Rarity::Rare),
    ("orvale:wool", Rarity::Common),
    ("orvale:white_dye", Rarity::Common),
    ("orvale:light_gray_dye", Rarity::Common),
    ("orvale:gray_dye", Rarity::Common),
    ("orvale:black_dye", Rarity::Common),
    ("orvale:brown_dye", Rarity::Common),
    ("orvale:red_dye", Rarity::Common),
    ("orvale:orange_dye", Rarity::Common),
    ("orvale:yellow_dye", Rarity::Common),
    ("orvale:lime_dye", Rarity::Common),
    ("orvale:green_dye", Rarity::Common),
    ("orvale:cyan_dye", Rarity::Common),
    ("orvale:light_blue_dye", Rarity::Common),
    ("orvale:blue_dye", Rarity::Common),
    ("orvale:purple_dye", Rarity::Common),
    ("orvale:magenta_dye", Rarity::Common),
    ("orvale:pink_dye", Rarity::Common),
    ("orvale:hide", Rarity::Common),
    ("orvale:cherry", Rarity::Common),
    ("orvale:apple", Rarity::Common),
    ("orvale:pear", Rarity::Common),
    ("orvale:cloth", Rarity::Common),
    ("orvale:antler", Rarity::Uncommon),
    ("orvale:rotting_flesh", Rarity::Common),
    ("orvale:tattered_cloth", Rarity::Common),
    ("orvale:bone", Rarity::Common),
    ("orvale:feather", Rarity::Common),
    ("orvale:flint", Rarity::Common),
    ("orvale:fox_tail", Rarity::Uncommon),
    ("orvale:sheep_spawn_egg", Rarity::Rare),
    ("orvale:zombie_spawn_egg", Rarity::Rare),
    ("orvale:skeleton_spawn_egg", Rarity::Rare),
    ("orvale:hare_spawn_egg", Rarity::Rare),
    ("orvale:deer_spawn_egg", Rarity::Rare),
    ("orvale:fox_spawn_egg", Rarity::Rare),
    ("orvale:chicken_spawn_egg", Rarity::Rare),
    ("orvale:pig_spawn_egg", Rarity::Rare),
    ("orvale:white_tipped_arrow", Rarity::Uncommon),
    ("orvale:light_gray_tipped_arrow", Rarity::Uncommon),
    ("orvale:gray_tipped_arrow", Rarity::Uncommon),
    ("orvale:black_tipped_arrow", Rarity::Uncommon),
    ("orvale:brown_tipped_arrow", Rarity::Uncommon),
    ("orvale:red_tipped_arrow", Rarity::Uncommon),
    ("orvale:orange_tipped_arrow", Rarity::Uncommon),
    ("orvale:yellow_tipped_arrow", Rarity::Uncommon),
    ("orvale:lime_tipped_arrow", Rarity::Uncommon),
    ("orvale:green_tipped_arrow", Rarity::Uncommon),
    ("orvale:cyan_tipped_arrow", Rarity::Uncommon),
    ("orvale:light_blue_tipped_arrow", Rarity::Uncommon),
    ("orvale:blue_tipped_arrow", Rarity::Uncommon),
    ("orvale:purple_tipped_arrow", Rarity::Uncommon),
    ("orvale:magenta_tipped_arrow", Rarity::Uncommon),
    ("orvale:pink_tipped_arrow", Rarity::Uncommon),
    ("orvale:leather", Rarity::Common),
    ("orvale:paper", Rarity::Common),
    ("orvale:bone_meal", Rarity::Common),
    ("orvale:raw_venison", Rarity::Common),
    ("orvale:raw_rabbit", Rarity::Common),
    ("orvale:cooked_venison", Rarity::Uncommon),
    ("orvale:cooked_rabbit", Rarity::Uncommon),
    ("orvale:raw_chicken", Rarity::Common),
    ("orvale:raw_pork", Rarity::Common),
    ("orvale:raw_mutton", Rarity::Common),
    ("orvale:cooked_mutton", Rarity::Uncommon),
    ("orvale:egg", Rarity::Common),
    ("orvale:cooked_chicken", Rarity::Uncommon),
    ("orvale:cooked_pork", Rarity::Uncommon),
    ("orvale:fishing_rod", Rarity::Common),
    ("orvale:raw_carp", Rarity::Common),
    ("orvale:cooked_carp", Rarity::Uncommon),
    ("orvale:raw_perch", Rarity::Common),
    ("orvale:cooked_perch", Rarity::Uncommon),
    ("orvale:raw_trout", Rarity::Common),
    ("orvale:cooked_trout", Rarity::Uncommon),
    ("orvale:raw_char", Rarity::Uncommon),
    ("orvale:cooked_char", Rarity::Rare),
    ("orvale:raw_catfish", Rarity::Uncommon),
    ("orvale:cooked_catfish", Rarity::Rare),
    ("orvale:raw_pike", Rarity::Uncommon),
    ("orvale:cooked_pike", Rarity::Rare),
    ("orvale:raw_cod", Rarity::Common),
    ("orvale:cooked_cod", Rarity::Uncommon),
    ("orvale:raw_bream", Rarity::Uncommon),
    ("orvale:cooked_bream", Rarity::Rare),
    ("orvale:ember", Rarity::Epic),
    ("orvale:sunbrass_ingot", Rarity::Rare),
    ("orvale:azure_steel_ingot", Rarity::Epic),
    ("orvale:glow_steel_ingot", Rarity::Epic),
    ("orvale:rime_diamond_ingot", Rarity::Legendary),
    ("orvale:verdant_ingot", Rarity::Legendary),
];

/// The rarity of one material by its key.
pub fn material(key: &str) -> Rarity {
    MATERIAL_RARITY
        .iter()
        .find(|(k, _)| *k == key)
        .map_or(Rarity::Common, |(_, r)| *r)
}

/// The rarity of a whole stack.
pub fn of(stack: &Stack) -> Rarity {
    match stack {
        Stack::Material { key, .. } => material(key),
        Stack::Gear(gear) => of_gear(gear),
    }
}

/// The rarity of one piece of gear: its tier, plus one step when it has a prefix.
pub fn of_gear(gear: &Gear) -> Rarity {
    // A talisman has its own rarity; a reforge prefix lifts it one step, as it does other gear.
    if let Some(t) = super::talisman::of(gear.item) {
        let steps = t.rarity as usize + usize::from(gear.prefix.is_some());
        return ALL[steps.min(6)];
    }
    if let Some(c) = super::companion::of(gear.item) {
        return c.rarity;
    }
    // An enchanted book is as rare as its best enchant: how far its level is toward that enchant's peak.
    if super::book::is_book(gear) {
        return gear
            .enchants
            .iter()
            .filter_map(|e| {
                super::enchant::def(e.key).map(|d| super::enchant::level_rarity(d, e.level))
            })
            .max()
            .unwrap_or(Rarity::Common);
    }
    let tier = gear.def().map_or(1, |d| d.tier.max(1));
    let steps = usize::from(tier - 1) + usize::from(gear.prefix.is_some());
    [
        Rarity::Common,
        Rarity::Uncommon,
        Rarity::Rare,
        Rarity::Epic,
        Rarity::Legendary,
        Rarity::Mythic,
        Rarity::Divine,
    ][steps.min(6)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gear_climbs_with_tier_and_prefix() {
        let plain = Gear::new("orvale:oak_axe");
        assert_eq!(of(&Stack::Gear(plain.clone())), Rarity::Common);
        let mut swift = plain;
        swift.prefix = Some("orvale:swift");
        assert_eq!(of(&Stack::Gear(swift)), Rarity::Uncommon);
    }

    #[test]
    fn materials_have_their_listed_rarity() {
        assert_eq!(
            of(&Stack::Material {
                key: "orvale:oak_log",
                count: 9
            }),
            Rarity::Common
        );
        assert_eq!(
            of(&Stack::Material {
                key: "orvale:gem_dust",
                count: 1
            }),
            Rarity::Rare
        );
    }

    #[test]
    fn every_material_has_a_rarity_row() {
        for m in crate::gameplay::data::MATERIALS {
            assert!(
                MATERIAL_RARITY.iter().any(|(k, _)| *k == m.key),
                "{} has no rarity row",
                m.key
            );
        }
    }
}
