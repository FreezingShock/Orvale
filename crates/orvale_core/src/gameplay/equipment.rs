//! Equipment: the four worn pieces beside the armour (Necklace, Cloak, Belt, Gloves), one slot each, on the Pack's
//! Equipment column and the Your Profile page. Unlike talismans (`talisman.rs`), equipment counts only while worn.
//!
//! Each slot has a ladder of three tiers; the tier sets the rarity (Common, Uncommon, Rare) and the model's detail.
//! Each piece's item (name, recipe, tier) is in `data::ITEMS`; this table adds its stats and a line of lore. A test
//! checks the two tables match.

use super::item::Trinket;
use crate::stats::Stat;

/// What only a piece of equipment has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Equipment {
    pub key: &'static str,
    pub slot: Trinket,
    /// 1 to 3, the same as the item's tier.
    pub tier: u8,
    pub stats: &'static [(Stat, f32)],
    /// One line for the tooltip.
    pub lore: &'static str,
}

const fn e(
    key: &'static str,
    slot: Trinket,
    tier: u8,
    stats: &'static [(Stat, f32)],
    lore: &'static str,
) -> Equipment {
    Equipment {
        key,
        slot,
        tier,
        stats,
        lore,
    }
}

use Stat::*;
use Trinket::{Belt, Cloak, Gloves, Necklace};

/// Every piece of equipment, by slot, lowest tier first.
pub const ALL: &[Equipment] = &[
    // Necklaces: health first, then a mind for the mana bar.
    e(
        "orvale:bead_necklace",
        Necklace,
        1,
        &[(Health, 8.0)],
        "Wooden beads on twine, worn smooth.",
    ),
    e(
        "orvale:amber_pendant",
        Necklace,
        2,
        &[(Health, 15.0), (Intelligence, 5.0)],
        "Sap gone to stone, with a spark caught inside.",
    ),
    e(
        "orvale:hearthstone_amulet",
        Necklace,
        3,
        &[(Health, 30.0), (Intelligence, 12.0), (Regeneration, 1.0)],
        "Warm to the touch, even in snow.",
    ),
    // Cloaks: defense, then speed on the road.
    e(
        "orvale:hearth_cloak",
        Cloak,
        1,
        &[(Defense, 5.0)],
        "Stitched by the hearth, smelling of smoke.",
    ),
    e(
        "orvale:wayfarer_cloak",
        Cloak,
        2,
        &[(Defense, 12.0), (Speed, 4.0)],
        "Its hem has crossed every ford in the valley.",
    ),
    e(
        "orvale:dusk_mantle",
        Cloak,
        3,
        &[(Defense, 25.0), (Speed, 8.0), (Health, 10.0)],
        "Woven from the last light of the day.",
    ),
    // Belts: strength, and pockets for what you gather.
    e(
        "orvale:twine_belt",
        Belt,
        1,
        &[(Strength, 4.0)],
        "Three strands of twine and a stubborn knot.",
    ),
    e(
        "orvale:brass_buckle_belt",
        Belt,
        2,
        &[(Strength, 8.0), (ForagingFortune, 5.0)],
        "Sunbrass, polished by a thousand stoops.",
    ),
    e(
        "orvale:ironbound_girdle",
        Belt,
        3,
        &[
            (Strength, 16.0),
            (ForagingFortune, 10.0),
            (MiningFortune, 10.0),
        ],
        "Iron rings that never rattle.",
    ),
    // Gloves: a working grip, then a striking one.
    e(
        "orvale:bark_gloves",
        Gloves,
        1,
        &[(MiningSpeed, 5.0)],
        "Stiff at first, then shaped to your hands.",
    ),
    e(
        "orvale:delver_gloves",
        Gloves,
        2,
        &[(MiningSpeed, 12.0), (CritChance, 2.0)],
        "Stained with every seam you have opened.",
    ),
    e(
        "orvale:ember_gauntlets",
        Gloves,
        3,
        &[(MiningSpeed, 20.0), (CritChance, 4.0), (Strength, 6.0)],
        "The knuckles still glow from the forge.",
    ),
];

/// The equipment row for an item key, if it is equipment.
pub fn of(key: &str) -> Option<&'static Equipment> {
    let bare = crate::ids::bare(key);
    ALL.iter().find(|e| crate::ids::bare(e.key) == bare)
}

/// Every piece for one slot, lowest tier first.
pub fn ladder(slot: Trinket) -> impl Iterator<Item = &'static Equipment> {
    ALL.iter().filter(move |e| e.slot == slot)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::data;
    use crate::gameplay::item::Layer;

    #[test]
    fn every_piece_has_an_item_in_its_slot_and_every_trinket_has_a_row() {
        for e in ALL {
            let def = data::item(e.key).unwrap_or_else(|| panic!("{} has no item", e.key));
            assert_eq!(def.layer, Layer::Accessory(e.slot), "{}", e.key);
            assert_eq!(def.tier, e.tier, "{} tier", e.key);
            assert!(!e.stats.is_empty(), "{} has no stats", e.key);
        }
        for def in data::ITEMS {
            if matches!(def.layer, Layer::Accessory(_)) {
                assert!(of(def.key).is_some(), "{} has no equipment row", def.key);
            }
        }
    }

    #[test]
    fn each_slot_has_three_tiers_that_grow() {
        for slot in Trinket::ALL {
            let tiers: Vec<_> = ladder(slot).collect();
            assert_eq!(tiers.len(), 3, "{slot:?}");
            for w in tiers.windows(2) {
                assert_eq!(w[1].tier, w[0].tier + 1);
                let total = |e: &Equipment| e.stats.iter().map(|(_, v)| v).sum::<f32>();
                assert!(total(w[1]) > total(w[0]), "{} is not better", w[1].key);
            }
        }
    }
}
