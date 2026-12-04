//! Rarity: how rare an item is. It sets the name colour and the glow of a dropped item.
//!
//! Materials are Common, except Gem Dust, which is Rare. Gear climbs with its tier, and a reforge prefix adds
//! one step: a tier 1 piece is Common, with a prefix Uncommon; tier 2 is Rare; tier 3 is Epic; a tier 3 piece
//! with a prefix is Legendary.

use super::inventory::Stack;
use crate::theme::{self, Rgb};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

impl Rarity {
    pub const fn name(self) -> &'static str {
        match self {
            Rarity::Common => "Common",
            Rarity::Uncommon => "Uncommon",
            Rarity::Rare => "Rare",
            Rarity::Epic => "Epic",
            Rarity::Legendary => "Legendary",
        }
    }

    pub const fn colour(self) -> Rgb {
        match self {
            Rarity::Common => theme::RARITY_COMMON,
            Rarity::Uncommon => theme::RARITY_UNCOMMON,
            Rarity::Rare => theme::RARITY_RARE,
            Rarity::Epic => theme::RARITY_EPIC,
            Rarity::Legendary => theme::RARITY_LEGENDARY,
        }
    }
}

/// The rarity of a whole stack.
pub fn of(stack: &Stack) -> Rarity {
    match stack {
        Stack::Material { key, .. } if *key == "gem_dust" => Rarity::Rare,
        Stack::Material { .. } => Rarity::Common,
        Stack::Gear(gear) => {
            let tier = gear.def().map_or(1, |d| d.tier.max(1));
            let steps = usize::from(tier - 1) + usize::from(gear.prefix.is_some());
            [
                Rarity::Common,
                Rarity::Uncommon,
                Rarity::Rare,
                Rarity::Epic,
                Rarity::Legendary,
            ][steps.min(4)]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::item::Gear;

    #[test]
    fn gear_climbs_with_tier_and_prefix() {
        let plain = Gear::new("oak_axe");
        assert_eq!(of(&Stack::Gear(plain.clone())), Rarity::Common);
        let mut swift = plain;
        swift.prefix = Some("swift");
        assert_eq!(of(&Stack::Gear(swift)), Rarity::Uncommon);
    }

    #[test]
    fn materials_are_common_except_gem_dust() {
        assert_eq!(
            of(&Stack::Material {
                key: "oak_log",
                count: 9
            }),
            Rarity::Common
        );
        assert_eq!(
            of(&Stack::Material {
                key: "gem_dust",
                count: 1
            }),
            Rarity::Rare
        );
    }
}
