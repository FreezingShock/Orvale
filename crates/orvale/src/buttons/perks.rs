//! What button skills do in play. Each skill level adds a little of one attribute:
//!
//! | Skill | Attribute | Per level | Used by |
//! | --- | --- | --- | --- |
//! | Mining | Double Ore Chance | +4% | stone and metal blocks (pick blocks) drop extra |
//! | Farming | Double Crop Chance | +4% | plants and crops (wheat, flowers, grass) drop extra |
//! | Foraging | Foraging Speed | +4% | wood breaks faster |
//! | Foraging | Double Log Chance | +2% | wood drops extra logs |
//! | Fishing | Fishing Speed | +3% | stored and shown; fishing is not built yet |
//! | Combat | XP Increase | +2% | stored and shown; enemies are not built yet |
//!
//! A chance over 100% is a sure extra plus a chance at one more: 130% gives 2 drops, and a 30% chance of 3.
//! Rolls are deterministic: a hash of the block's cell and a running break count, so the same break replays the
//! same way, and over many breaks the average matches the chance exactly (a test checks it).

use super::{Ledger, Skill};
use terrane_core::registry::Material;

/// The skill attributes. Kept apart from stats like the body attributes in `super::Attribute`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Perk {
    DoubleOre,
    DoubleCrop,
    ForagingSpeed,
    DoubleLog,
    FishingSpeed,
    XpIncrease,
}

impl Perk {
    pub const ALL: [Perk; 6] = [
        Perk::DoubleOre,
        Perk::DoubleCrop,
        Perk::ForagingSpeed,
        Perk::DoubleLog,
        Perk::FishingSpeed,
        Perk::XpIncrease,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Perk::DoubleOre => "Double Ore Chance",
            Perk::DoubleCrop => "Double Crop Chance",
            Perk::ForagingSpeed => "Foraging Speed",
            Perk::DoubleLog => "Double Log Chance",
            Perk::FishingSpeed => "Fishing Speed",
            Perk::XpIncrease => "XP Increase",
        }
    }

    /// A shorter name that fits a Hearthbook slot.
    pub const fn short(self) -> &'static str {
        match self {
            Perk::DoubleOre => "Double Ore",
            Perk::DoubleCrop => "Double Crop",
            Perk::DoubleLog => "Double Log",
            p => p.name(),
        }
    }

    /// The skill whose levels raise this attribute.
    pub const fn skill(self) -> Skill {
        match self {
            Perk::DoubleOre => Skill::Mining,
            Perk::DoubleCrop => Skill::Farming,
            Perk::ForagingSpeed | Perk::DoubleLog => Skill::Foraging,
            Perk::FishingSpeed => Skill::Fishing,
            Perk::XpIncrease => Skill::Combat,
        }
    }

    /// Percent per skill level. Placeholders for the balance pass.
    pub const fn per_level(self) -> f32 {
        match self {
            Perk::DoubleOre | Perk::DoubleCrop | Perk::ForagingSpeed => 4.0,
            Perk::DoubleLog | Perk::XpIncrease => 2.0,
            Perk::FishingSpeed => 3.0,
        }
    }

    /// Whether the attribute does something in play yet.
    pub const fn live(self) -> bool {
        !matches!(self, Perk::FishingSpeed | Perk::XpIncrease)
    }

    /// The perks a skill gives.
    pub fn of(skill: Skill) -> impl Iterator<Item = Perk> {
        Perk::ALL.into_iter().filter(move |p| p.skill() == skill)
    }
}

impl Ledger {
    /// This player's value of `perk`, in percent.
    pub fn perk(&self, perk: Perk) -> f32 {
        self.skill_level(perk.skill()) as f32 * perk.per_level()
    }

    /// How much faster wood breaks: 1.0 plus Foraging Speed.
    pub fn wood_speed(&self) -> f32 {
        1.0 + self.perk(Perk::ForagingSpeed) / 100.0
    }
}

/// Which extra-drop chance a broken block's material uses, if any.
pub fn drop_perk(material: Material) -> Option<Perk> {
    match material {
        Material::Stone | Material::Metal => Some(Perk::DoubleOre),
        Material::Plant => Some(Perk::DoubleCrop),
        Material::Wood => Some(Perk::DoubleLog),
        _ => None,
    }
}

/// How many of the main drop to give for a chance of `percent`, rolled from `cell` and the running `count`.
pub fn drop_count(percent: f32, cell: [i32; 3], count: u64) -> u32 {
    let p = percent.max(0.0);
    let sure = (p / 100.0).floor();
    let rest = p / 100.0 - sure;
    1 + sure as u32 + (roll(cell, count) < rest) as u32
}

/// A uniform number in [0, 1) from a cell and a counter (splitmix64).
pub fn roll(cell: [i32; 3], count: u64) -> f32 {
    let mut z = (cell[0] as u32 as u64)
        ^ ((cell[1] as u32 as u64) << 21)
        ^ ((cell[2] as u32 as u64) << 42)
        ^ count.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 40) as f32 / (1u64 << 24) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buttons::xp_for;

    #[test]
    fn every_skill_has_a_perk() {
        for s in Skill::ALL {
            if s != Skill::General {
                assert!(Perk::of(s).count() >= 1, "{}", s.name());
            }
        }
    }

    #[test]
    fn perks_grow_with_level() {
        let mut l = Ledger::default();
        assert_eq!(l.perk(Perk::DoubleOre), 0.0);
        assert_eq!(l.wood_speed(), 1.0);
        l.skill_xp[Skill::Mining.index()] = xp_for(10);
        l.skill_xp[Skill::Foraging.index()] = xp_for(5);
        assert_eq!(l.perk(Perk::DoubleOre), 40.0);
        assert_eq!(l.perk(Perk::DoubleLog), 10.0);
        assert!((l.wood_speed() - 1.2).abs() < 1e-6);
        assert_eq!(l.perk(Perk::DoubleCrop), 0.0, "other skills unaffected");
    }

    #[test]
    fn zero_chance_never_doubles_and_whole_hundreds_are_sure() {
        for n in 0..500 {
            assert_eq!(drop_count(0.0, [n, 4, -n], n as u64), 1);
            assert_eq!(drop_count(100.0, [n, 4, -n], n as u64), 2);
            assert_eq!(drop_count(200.0, [n, 4, -n], n as u64), 3);
        }
    }

    #[test]
    fn the_average_matches_the_chance() {
        for pct in [10.0f32, 25.0, 40.0, 130.0] {
            let n = 20_000u64;
            let total: u64 = (0..n)
                .map(|i| drop_count(pct, [(i % 97) as i32, 60, (i / 97) as i32], i) as u64)
                .sum();
            let avg = total as f32 / n as f32;
            let want = 1.0 + pct / 100.0;
            assert!((avg - want).abs() < 0.02, "{pct}%: {avg} vs {want}");
        }
    }

    #[test]
    fn rolls_replay_and_vary() {
        assert_eq!(roll([1, 2, 3], 9), roll([1, 2, 3], 9));
        assert_ne!(roll([1, 2, 3], 9), roll([1, 2, 3], 10));
        assert!((0..1000).all(|i| (0.0..1.0).contains(&roll([i, -i, 7], i as u64))));
    }

    #[test]
    fn materials_map_to_their_skill() {
        assert_eq!(drop_perk(Material::Stone), Some(Perk::DoubleOre));
        assert_eq!(drop_perk(Material::Plant), Some(Perk::DoubleCrop));
        assert_eq!(drop_perk(Material::Wood), Some(Perk::DoubleLog));
        assert_eq!(drop_perk(Material::Earth), None);
    }
}
