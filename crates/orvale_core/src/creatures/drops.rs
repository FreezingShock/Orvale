//! What a kill drops: one table of rules per creature kind, each rule an item, a count, a chance and the conditions it
//! needs (docs/game/CREATURES.md, "Drops").
//!
//! A condition is checked against [`Kill`], the facts of the kill (the creature's kind and level). This is the hook
//! for level-gated drops: a rule with `when: When::level(20)` only drops from a Lv. 20 or higher creature. To add a
//! drop, add one [`Rule`] row to that kind's table in [`table`]; nothing else changes.
//!
//! Wool is not here: how much a sheep gives depends on its fleece and whether it is shorn, and it lands as coloured
//! wool, so the creature code works it out itself.

use super::Kind;

/// The facts of a kill a rule's conditions can read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kill {
    pub kind: Kind,
    /// The creature's level (passive creatures are Lv. 1).
    pub level: u8,
}

/// When a rule may drop. Every field must hold. New conditions go here (biome, time of day, the weapon used) with a
/// default that always holds, so the rows already written keep working.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct When {
    /// Lowest and highest creature level, both included.
    pub min_level: u8,
    pub max_level: u8,
}

impl When {
    /// Always.
    pub const ANY: When = When {
        min_level: super::level::MIN,
        max_level: super::level::MAX,
    };

    /// Only from a creature of `min` or higher.
    pub const fn level(min: u8) -> When {
        When {
            min_level: min,
            max_level: super::level::MAX,
        }
    }

    /// Only from a creature between `min` and `max`, both included.
    pub const fn levels(min: u8, max: u8) -> When {
        When {
            min_level: min,
            max_level: max,
        }
    }

    pub fn holds(&self, k: &Kill) -> bool {
        (self.min_level..=self.max_level).contains(&k.level)
    }
}

/// One possible drop: `item` (an item key), `min..=max` of it, with `chance` (0 to 1), when `when` holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rule {
    pub item: &'static str,
    pub min: u32,
    pub max: u32,
    pub chance: f32,
    pub when: When,
}

impl Rule {
    /// Always `min..=max` of `item`.
    pub const fn always(item: &'static str, min: u32, max: u32) -> Rule {
        Rule {
            item,
            min,
            max,
            chance: 1.0,
            when: When::ANY,
        }
    }

    /// One `item` with `chance`.
    pub const fn sometimes(item: &'static str, chance: f32) -> Rule {
        Rule {
            item,
            min: 1,
            max: 1,
            chance,
            when: When::ANY,
        }
    }

    /// The same rule, only when `when` holds.
    pub const fn only(self, when: When) -> Rule {
        Rule { when, ..self }
    }
}

pub const HIDE: &str = "orvale:hide";
pub const ANTLER: &str = "orvale:antler";
pub const FOX_TAIL: &str = "orvale:fox_tail";
pub const RAW_VENISON: &str = "orvale:raw_venison";
pub const RAW_RABBIT: &str = "orvale:raw_rabbit";

const DEER: &[Rule] = &[
    Rule::always(HIDE, 1, 2),
    Rule::sometimes(ANTLER, 0.7),
    Rule::sometimes(ANTLER, 0.2),
    Rule::always(RAW_VENISON, 1, 3),
];
const FOX: &[Rule] = &[Rule::sometimes(HIDE, 0.6), Rule::sometimes(FOX_TAIL, 0.5)];
const HARE: &[Rule] = &[Rule::sometimes(HIDE, 0.5), Rule::always(RAW_RABBIT, 1, 2)];
/// Hostiles drop only XP for now (Nate, 12 Dec). Level-gated rows go here, for example
/// `Rule::sometimes("orvale:some_talisman", 0.02).only(When::level(20))`.
const ZOMBIE: &[Rule] = &[];
const SKELETON: &[Rule] = &[];

/// A kind's drop rules.
pub fn table(kind: Kind) -> &'static [Rule] {
    match kind {
        Kind::Sheep => &[],
        Kind::Deer => DEER,
        Kind::Hare => HARE,
        Kind::Fox => FOX,
        Kind::Zombie => ZOMBIE,
        Kind::Skeleton => SKELETON,
    }
}

/// Most different items one kill can drop.
pub const LOOT_CAP: usize = 8;

/// What a kill dropped: item keys and counts, each key once.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Loot {
    items: [(&'static str, u32); LOOT_CAP],
    len: u8,
}

impl Loot {
    /// Adds `n` of `item` (to its entry if it has one). A full list drops new keys.
    pub fn add(&mut self, item: &'static str, n: u32) {
        if n == 0 {
            return;
        }
        let len = usize::from(self.len);
        if let Some(e) = self.items[..len].iter_mut().find(|e| e.0 == item) {
            e.1 += n;
        } else if len < LOOT_CAP {
            self.items[len] = (item, n);
            self.len += 1;
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (&'static str, u32)> + '_ {
        self.items[..usize::from(self.len)].iter().copied()
    }

    /// How many of `item` it holds.
    pub fn count(&self, item: &str) -> u32 {
        self.iter().filter(|e| e.0 == item).map(|e| e.1).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

/// Rolls `rules` for `kill`, drawing numbers in 0..1 from `roll`. A rule whose conditions fail draws nothing, so adding
/// a gated row does not change what the other rows give at levels it does not reach.
pub fn roll_rules(rules: &[Rule], kill: &Kill, mut roll: impl FnMut() -> f32) -> Loot {
    let mut loot = Loot::default();
    for r in rules {
        if !r.when.holds(kill) {
            continue;
        }
        if r.chance < 1.0 && roll() >= r.chance {
            continue;
        }
        let n = if r.max > r.min {
            let span = (r.max - r.min + 1) as f32;
            r.min + ((roll() * span) as u32).min(r.max - r.min)
        } else {
            r.min
        };
        loot.add(r.item, n);
    }
    loot
}

/// Rolls the kind's own table for `kill`.
pub fn roll(kill: &Kill, roll: impl FnMut() -> f32) -> Loot {
    roll_rules(table(kill.kind), kill, roll)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stream(mut s: u64) -> impl FnMut() -> f32 {
        move || {
            s = super::super::spawn::mix(s);
            (s >> 40) as f32 / (1u64 << 24) as f32
        }
    }

    const GATED: &[Rule] = &[
        Rule::always("test:bone", 1, 1),
        Rule::always("test:talisman", 1, 1).only(When::level(20)),
        Rule::always("test:early", 1, 1).only(When::levels(1, 9)),
    ];

    fn kill(level: u8) -> Kill {
        Kill {
            kind: Kind::Skeleton,
            level,
        }
    }

    #[test]
    fn level_gate_holds() {
        for lv in [1, 9, 10, 19] {
            let l = roll_rules(GATED, &kill(lv), stream(1));
            assert_eq!(l.count("test:talisman"), 0, "Lv {lv}");
            assert_eq!(l.count("test:bone"), 1);
        }
        for lv in [20, 55, 100] {
            assert_eq!(
                roll_rules(GATED, &kill(lv), stream(1)).count("test:talisman"),
                1
            );
        }
        assert_eq!(
            roll_rules(GATED, &kill(9), stream(1)).count("test:early"),
            1
        );
        assert_eq!(
            roll_rules(GATED, &kill(10), stream(1)).count("test:early"),
            0
        );
    }

    #[test]
    fn chances_and_counts_stay_in_range() {
        let rules = &[Rule {
            item: "test:x",
            min: 2,
            max: 4,
            chance: 0.25,
            when: When::ANY,
        }];
        let mut r = stream(9);
        let (mut hits, mut seen) = (0, [false; 5]);
        for _ in 0..4000 {
            let n = roll_rules(rules, &kill(1), &mut r).count("test:x");
            if n > 0 {
                hits += 1;
                assert!((2..=4).contains(&n));
                seen[n as usize] = true;
            }
        }
        assert!((800..1200).contains(&hits), "{hits}");
        assert!(seen[2] && seen[3] && seen[4]);
    }

    #[test]
    fn deer_and_hares_keep_their_drops() {
        let mut r = stream(3);
        for _ in 0..500 {
            let d = roll(
                &Kill {
                    kind: Kind::Deer,
                    level: 1,
                },
                &mut r,
            );
            assert!((1..=2).contains(&d.count(HIDE)));
            assert!(d.count(ANTLER) <= 2);
            assert!((1..=3).contains(&d.count(RAW_VENISON)));
            let h = roll(
                &Kill {
                    kind: Kind::Hare,
                    level: 1,
                },
                &mut r,
            );
            assert!(h.count(HIDE) <= 1);
            assert!((1..=2).contains(&h.count(RAW_RABBIT)));
        }
        for k in [Kind::Zombie, Kind::Skeleton, Kind::Sheep] {
            assert!(roll(
                &Kill {
                    kind: k,
                    level: 100
                },
                stream(5)
            )
            .is_empty());
        }
    }

    #[test]
    fn loot_merges_and_caps() {
        let mut l = Loot::default();
        l.add("a", 1);
        l.add("a", 2);
        l.add("b", 0);
        assert_eq!(l.count("a"), 3);
        assert_eq!(l.iter().count(), 1);
        for i in 0..20 {
            l.add(["c", "d", "e", "f", "g", "h", "i", "j", "k"][i % 9], 1);
        }
        assert_eq!(l.iter().count(), LOOT_CAP);
    }
}
