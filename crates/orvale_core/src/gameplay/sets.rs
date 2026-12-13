//! Armour sets: the pieces made from one material, and the two-piece bonus a set gives when two of its pieces are
//! worn. Pure logic: no graphics. The set bonus is applied in `pipeline::derive`, so it counts like any gear effect.
//!
//! A set's pieces are the items `orvale:<set>_helmet`, `_chestplate`, `_leggings` and `_boots`. The set key is found
//! from the item key, so a new set is a row here and four rows in `data.rs`.

use super::action::Action;
use super::effect::{Effect, Target};
use super::item::{Armour, Layer};
use super::profile::Profile;

/// How many pieces of one set must be worn before its bonus applies.
pub const PIECES_FOR_BONUS: usize = 2;

/// One armour set: its key (the material), its name, its tier and the bonus its two-piece wearer gets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArmourSet {
    pub key: &'static str,
    pub name: &'static str,
    pub tier: u8,
    /// The bonus, as the tooltip reads it.
    pub bonus_text: &'static str,
    pub bonus: &'static [Effect],
}

/// Every set, tier 0 (wood, from #463) to tier 8; leather is tier 1, made from hide.
pub const SETS: &[ArmourSet] = &[
    ArmourSet {
        key: "wood",
        name: "Wood",
        tier: 0,
        bonus_text: "+2% Perfect chance",
        bonus: &[Effect::Flat {
            target: Target::PerfectChance,
            amount: 0.02,
        }],
    },
    ArmourSet {
        key: "leather",
        name: "Leather",
        tier: 1,
        bonus_text: "+3% Forage speed",
        bonus: &[Effect::Flat {
            target: Target::Speed(Action::Forage),
            amount: 0.03,
        }],
    },
    ArmourSet {
        key: "slate",
        name: "Slate",
        tier: 2,
        bonus_text: "+2% XP to every skill",
        bonus: &[Effect::Flat {
            target: Target::XpAll,
            amount: 0.02,
        }],
    },
    ArmourSet {
        key: "forgeplate",
        name: "Forgeplate",
        tier: 3,
        bonus_text: "+5% Perfect yield",
        bonus: &[Effect::Flat {
            target: Target::PerfectYield,
            amount: 0.05,
        }],
    },
    ArmourSet {
        key: "sunbrass",
        name: "Sunbrass",
        tier: 4,
        bonus_text: "+3% Perfect chance",
        bonus: &[Effect::Flat {
            target: Target::PerfectChance,
            amount: 0.03,
        }],
    },
    ArmourSet {
        key: "azure",
        name: "Azure Plate",
        tier: 5,
        bonus_text: "+3% XP to every skill",
        bonus: &[Effect::Flat {
            target: Target::XpAll,
            amount: 0.03,
        }],
    },
    ArmourSet {
        key: "glow_steel",
        name: "Glow Steel",
        tier: 6,
        bonus_text: "+10% Perfect yield",
        bonus: &[Effect::Flat {
            target: Target::PerfectYield,
            amount: 0.10,
        }],
    },
    ArmourSet {
        key: "rime",
        name: "Rime",
        tier: 7,
        bonus_text: "+5% Perfect chance",
        bonus: &[Effect::Flat {
            target: Target::PerfectChance,
            amount: 0.05,
        }],
    },
    ArmourSet {
        key: "verdant",
        name: "Verdant",
        tier: 8,
        bonus_text: "+5% XP to every skill",
        bonus: &[Effect::Flat {
            target: Target::XpAll,
            amount: 0.05,
        }],
    },
];

/// Placeholder numbers for one armour piece: the flat amount a piece adds, by its set's tier. One table, so it is
/// easy to tune once Nate has seen the screenshots. Wood (tier 0) has no piece stats yet.
pub const PIECE_AMOUNT: &[(u8, f32)] = &[
    (1, 0.005),
    (2, 0.01),
    (3, 0.02),
    (4, 0.03),
    (5, 0.04),
    (6, 0.05),
    (7, 0.06),
    (8, 0.08),
];

/// Which stat a piece adds to. Helmet adds Perfect chance, chestplate Perfect yield, leggings XP, boots Mine speed.
pub fn piece_target(piece: Armour) -> Target {
    match piece {
        Armour::Helmet => Target::PerfectChance,
        Armour::Chestplate => Target::PerfectYield,
        Armour::Leggings => Target::XpAll,
        Armour::Boots => Target::Speed(Action::Mine),
    }
}

/// The armour piece an item key names (`orvale:glow_steel_helmet` is the helmet), if it is one.
pub fn piece_of(item_key: &str) -> Option<Armour> {
    let name = item_key.strip_prefix("orvale:")?;
    [
        ("_helmet", Armour::Helmet),
        ("_chestplate", Armour::Chestplate),
        ("_leggings", Armour::Leggings),
        ("_boots", Armour::Boots),
    ]
    .into_iter()
    .find_map(|(suffix, piece)| name.ends_with(suffix).then_some(piece))
}

/// The flat stat one armour piece adds, from `PIECE_AMOUNT` at its set's tier. `None` for non-armour and for
/// sets with no piece stats.
pub fn piece_effect(item_key: &str) -> Option<Effect> {
    let piece = piece_of(item_key)?;
    let tier = set_of(item_key)?.tier;
    let amount = PIECE_AMOUNT.iter().find(|(t, _)| *t == tier)?.1;
    Some(Effect::Flat {
        target: piece_target(piece),
        amount,
    })
}

/// The set an armour item belongs to, by its key (`orvale:glow_steel_helmet` is `glow_steel`). `None` for anything
/// that is not one of the four armour pieces of a set.
pub fn set_of(item_key: &str) -> Option<&'static ArmourSet> {
    let name = item_key.strip_prefix("orvale:")?;
    let set = ["_helmet", "_chestplate", "_leggings", "_boots"]
        .iter()
        .find_map(|suffix| name.strip_suffix(suffix))?;
    SETS.iter().find(|s| s.key == set)
}

/// The bonus effects of every set with at least `PIECES_FOR_BONUS` pieces worn.
pub fn active_bonuses(profile: &Profile) -> Vec<Effect> {
    let mut counts: Vec<(&'static ArmourSet, usize)> = Vec::new();
    for gear in profile.equipment.armour.iter().flatten() {
        let Some(def) = gear.def() else { continue };
        if !matches!(def.layer, Layer::Armour(_)) {
            continue;
        }
        let Some(set) = set_of(def.key) else { continue };
        match counts.iter_mut().find(|(s, _)| s.key == set.key) {
            Some((_, n)) => *n += 1,
            None => counts.push((set, 1)),
        }
    }
    counts
        .into_iter()
        .filter(|(_, n)| *n >= PIECES_FOR_BONUS)
        .flat_map(|(set, _)| set.bonus.iter().copied())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_is_found_from_the_piece_key() {
        assert_eq!(
            set_of("orvale:glow_steel_helmet").map(|s| s.key),
            Some("glow_steel")
        );
        assert_eq!(
            set_of("orvale:verdant_boots").map(|s| s.key),
            Some("verdant")
        );
        assert_eq!(set_of("orvale:iron_pickaxe"), None);
        assert_eq!(set_of("orvale:verdant_ingot"), None);
    }

    #[test]
    fn every_non_wood_piece_has_a_stat_and_amounts_rise_with_tier() {
        for set in SETS.iter().filter(|s| s.tier >= 2) {
            for piece in ["helmet", "chestplate", "leggings", "boots"] {
                let key = format!("orvale:{}_{piece}", set.key);
                assert!(piece_effect(&key).is_some(), "{key} has no piece stat");
            }
        }
        let amounts: Vec<f32> = PIECE_AMOUNT.iter().map(|(_, a)| *a).collect();
        assert!(
            amounts.windows(2).all(|w| w[0] < w[1]),
            "piece stats must rise with tier"
        );
    }

    #[test]
    fn piece_key_names_its_piece() {
        assert_eq!(piece_of("orvale:rime_boots"), Some(Armour::Boots));
        assert_eq!(piece_of("orvale:iron_pickaxe"), None);
    }

    #[test]
    fn every_set_has_four_pieces_in_data() {
        for set in SETS {
            for piece in ["helmet", "chestplate", "leggings", "boots"] {
                let key = format!("orvale:{}_{piece}", set.key);
                if set.key == "wood" {
                    continue; // the wood set predates the ore chain; its pieces are in #463
                }
                assert!(
                    crate::gameplay::data::item(&key).is_some(),
                    "{key} is missing"
                );
            }
        }
    }

    #[test]
    fn one_piece_gives_no_bonus_and_two_pieces_give_it() {
        use super::super::item::{Armour, Gear};
        use super::super::profile::Profile;
        let mut p = Profile::new();
        p.equipment.armour[Armour::Helmet.index()] = Some(Gear::new("orvale:sunbrass_helmet"));
        assert!(
            active_bonuses(&p).is_empty(),
            "one piece is below the bonus"
        );
        p.equipment.armour[Armour::Chestplate.index()] =
            Some(Gear::new("orvale:sunbrass_chestplate"));
        let sunbrass = SETS.iter().find(|s| s.key == "sunbrass").unwrap();
        assert_eq!(active_bonuses(&p), sunbrass.bonus.to_vec());
    }
}
