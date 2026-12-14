//! The Bestiary: every creature kind the player can fight, grouped into families, with a lifetime kill count, a death
//! count and ten tiers per creature (docs/game/BESTIARY.md).
//!
//! A tier is reached by kills alone and gives bonuses against that creature only: Magic Find, Strength and extra Combat
//! XP. Every [`TIERS_PER_MILESTONE`] tiers across all creatures is a Bestiary milestone, which gives Health and Hearth
//! XP. Magic Find works only on a creature whose tier is I or higher: a kill rolls once per dropped item for a second
//! copy at `base x (1 + Magic Find / 100)` ([`second_chance`]).
//!
//! Pure data and rules, no drawing. The Hearthbook pages are in `hub::bestiary`.

use crate::chat_palette::Chat;
use crate::creatures::Kind;

/// A family of creatures: a page of the Bestiary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Family {
    Undead,
    Wild,
}

impl Family {
    pub const ALL: [Family; 2] = [Family::Undead, Family::Wild];

    pub const fn name(self) -> &'static str {
        match self {
            Family::Undead => "Undead",
            Family::Wild => "Wild",
        }
    }

    /// The family's key in capture names and sprite keys (`family_undead`).
    pub const fn key(self) -> &'static str {
        match self {
            Family::Undead => "undead",
            Family::Wild => "wild",
        }
    }

    /// The sprite key the Hearthbook draws for it (a glyph, `glyphs::bestiary_code`).
    pub const fn sprite(self) -> &'static str {
        match self {
            Family::Undead => "family_undead",
            Family::Wild => "family_wild",
        }
    }

    pub const fn blurb(self) -> &'static str {
        match self {
            Family::Undead => "What walks after dark and burns at dawn.",
            Family::Wild => "The beasts of the meadows, woods and hills.",
        }
    }

    /// The family's colour (chat palette), for its glyph and its pages' accent.
    pub const fn colour(self) -> Chat {
        match self {
            Family::Undead => Chat::DarkGreen,
            Family::Wild => Chat::Gold,
        }
    }

    /// The family with this key, for capture names.
    pub fn from_key(s: &str) -> Option<Family> {
        Family::ALL.into_iter().find(|f| f.key() == s)
    }
}

/// One creature's Bestiary entry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Entry {
    pub kind: Kind,
    pub family: Family,
    /// The sprite key the Hearthbook draws for it (a glyph, `glyphs::bestiary_code`).
    pub sprite: &'static str,
    /// One line about it, in the tooltip.
    pub blurb: &'static str,
    /// Its glyph's colour (chat palette).
    pub colour: Chat,
}

/// Every creature, family by family, in page order. A new creature is one row here.
pub const ENTRIES: [Entry; 6] = [
    Entry {
        kind: Kind::Zombie,
        family: Family::Undead,
        sprite: "mob_zombie",
        blurb: "Slow, patient, and never alone for long.",
        colour: Chat::Green,
    },
    Entry {
        kind: Kind::Skeleton,
        family: Family::Undead,
        sprite: "mob_skeleton",
        blurb: "Keeps its distance and its aim.",
        colour: Chat::Gray,
    },
    Entry {
        kind: Kind::Sheep,
        family: Family::Wild,
        sprite: "mob_sheep",
        blurb: "Grazes in loose herds and follows wheat.",
        colour: Chat::White,
    },
    Entry {
        kind: Kind::Hare,
        family: Family::Wild,
        sprite: "mob_hare",
        blurb: "Gone the moment you come close.",
        colour: Chat::Yellow,
    },
    Entry {
        kind: Kind::Deer,
        family: Family::Wild,
        sprite: "mob_deer",
        blurb: "Shy and quick over open ground.",
        colour: Chat::Gold,
    },
    Entry {
        kind: Kind::Fox,
        family: Family::Wild,
        sprite: "mob_fox",
        blurb: "Wary of you, and a hunter of hares.",
        colour: Chat::Red,
    },
];

/// A creature's entry. Every kind has one (a test checks).
pub fn entry(kind: Kind) -> &'static Entry {
    ENTRIES
        .iter()
        .find(|e| e.kind == kind)
        .unwrap_or(&ENTRIES[0])
}

/// The entry drawn with this sprite key (`mob_zombie`), for capture names.
pub fn by_sprite(key: &str) -> Option<&'static Entry> {
    ENTRIES.iter().find(|e| e.sprite == key)
}

/// A family's creatures, in page order.
pub fn of_family(f: Family) -> impl Iterator<Item = &'static Entry> {
    ENTRIES.iter().filter(move |e| e.family == f)
}

/// Lifetime kills for each tier, I to X. One ladder for every creature (Nate's pick, 13 Dec).
pub const TIER_KILLS: [u32; 10] = [5, 15, 30, 60, 100, 175, 275, 400, 600, 1000];
/// The highest tier.
pub const MAX_TIER: u8 = TIER_KILLS.len() as u8;

/// What each tier adds against its own creature.
pub const MAGIC_FIND_PER_TIER: u32 = 1;
pub const STRENGTH_PER_TIER: u32 = 1;
pub const XP_PERCENT_PER_TIER: u32 = 5;
pub const HEARTH_XP_PER_TIER: u32 = 5;

/// A Bestiary milestone every this many tiers, across all creatures.
pub const TIERS_PER_MILESTONE: u32 = 5;
pub const HEALTH_PER_MILESTONE: u32 = 2;
pub const HEARTH_XP_PER_MILESTONE: u32 = 10;
/// How many milestones there are with today's creatures.
pub const MILESTONES: u32 = ENTRIES.len() as u32 * MAX_TIER as u32 / TIERS_PER_MILESTONE;

/// The tier `kills` lifetime kills reach (0 before tier I).
pub fn tier_for(kills: u32) -> u8 {
    TIER_KILLS.iter().take_while(|&&n| kills >= n).count() as u8
}

/// Kills needed for tier `t` (1 to 10), or None past the ladder.
pub fn kills_for(t: u8) -> Option<u32> {
    (t >= 1).then(|| TIER_KILLS.get(usize::from(t) - 1).copied())?
}

/// The Roman numeral for a tier (1 to 10) or milestone; "0" for none.
pub fn roman(n: u32) -> &'static str {
    [
        "0", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII", "XIII",
        "XIV", "XV",
    ]
    .get(n as usize)
    .copied()
    .unwrap_or("+")
}

/// The player's Bestiary: kills and deaths per creature kind, in `Kind::ALL` order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bestiary {
    kills: [u32; Kind::ALL.len()],
    deaths: [u32; Kind::ALL.len()],
}

fn index(kind: Kind) -> usize {
    Kind::ALL.iter().position(|&k| k == kind).unwrap_or(0)
}

impl Bestiary {
    pub fn kills(&self, kind: Kind) -> u32 {
        self.kills[index(kind)]
    }

    /// Times this creature knocked the player out.
    pub fn deaths(&self, kind: Kind) -> u32 {
        self.deaths[index(kind)]
    }

    pub fn tier(&self, kind: Kind) -> u8 {
        tier_for(self.kills(kind))
    }

    /// Whether the player has met it (a kill or a knock-out). An unmet creature shows greyed out.
    pub fn met(&self, kind: Kind) -> bool {
        self.kills(kind) > 0 || self.deaths(kind) > 0
    }

    /// Counts one kill. Returns the new tier when this kill reached one.
    pub fn record_kill(&mut self, kind: Kind) -> Option<u8> {
        let before = self.tier(kind);
        let k = &mut self.kills[index(kind)];
        *k = k.saturating_add(1);
        let after = self.tier(kind);
        (after > before).then_some(after)
    }

    /// Counts one knock-out by this creature.
    pub fn record_death(&mut self, kind: Kind) {
        let d = &mut self.deaths[index(kind)];
        *d = d.saturating_add(1);
    }

    /// Sets the counts, as a save loads them.
    pub fn set(&mut self, kind: Kind, kills: u32, deaths: u32) {
        self.kills[index(kind)] = kills;
        self.deaths[index(kind)] = deaths;
    }

    /// Kills and deaths for every kind with either, for the save.
    pub fn entries(&self) -> impl Iterator<Item = (Kind, u32, u32)> + '_ {
        Kind::ALL
            .into_iter()
            .map(|k| (k, self.kills(k), self.deaths(k)))
            .filter(|(_, k, d)| *k > 0 || *d > 0)
    }

    /// Every tier reached, across all creatures.
    pub fn total_tiers(&self) -> u32 {
        ENTRIES.iter().map(|e| u32::from(self.tier(e.kind))).sum()
    }

    pub fn total_kills(&self) -> u32 {
        self.kills.iter().fold(0u32, |a, &k| a.saturating_add(k))
    }

    /// Kills of every creature in a family.
    pub fn family_kills(&self, f: Family) -> u32 {
        of_family(f)
            .map(|e| self.kills(e.kind))
            .fold(0u32, u32::saturating_add)
    }

    /// Tiers reached and the most there are, in a family.
    pub fn family_tiers(&self, f: Family) -> (u32, u32) {
        of_family(f).fold((0, 0), |(t, m), e| {
            (t + u32::from(self.tier(e.kind)), m + u32::from(MAX_TIER))
        })
    }

    /// Bestiary milestones reached.
    pub fn milestone(&self) -> u32 {
        (self.total_tiers() / TIERS_PER_MILESTONE).min(MILESTONES)
    }

    /// Magic Find against this creature from its tier.
    pub fn magic_find(&self, kind: Kind) -> u32 {
        u32::from(self.tier(kind)) * MAGIC_FIND_PER_TIER
    }

    /// Strength against this creature from its tier.
    pub fn strength(&self, kind: Kind) -> u32 {
        u32::from(self.tier(kind)) * STRENGTH_PER_TIER
    }

    /// Extra Combat XP from this creature, in percent.
    pub fn xp_percent(&self, kind: Kind) -> u32 {
        u32::from(self.tier(kind)) * XP_PERCENT_PER_TIER
    }

    /// `base` Combat XP for a kill of this creature, with its tier's extra (rounded, at least the base).
    pub fn boosted_xp(&self, kind: Kind, base: u64) -> u64 {
        let pct = u64::from(self.xp_percent(kind));
        base + (base * pct + 50) / 100
    }

    /// Permanent Health from the milestones reached.
    pub fn health(&self) -> u32 {
        self.milestone() * HEALTH_PER_MILESTONE
    }

    /// Hearth XP from tiers and milestones.
    pub fn hearth_xp(&self) -> u32 {
        self.total_tiers() * HEARTH_XP_PER_TIER + self.milestone() * HEARTH_XP_PER_MILESTONE
    }
}

/// The second-copy chance for a common drop before Magic Find (Nate's base, tweakable).
pub const BASE_SECOND: f32 = 0.10;

/// The base second-copy chance for a drop that comes with `drop_chance` (0 to 1): 10%, or the drop's own chance when
/// it is rarer, so a rare item seldom doubles.
pub fn second_base(drop_chance: f32) -> f32 {
    drop_chance.clamp(0.0, 1.0).min(BASE_SECOND)
}

/// Nate's formula: `base x (1 + Magic Find / 100)`, capped at 1.
pub fn second_chance(base: f32, magic_find: f32) -> f32 {
    (base * (1.0 + magic_find.max(0.0) / 100.0)).clamp(0.0, 1.0)
}

/// The Magic Find a kill of `kind` counts: the player's own Magic Find plus the creature's Bestiary Magic Find, or
/// None when the creature is not yet tier I (Magic Find works only on creatures you have levelled).
pub fn kill_magic_find(b: &Bestiary, kind: Kind, player: f32) -> Option<f32> {
    (b.tier(kind) >= 1).then(|| player.max(0.0) + b.magic_find(kind) as f32)
}

/// The chance of a Magic Find extra copy of a drop whose own chance is `drop_chance`, at `magic_find` (the one place the
/// Bestiary's drop list reads the rule, so the list follows any change to it).
pub fn extra_copy_chance(drop_chance: f32, magic_find: f32) -> f32 {
    second_chance(second_base(drop_chance), magic_find)
}

/// A hit of `amount` dealt with `strength`, as if `bonus` more Strength were added (a tier's Strength against its
/// creature). Damage scales by `1 + Strength / 100` (`creatures::damage::melee`), so this rescales the same way.
pub fn strengthen(amount: f32, strength: f32, bonus: f32) -> f32 {
    let s = strength.max(0.0);
    amount * (1.0 + (s + bonus.max(0.0)) / 100.0) / (1.0 + s / 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_one_entry_in_a_family() {
        for k in Kind::ALL {
            assert_eq!(ENTRIES.iter().filter(|e| e.kind == k).count(), 1, "{k:?}");
            assert_eq!(entry(k).kind, k);
        }
        for f in Family::ALL {
            assert!(of_family(f).count() > 0, "{f:?} has no creatures");
            assert_eq!(Family::from_key(f.key()), Some(f));
        }
        for e in &ENTRIES {
            assert_eq!(by_sprite(e.sprite).map(|x| x.kind), Some(e.kind));
        }
    }

    #[test]
    fn tiers_follow_the_ladder() {
        assert_eq!(tier_for(0), 0);
        assert_eq!(tier_for(4), 0);
        assert_eq!(tier_for(5), 1);
        assert_eq!(tier_for(14), 1);
        assert_eq!(tier_for(15), 2);
        assert_eq!(tier_for(999), 9);
        assert_eq!(tier_for(1000), 10);
        assert_eq!(tier_for(u32::MAX), 10);
        assert_eq!(kills_for(0), None);
        assert_eq!(kills_for(1), Some(5));
        assert_eq!(kills_for(10), Some(1000));
        assert_eq!(kills_for(11), None);
        assert!(TIER_KILLS.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn a_kill_reports_the_tier_it_reaches() {
        let mut b = Bestiary::default();
        for _ in 0..4 {
            assert_eq!(b.record_kill(Kind::Zombie), None);
        }
        assert_eq!(b.record_kill(Kind::Zombie), Some(1));
        assert_eq!(b.record_kill(Kind::Zombie), None);
        assert_eq!(b.kills(Kind::Zombie), 6);
        assert_eq!(b.kills(Kind::Skeleton), 0);
        assert!(b.met(Kind::Zombie));
        assert!(!b.met(Kind::Fox));
        b.record_death(Kind::Fox);
        assert!(b.met(Kind::Fox));
        assert_eq!(b.deaths(Kind::Fox), 1);
    }

    #[test]
    fn bonuses_and_milestones_grow_with_tiers() {
        let mut b = Bestiary::default();
        b.set(Kind::Zombie, 1000, 0);
        b.set(Kind::Sheep, 60, 2);
        assert_eq!(b.total_tiers(), 14);
        assert_eq!(b.milestone(), 2);
        assert_eq!(b.health(), 4);
        assert_eq!(b.hearth_xp(), 14 * 5 + 2 * 10);
        assert_eq!(b.magic_find(Kind::Zombie), 10);
        assert_eq!(b.strength(Kind::Sheep), 4);
        assert_eq!(b.xp_percent(Kind::Zombie), 50);
        assert_eq!(b.boosted_xp(Kind::Zombie, 8), 12);
        assert_eq!(b.boosted_xp(Kind::Fox, 8), 8);
        assert_eq!(b.family_tiers(Family::Undead), (10, 20));
        assert_eq!(b.family_kills(Family::Wild), 60);
        assert_eq!(b.entries().count(), 2);
        let mut all = Bestiary::default();
        for e in &ENTRIES {
            all.set(e.kind, 5000, 0);
        }
        assert_eq!(all.milestone(), MILESTONES);
    }

    #[test]
    fn magic_find_needs_tier_one_and_follows_the_formula() {
        let mut b = Bestiary::default();
        assert_eq!(kill_magic_find(&b, Kind::Deer, 50.0), None);
        b.set(Kind::Deer, 30, 0);
        assert_eq!(kill_magic_find(&b, Kind::Deer, 50.0), Some(53.0));
        assert_eq!(kill_magic_find(&b, Kind::Deer, -5.0), Some(3.0));
        assert!((second_chance(0.1, 0.0) - 0.1).abs() < 1e-6);
        assert!((second_chance(0.1, 100.0) - 0.2).abs() < 1e-6);
        assert!((second_chance(0.1, 250.0) - 0.35).abs() < 1e-6);
        assert_eq!(second_chance(0.5, 900.0), 1.0);
        assert!((second_base(1.0) - BASE_SECOND).abs() < 1e-6);
        assert!((second_base(0.02) - 0.02).abs() < 1e-6);
    }

    #[test]
    fn tier_strength_rescales_a_hit() {
        assert!((strengthen(10.0, 0.0, 10.0) - 11.0).abs() < 1e-4);
        assert!((strengthen(20.0, 100.0, 10.0) - 21.0).abs() < 1e-4);
        assert_eq!(strengthen(10.0, 50.0, 0.0), 10.0);
    }
}
