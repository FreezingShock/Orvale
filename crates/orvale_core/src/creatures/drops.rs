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
pub const FEATHER: &str = "orvale:feather";
pub const EGG: &str = "orvale:egg";
pub const RAW_CHICKEN: &str = "orvale:raw_chicken";
pub const RAW_MUTTON: &str = "orvale:raw_mutton";
pub const RAW_PORK: &str = "orvale:raw_pork";
const CHICKEN: &[Rule] = &[
    Rule::always(RAW_CHICKEN, 1, 1),
    Rule::always(FEATHER, 1, 2),
    Rule::sometimes(EGG, 0.4),
];
const SHEEP: &[Rule] = &[Rule::always(RAW_MUTTON, 1, 2)];
const PIG: &[Rule] = &[Rule::always(RAW_PORK, 1, 3), Rule::sometimes(HIDE, 0.3)];
const FOX: &[Rule] = &[Rule::sometimes(HIDE, 0.6), Rule::sometimes(FOX_TAIL, 0.5)];
const HARE: &[Rule] = &[Rule::sometimes(HIDE, 0.5), Rule::always(RAW_RABBIT, 1, 2)];
pub const ROTTING_FLESH: &str = "orvale:rotting_flesh";
pub const TATTERED_CLOTH: &str = "orvale:tattered_cloth";
pub const BONE: &str = "orvale:bone";
pub const ARROW: &str = "orvale:arrow";
pub const EMBER: &str = "orvale:ember";

/// Lowest level that can drop an Ember, and its chance there.
pub const EMBER_LEVEL: u8 = 10;
pub const EMBER_CHANCE: f32 = 0.02;

/// Hostile drops (Nate, 13 Dec: zombies Rotting Flesh and Tattered Cloth, skeletons Bone and Arrows). Ember is the rare
/// level-gated row: only from Lv. 10 and up. More gated rows go here the same way, for example
/// `Rule::sometimes("orvale:some_talisman", 0.02).only(When::level(20))`.
const ZOMBIE: &[Rule] = &[
    Rule {
        item: ROTTING_FLESH,
        min: 0,
        max: 2,
        chance: 1.0,
        when: When::ANY,
    },
    Rule::sometimes(TATTERED_CLOTH, 0.4),
    Rule::sometimes(EMBER, EMBER_CHANCE).only(When::level(EMBER_LEVEL)),
];
const SKELETON: &[Rule] = &[
    Rule::always(BONE, 1, 2),
    Rule {
        item: ARROW,
        min: 0,
        max: 2,
        chance: 1.0,
        when: When::ANY,
    },
    Rule::sometimes(EMBER, EMBER_CHANCE).only(When::level(EMBER_LEVEL)),
];

/// A kind's drop rules.
pub fn table(kind: Kind) -> &'static [Rule] {
    match kind {
        Kind::Sheep => SHEEP,
        Kind::Deer => DEER,
        Kind::Hare => HARE,
        Kind::Fox => FOX,
        Kind::Chicken => CHICKEN,
        Kind::Pig => PIG,
        Kind::Zombie => ZOMBIE,
        Kind::Skeleton => SKELETON,
    }
}

/// The rarity band a drop's chance puts it in, for the Bestiary's drop list: 50% and up Common, 20% Uncommon, 5% Rare,
/// 1% Epic, rarer Legendary. (It is the drop's rarity, not the item's.)
pub fn chance_rarity(chance: f32) -> crate::gameplay::rarity::Rarity {
    use crate::gameplay::rarity::Rarity;
    match chance {
        c if c >= 0.5 => Rarity::Common,
        c if c >= 0.2 => Rarity::Uncommon,
        c if c >= 0.05 => Rarity::Rare,
        c if c >= 0.01 => Rarity::Epic,
        _ => Rarity::Legendary,
    }
}

/// A kind's drop rows for display, most common first (rarity band, then chance high to low).
pub fn listed(kind: Kind) -> Vec<Rule> {
    let mut v: Vec<Rule> = table(kind).to_vec();
    v.sort_by(|a, b| b.chance.total_cmp(&a.chance));
    v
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

/// A count grown by `mult` (1 is no change), Fortune-style: `n * mult` rounded down is guaranteed and the fraction left
/// over is the chance of one more. Draws a number only when there is a fraction, so `mult` of 1 draws nothing.
pub fn fortune_count(n: u32, mult: f32, mut roll: impl FnMut() -> f32) -> u32 {
    if n == 0 {
        return 0;
    }
    let total = n as f32 * mult;
    let whole = total.floor();
    let frac = total - whole;
    let extra = (frac > 0.0 && roll() < frac) as u32;
    whole as u32 + extra
}

/// `loot` with every count grown by [`fortune_count`]. Items that come out at zero are left out.
pub fn fortune(loot: &Loot, mult: f32, mut roll: impl FnMut() -> f32) -> Loot {
    let mut out = Loot::default();
    for (item, n) in loot.iter() {
        out.add(item, fortune_count(n, mult, &mut roll));
    }
    out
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

/// The chance a kind's table gives `item` (the best row for it), or 1 for an item the table does not list (wool).
pub fn chance_of(kind: Kind, item: &str) -> f32 {
    table(kind)
        .iter()
        .filter(|r| r.item == item)
        .map(|r| r.chance)
        .fold(None, |a: Option<f32>, c| Some(a.map_or(c, |a| a.max(c))))
        .unwrap_or(1.0)
}

/// Magic Find on a drop (Nate, 14 Dec, Fortune-style): every item in `loot` that dropped gets `magic_find / 100` extra
/// sets of itself (`gameplay::bestiary::extra_sets`): the whole part is guaranteed, the fraction is the chance of one
/// more set. Rare or common, every drop counts. What it returns is only the extra.
pub fn lucky(_kind: Kind, loot: &Loot, magic_find: f32, mut roll: impl FnMut() -> f32) -> Loot {
    let (whole, frac) = crate::gameplay::bestiary::extra_sets(magic_find);
    let mut extra = Loot::default();
    for (item, n) in loot.iter() {
        let sets = whole + u32::from(frac > 0.0 && roll() < frac);
        extra.add(item, n * sets);
    }
    extra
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
        // Sheep give 1-2 raw mutton (wool is rolled in creature code).
        let m = roll(
            &Kill {
                kind: Kind::Sheep,
                level: 100,
            },
            stream(5),
        );
        assert!((1..=2).contains(&m.count(RAW_MUTTON)));
        let mut r = stream(9);
        for _ in 0..200 {
            let z = roll(
                &Kill {
                    kind: Kind::Zombie,
                    level: 1,
                },
                &mut r,
            );
            assert!(z.count(ROTTING_FLESH) <= 2);
            assert!(z.count(TATTERED_CLOTH) <= 1);
            assert_eq!(z.count(EMBER), 0, "no Ember below Lv. {EMBER_LEVEL}");
            let s = roll(
                &Kill {
                    kind: Kind::Skeleton,
                    level: 1,
                },
                &mut r,
            );
            assert!((1..=2).contains(&s.count(BONE)));
            assert!(s.count(ARROW) <= 2);
            assert_eq!(s.count(EMBER), 0);
        }
        // From Lv. 10 an Ember can drop, at its own small chance.
        let hit = roll_rules(
            &[SKELETON[2]],
            &Kill {
                kind: Kind::Skeleton,
                level: EMBER_LEVEL,
            },
            || 0.01,
        );
        assert_eq!(hit.count(EMBER), 1);
        assert_eq!(chance_of(Kind::Zombie, EMBER), EMBER_CHANCE);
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

    #[test]
    fn lucky_gives_fortune_style_extra_sets() {
        let mut loot = Loot::default();
        loot.add(HIDE, 2);
        loot.add(RAW_VENISON, 3);
        assert!(lucky(Kind::Deer, &loot, 0.0, || 0.0).is_empty());
        // 50 Magic Find: half a set. A roll under 0.5 wins every item, one over loses.
        assert_eq!(lucky(Kind::Deer, &loot, 50.0, || 0.4).count(HIDE), 2);
        assert!(lucky(Kind::Deer, &loot, 50.0, || 0.6).is_empty());
        // 150: one guaranteed set, plus a half chance of another.
        assert_eq!(
            lucky(Kind::Deer, &loot, 150.0, || 0.9).count(RAW_VENISON),
            3
        );
        assert_eq!(
            lucky(Kind::Deer, &loot, 150.0, || 0.1).count(RAW_VENISON),
            6
        );
        // Wool is not in the sheep's table: it counts as a sure drop, so its base is 10%.
        assert_eq!(chance_of(Kind::Sheep, "orvale:wool"), 1.0);
        assert!((chance_of(Kind::Deer, ANTLER) - 0.7).abs() < 1e-6);
    }
}
