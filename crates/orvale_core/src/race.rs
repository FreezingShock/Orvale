//! The five races a character is born as. A race is a dwarf body (`character::Kind`), a skill colour, strong
//! inherent buffs, a starting kit (gear in the hotbar) and a starting pouch of loot. Nate's rules (15 Dec 2026): five
//! races, one per skill family, the colour is the race's skill colour, the buffs are strong, and every race has its
//! own idle animation on the character screen. Pure data: the screens, the hall and the idle poses live in the game
//! and app crates.

use crate::character::Kind;
use crate::hub::{accent, skills::HubSkill};
use crate::stats::Stat;
use crate::theme::Rgb;

/// What the character does when left alone on the select screen. The app turns each into a pose and props.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Idle {
    /// Raps a pickaxe against the floor and holds the lamp up to the ceiling.
    PickaxeTap,
    /// Hammers on an anvil, then blows the dust off the head.
    HammerStrike,
    /// Draws the sword a hand's width, lets it fall back, and scans the dark.
    BladeCheck,
    /// Leans on a staff and turns a handful of seeds over in the palm.
    SeedSift,
    /// Casts a line, waits, and reels a little in.
    LineCast,
}

/// One race's data.
pub struct Race {
    pub kind: Kind,
    pub name: &'static str,
    /// One line under the name on the card.
    pub title: &'static str,
    /// Two or three sentences of lore, shown in the creation view.
    pub lore: &'static str,
    /// The skill this race leans on. Its accent colour is the race's colour.
    pub skill: HubSkill,
    /// A second skill the race is good at, if any.
    pub also: Option<HubSkill>,
    /// Inherent buffs: always on, shown with a "+" and the stat's own colour.
    pub buffs: &'static [(Stat, f32)],
    /// The named perk in words (the buffs in plain language).
    pub perk: &'static str,
    /// The starting kit: gear keys, put in the hotbar from slot one.
    pub gear: &'static [&'static str],
    /// The starting pouch: material keys and counts, put in the bag.
    pub loot: &'static [(&'static str, u32)],
    pub idle: Idle,
}

impl Race {
    /// The race's colour: its skill's accent.
    pub fn colour(&self) -> Rgb {
        accent::of(self.skill)
    }
}

pub const RACES: [Race; 5] = [
    Race {
        kind: Kind::Delver,
        name: "Delver",
        title: "Lamp-bearer of the deep seams",
        lore: "Delvers sleep with one ear on the stone. They read a vein the way others read a face, and carry their own light because the dark is where the work is.",
        skill: HubSkill::Mining,
        also: None,
        buffs: &[
            (Stat::MiningSpeed, 40.0),
            (Stat::MiningFortune, 30.0),
            (Stat::Defense, 10.0),
            (Stat::WisdomMining, 10.0),
        ],
        perk: "Digs fast and finds more in every vein.",
        gear: &["orvale:stone_pickaxe", "orvale:stone_sword"],
        loot: &[("orvale:coal", 24), ("orvale:iron_ingot", 6), ("orvale:flint", 4)],
        idle: Idle::PickaxeTap,
    },
    Race {
        kind: Kind::Forgewright,
        name: "Forgewright",
        title: "Hammer-hand, anvil-hearted",
        lore: "A Forgewright counts a day by what it made. Their braids carry a ring for every first piece that held, and they never trust a tool they did not temper.",
        skill: HubSkill::Foraging,
        also: Some(HubSkill::Carpentry),
        buffs: &[
            (Stat::ForagingFortune, 30.0),
            (Stat::Defense, 25.0),
            (Stat::Health, 25.0),
            (Stat::Strength, 15.0),
            (Stat::WisdomForaging, 10.0),
            (Stat::WisdomCarpentry, 10.0),
        ],
        perk: "Fells and finds more timber, armoured from birth, hits like a hammer.",
        gear: &["orvale:stone_axe", "orvale:stone_pickaxe"],
        loot: &[("orvale:oak_log", 32), ("orvale:iron_ingot", 10), ("orvale:stick", 16)],
        idle: Idle::HammerStrike,
    },
    Race {
        kind: Kind::Warden,
        name: "Warden",
        title: "Cloaked keeper of the roads",
        lore: "Wardens walk the edges between the lit places and the wild ones. They are slow to anger and quick to finish it, and a Warden's fall is always on their feet.",
        skill: HubSkill::Combat,
        also: None,
        buffs: &[
            (Stat::Health, 60.0),
            (Stat::Strength, 25.0),
            (Stat::CritChance, 10.0),
            (Stat::FallGuard, 30.0),
        ],
        perk: "Tough, hard-hitting, and lands every fall.",
        gear: &["orvale:stone_sword", "orvale:oak_bow"],
        loot: &[("orvale:arrow", 32), ("orvale:leather", 8), ("orvale:cooked_venison", 6)],
        idle: Idle::BladeCheck,
    },
    Race {
        kind: Kind::Elder,
        name: "Elder",
        title: "Grey-bearded tender of the fields",
        lore: "Elders have watched more harvests than anyone can count, and the land knows it. Seed sprouts for them a day early, and old stories fetch a little luck.",
        skill: HubSkill::Farming,
        also: Some(HubSkill::Enchanting),
        buffs: &[
            (Stat::FarmingFortune, 40.0),
            (Stat::MagicFind, 15.0),
            (Stat::Regeneration, 2.0),
            (Stat::WisdomFarming, 10.0),
            (Stat::WisdomEnchanting, 10.0),
        ],
        perk: "Bigger harvests, luckier drops, and heals as they stand.",
        gear: &["orvale:stone_hoe", "orvale:stone_axe"],
        loot: &[("orvale:wheat_seeds", 32), ("orvale:wheat", 12), ("orvale:lapis_lazuli", 8), ("orvale:xp_bottle", 3)],
        idle: Idle::SeedSift,
    },
    Race {
        kind: Kind::Tidewalker,
        name: "Tidewalker",
        title: "Salt-haired reader of the shore",
        lore: "Tidewalkers keep to rivers, reed beds and the long grey beaches. They wade where others turn back, and the water gives up its treasures to anyone patient enough.",
        skill: HubSkill::Fishing,
        also: None,
        buffs: &[
            (Stat::FishingSpeed, 40.0),
            (Stat::TreasureChance, 20.0),
            (Stat::Speed, 15.0),
            (Stat::WisdomFishing, 15.0),
        ],
        perk: "Bites come fast, treasure comes often, and moves quick on the shore.",
        gear: &["orvale:fishing_rod", "orvale:stone_axe"],
        loot: &[("orvale:raw_trout", 6), ("orvale:cooked_carp", 6), ("orvale:honeycomb", 4), ("orvale:stick", 8)],
        idle: Idle::LineCast,
    },
];

/// The race of a body kind.
pub fn of(kind: Kind) -> &'static Race {
    RACES
        .iter()
        .find(|r| r.kind == kind)
        .expect("every Kind has a race")
}

/// Put a new character's kit in its bag: the gear in the hotbar's first slots, the loot in the bag. Any item the
/// data no longer knows is skipped rather than failing the whole character.
pub fn give_kit(profile: &mut crate::gameplay::profile::Profile, kind: Kind) {
    use crate::gameplay::{data, item::Gear};
    let race = of(kind);
    for key in race.gear {
        // Most kit is gear; a fishing rod is a material the bag holds as a stack of one.
        if data::item(key).is_some() {
            let _ = profile.inventory.add_gear(Gear::new(key));
        } else if let Some(g) = crate::gameplay::inventory::find_giveable(key) {
            let _ = profile.inventory.give(g, 1);
        }
    }
    for (key, n) in race.loot {
        if let Some(g) = crate::gameplay::inventory::find_giveable(key) {
            let _ = profile.inventory.give(g, *n);
        }
    }
}

/// The stat parts a character's race adds, as `Source::Race`.
pub fn parts(kind: Kind) -> Vec<crate::stats::Part> {
    let race = of(kind);
    race.buffs
        .iter()
        .map(|&(stat, value)| crate::stats::Part {
            stat,
            source: crate::stats::Source::Race,
            value,
            label: format!("{} blood", race.name),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::{data, inventory::find_giveable};

    #[test]
    fn every_kind_has_exactly_one_race_with_its_own_colour() {
        for k in Kind::ALL {
            assert_eq!(RACES.iter().filter(|r| r.kind == k).count(), 1, "{k:?}");
        }
        for (i, a) in RACES.iter().enumerate() {
            for b in &RACES[i + 1..] {
                assert_ne!(
                    a.skill, b.skill,
                    "{} and {} share a skill colour",
                    a.name, b.name
                );
            }
        }
    }

    #[test]
    fn every_kit_key_resolves() {
        for r in &RACES {
            for key in r.gear {
                assert!(
                    data::item(key).is_some() || find_giveable(key).is_some(),
                    "{}: gear {key}",
                    r.name
                );
            }
            for (key, n) in r.loot {
                assert!(find_giveable(key).is_some(), "{}: loot {key}", r.name);
                assert!(*n > 0);
            }
            assert!(r.gear.len() <= 9 && !r.buffs.is_empty());
        }
    }

    #[test]
    fn a_race_adds_its_buffs_to_the_totals() {
        let mut p = crate::gameplay::profile::Profile::new();
        let plain = crate::stats::totals(&p).get(Stat::Health);
        p.race = Some(Kind::Warden);
        let t = crate::stats::totals(&p);
        assert_eq!(t.get(Stat::Health), plain + 60.0);
        let parts = crate::stats::breakdown(&p, Stat::Health);
        assert!(parts
            .iter()
            .any(|(s, v)| *s == crate::stats::Source::Race && *v == 60.0));
    }

    #[test]
    fn a_new_character_gets_its_kit() {
        for r in &RACES {
            let mut p = crate::gameplay::profile::Profile::new();
            give_kit(&mut p, r.kind);
            let held = p.inventory.slots().iter().flatten().count();
            assert!(held >= r.gear.len(), "{} kit missing from the bag", r.name);
        }
    }
}
