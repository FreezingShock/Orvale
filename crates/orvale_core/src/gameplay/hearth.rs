//! Hearth Level: the one number that adds up everything the player does. This file holds its rules and nothing that
//! draws: the XP curve, the level's rewards (stat boosts, a title colour, an emblem, soft unlocks and the Hearth
//! Mark talisman), and the ledger of first-time finds that feed it. The tasks that make up the XP are in
//! `hub::hearth`; the pages and the toast are in the game crates.
//!
//! The level itself is derived from the profile (nothing about it is saved except the first-time finds), and is cached
//! on the ledger by `Profile::sync_hearth` so the stat code can read it cheaply.

use crate::stats::Stat;
use std::collections::BTreeSet;

/// The highest Hearth Level. XP past it still counts for the totals.
pub const LEVEL_CAP: u32 = 100;

/// Hearth XP to go from `level` to `level + 1`: early levels come fast, later ones a little slower.
pub fn step(level: u32) -> u32 {
    50 + level.min(LEVEL_CAP)
}

/// Total Hearth XP at the start of `level` (level 0 starts at 0).
pub fn total_for(level: u32) -> u32 {
    let l = level.min(LEVEL_CAP);
    50 * l + l * l.saturating_sub(1) / 2
}

/// The level that `xp` reaches (at most `LEVEL_CAP`).
pub fn level_for(xp: u32) -> u32 {
    let mut l = 0;
    while l < LEVEL_CAP && xp >= total_for(l + 1) {
        l += 1;
    }
    l
}

/// The level, the XP into it and the XP the next level needs. At the cap the bar is full.
pub fn progress(xp: u32) -> (u32, u32, u32) {
    let l = level_for(xp);
    if l >= LEVEL_CAP {
        return (l, 1, 1);
    }
    (l, xp - total_for(l), step(l))
}

/// What a first-time find is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Find {
    /// A biome walked into.
    Biome,
    /// An item made at a bench for the first time.
    Craft,
    /// A kind of fish caught.
    Catch,
    /// A kind of creature killed.
    Slay,
}

impl Find {
    pub const ALL: [Find; 4] = [Find::Biome, Find::Craft, Find::Catch, Find::Slay];

    pub fn word(self) -> &'static str {
        match self {
            Find::Biome => "biome",
            Find::Craft => "craft",
            Find::Catch => "catch",
            Find::Slay => "slay",
        }
    }

    pub fn from_word(w: &str) -> Option<Find> {
        Find::ALL.into_iter().find(|f| f.word() == w)
    }

    /// Hearth XP for each first find of this kind.
    pub fn xp(self) -> u32 {
        match self {
            Find::Biome => 15,
            Find::Craft => 3,
            Find::Catch => 6,
            Find::Slay => 12,
        }
    }
}

/// The player's Hearth state: the first-time finds (saved) and the level the stat code reads (derived, not saved).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ledger {
    /// The Hearth Level from the last `Profile::sync_hearth`.
    pub level: u32,
    /// The highest level the toast has told about, so a level reached while loading is not announced.
    pub told: u32,
    /// False until the first sync, which only sets `told`.
    pub primed: bool,
    /// The emblem the player chose to wear (index into `EMBLEMS`), if any.
    pub emblem: Option<usize>,
    seen: BTreeSet<String>,
}

impl Ledger {
    /// Notes a first-time find. True when it was new.
    pub fn record(&mut self, kind: Find, key: &str) -> bool {
        self.seen.insert(format!("{} {key}", kind.word()))
    }

    pub fn has(&self, kind: Find, key: &str) -> bool {
        self.seen.contains(&format!("{} {key}", kind.word()))
    }

    pub fn count(&self, kind: Find) -> usize {
        let p = format!("{} ", kind.word());
        self.seen.iter().filter(|s| s.starts_with(&p)).count()
    }

    /// Every find as `(kind, key)`, in a stable order. What the save writes.
    pub fn finds(&self) -> impl Iterator<Item = (Find, &str)> {
        self.seen.iter().filter_map(|s| {
            let (w, k) = s.split_once(' ')?;
            Some((Find::from_word(w)?, k))
        })
    }
}

/// A title: the colour and word a level range wears on the toast, the profile and the nameplate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Title {
    pub from: u32,
    pub name: &'static str,
    pub rgb: [u8; 3],
}

/// The titles, one per ten levels. The colours follow the chat palette in the order SkyBlock-style level prefixes use: white, yellow, green, dark green, aqua, dark aqua, blue, pink, purple, gold, red.
pub const TITLES: [Title; 11] = [
    Title {
        from: 0,
        name: "Newcomer",
        rgb: [0xFF, 0xFF, 0xFF],
    },
    Title {
        from: 10,
        name: "Wayfarer",
        rgb: [0xFF, 0xFF, 0x55],
    },
    Title {
        from: 20,
        name: "Gatherer",
        rgb: [0x55, 0xFF, 0x55],
    },
    Title {
        from: 30,
        name: "Kindler",
        rgb: [0x00, 0xAA, 0x00],
    },
    Title {
        from: 40,
        name: "Tender",
        rgb: [0x55, 0xFF, 0xFF],
    },
    Title {
        from: 50,
        name: "Warden",
        rgb: [0x00, 0xAA, 0xAA],
    },
    Title {
        from: 60,
        name: "Lorekeeper",
        rgb: [0x55, 0x55, 0xFF],
    },
    Title {
        from: 70,
        name: "Beacon",
        rgb: [0xFF, 0x55, 0xFF],
    },
    Title {
        from: 80,
        name: "Emberheart",
        rgb: [0xAA, 0x00, 0xAA],
    },
    Title {
        from: 90,
        name: "Duskwalker",
        rgb: [0xFF, 0xAA, 0x00],
    },
    Title {
        from: 100,
        name: "Cairnbound",
        rgb: [0xFF, 0x55, 0x55],
    },
];

/// The title a level wears.
pub fn title_of(level: u32) -> &'static Title {
    TITLES
        .iter()
        .rev()
        .find(|t| level >= t.from)
        .unwrap_or(&TITLES[0])
}

/// The emblems, one per ten levels from 10: a name, the level, and the glyph code (`orvale_core::glyphs`) it wears.
pub const EMBLEMS: [(&str, u32, &str); 10] = [
    ("Spark", 10, "E029"),
    ("Bloom", 20, "E02B"),
    ("Tide", 30, "E021"),
    ("Delve", 40, "E053"),
    ("Hourglass", 50, "E020"),
    ("Pristine", 60, "E01C"),
    ("Ember", 70, "E012"),
    ("Marker", 80, "E067"),
    ("Fortune", 90, "E01A"),
    ("Orb", 100, "E030"),
];

/// How many emblems a level has opened.
pub fn emblems_at(level: u32) -> usize {
    EMBLEMS.iter().filter(|e| level >= e.1).count()
}

/// The emblem worn at `level`: the chosen one if it is open, else the newest open one, else none.
pub fn worn_emblem(chosen: Option<usize>, level: u32) -> Option<usize> {
    let open = emblems_at(level);
    match chosen {
        Some(i) if i < open => Some(i),
        _ => open.checked_sub(1),
    }
}

/// The Hearth Mark talisman: its five ranks, each handed over at a level, and the stats that grow with every level.
pub const MARK_KEYS: [&str; 5] = [
    "orvale:hearth_mark_1",
    "orvale:hearth_mark_2",
    "orvale:hearth_mark_3",
    "orvale:hearth_mark_4",
    "orvale:hearth_mark_5",
];
/// The level that hands over each rank.
pub const MARK_AT: [u32; 5] = [5, 20, 40, 70, 100];

/// The stat a carried Hearth Mark of `rank` (1 to 5) adds for each Hearth Level: Health from the start, Defense from
/// rank 3, Magic Find from rank 5.
pub fn mark_per_level(rank: u8) -> Vec<(Stat, f32)> {
    let mut v = vec![(Stat::Health, 0.5)];
    if rank >= 3 {
        v.push((Stat::Defense, 0.2));
    }
    if rank >= 5 {
        v.push((Stat::MagicFind, 0.1));
    }
    v
}

/// What reaching one level gives.
#[derive(Clone, Debug, PartialEq)]
pub enum Reward {
    /// A permanent stat boost.
    Stat(Stat, f32),
    /// A new title (index into `TITLES`).
    Title(usize),
    /// A new emblem (index into `EMBLEMS`).
    Emblem(usize),
    /// A Hearth Mark rank (1 to 5) handed over, replacing the lower one.
    Mark(u8),
    /// More room in the Talismans bag.
    BagRoom(usize),
    /// Experience Bottles handed over.
    Bottles(u32),
}

impl Reward {
    /// One line for the toast's detail and the pages ("+1 Health").
    pub fn line(&self) -> String {
        match self {
            Reward::Stat(s, v) => crate::stats::line_text(*s, *v),
            Reward::Title(i) => format!("Title: {}", TITLES[(*i).min(TITLES.len() - 1)].name),
            Reward::Emblem(i) => format!("Emblem: {}", EMBLEMS[(*i).min(EMBLEMS.len() - 1)].0),
            Reward::Mark(r) => format!("Hearth Mark rank {r}"),
            Reward::BagRoom(n) => format!("+{n} Talismans bag room"),
            Reward::Bottles(n) => format!("{n} Experience Bottle"),
        }
    }
}

/// Levels that add bag room, and how much each adds.
pub const ROOM_AT: [u32; 5] = [15, 35, 55, 75, 95];
pub const ROOM_STEP: usize = 2;

/// Talismans bag room the level has opened.
pub fn room_for(level: u32) -> usize {
    ROOM_AT.iter().filter(|l| level >= **l).count() * ROOM_STEP
}

/// The rewards of reaching exactly `level` (1 to `LEVEL_CAP`). The numbers are first picks for Nate to tune.
pub fn rewards_at(level: u32) -> Vec<Reward> {
    if level == 0 || level > LEVEL_CAP {
        return Vec::new();
    }
    let mut r = vec![Reward::Stat(Stat::Health, 1.0)];
    if level % 5 == 0 {
        r.push(match (level / 5) % 4 {
            0 => Reward::Stat(Stat::Intelligence, 2.0),
            1 => Reward::Stat(Stat::Defense, 2.0),
            2 => Reward::Stat(Stat::Strength, 1.0),
            _ => Reward::Stat(Stat::MagicFind, 1.0),
        });
    }
    if level % 10 == 0 {
        r.push(Reward::Title((level / 10) as usize));
        r.push(Reward::Emblem((level / 10) as usize - 1));
    }
    if let Some(i) = MARK_AT.iter().position(|l| *l == level) {
        r.push(Reward::Mark(i as u8 + 1));
    }
    if ROOM_AT.contains(&level) {
        r.push(Reward::BagRoom(ROOM_STEP));
    }
    if level % 10 == 5 {
        r.push(Reward::Bottles(1));
    }
    r
}

/// The stat boosts every level up to `level` has given, summed by stat, in stat order.
pub fn stat_total(level: u32) -> Vec<(Stat, f32)> {
    let mut out: Vec<(Stat, f32)> = Vec::new();
    for n in 1..=level.min(LEVEL_CAP) {
        for r in rewards_at(n) {
            if let Reward::Stat(s, v) = r {
                match out.iter_mut().find(|(t, _)| *t == s) {
                    Some(e) => e.1 += v,
                    None => out.push((s, v)),
                }
            }
        }
    }
    out
}

/// The next level at or after `from` that gives more than the usual stat line (a title, a Mark, room), if any.
pub fn next_milestone(from: u32) -> Option<u32> {
    (from..=LEVEL_CAP).find(|n| {
        rewards_at(*n)
            .iter()
            .any(|r| !matches!(r, Reward::Stat(..)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_curve_is_monotonic_and_levels_round_trip() {
        let mut last = 0;
        for l in 0..=LEVEL_CAP {
            let t = total_for(l);
            assert!(l == 0 || t > last);
            assert_eq!(level_for(t), l);
            if l > 0 {
                assert_eq!(level_for(t - 1), l - 1);
            }
            last = t;
        }
        assert_eq!(level_for(u32::MAX), LEVEL_CAP);
        assert_eq!(total_for(LEVEL_CAP), 9950);
        assert_eq!(progress(0), (0, 0, 50));
        assert_eq!(progress(75), (1, 25, 51));
        assert_eq!(progress(20_000), (LEVEL_CAP, 1, 1));
    }

    #[test]
    fn rewards_follow_the_schedule() {
        assert!(rewards_at(0).is_empty() && rewards_at(101).is_empty());
        assert_eq!(rewards_at(1), vec![Reward::Stat(Stat::Health, 1.0)]);
        let r10 = rewards_at(10);
        assert!(r10.contains(&Reward::Title(1)) && r10.contains(&Reward::Emblem(0)));
        assert!(rewards_at(5).contains(&Reward::Mark(1)));
        assert!(rewards_at(100).contains(&Reward::Mark(5)));
        assert!(rewards_at(15).contains(&Reward::BagRoom(ROOM_STEP)));
        assert_eq!(room_for(14), 0);
        assert_eq!(room_for(100), ROOM_AT.len() * ROOM_STEP);
        // Every title and emblem is handed out exactly once.
        let all: Vec<Reward> = (1..=LEVEL_CAP).flat_map(rewards_at).collect();
        for i in 1..TITLES.len() {
            assert_eq!(all.iter().filter(|r| **r == Reward::Title(i)).count(), 1);
        }
        for i in 0..EMBLEMS.len() {
            assert_eq!(all.iter().filter(|r| **r == Reward::Emblem(i)).count(), 1);
        }
        assert_eq!(title_of(9).name, "Newcomer");
        assert_eq!(title_of(10).name, "Wayfarer");
        assert_eq!(title_of(100).name, "Cairnbound");
        assert_eq!(emblems_at(35), 3);
        assert_eq!(next_milestone(1), Some(5));
        assert_eq!(next_milestone(101), None);
    }

    #[test]
    fn the_worn_emblem_is_the_chosen_open_one_or_the_newest() {
        assert_eq!(worn_emblem(None, 5), None);
        assert_eq!(worn_emblem(None, 35), Some(2));
        assert_eq!(worn_emblem(Some(0), 35), Some(0));
        assert_eq!(worn_emblem(Some(7), 35), Some(2));
    }

    #[test]
    fn stat_totals_add_every_level() {
        let t = stat_total(10);
        let health = t.iter().find(|(s, _)| *s == Stat::Health).unwrap().1;
        assert_eq!(health, 10.0);
        assert!(stat_total(0).is_empty());
    }

    #[test]
    fn the_ledger_counts_each_find_once_and_round_trips() {
        let mut l = Ledger::default();
        assert!(l.record(Find::Biome, "forest"));
        assert!(!l.record(Find::Biome, "forest"));
        assert!(l.record(Find::Slay, "zombie"));
        assert_eq!(l.count(Find::Biome), 1);
        assert!(l.has(Find::Slay, "zombie"));
        let back: Vec<_> = l.finds().collect();
        assert_eq!(back.len(), 2);
    }
}
