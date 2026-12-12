//! Companions: critters who keep you company and lend you their stats. They are their own kind of item
//! (`Layer::Companion`), and they work much like talismans (Nate, 12 Dec 2026: "pets is revamped to be like the
//! talismans almost"):
//! - The Companions pen has no slots: it holds up to `capacity` companions and keeps them sorted, rarest first. It
//!   starts at `START_CAPACITY`; later upgrades add `UPGRADE_STEP` at a time. Companions go in and out the same way
//!   talismans do (shift-click, drag, drop anywhere on it).
//! - Unlike talismans, only one companion counts: the one at your side, picked in the pen. A companion carried in the
//!   Pack lends nothing.
//! - A companion levels from 1 to `MAX_LEVEL` while it is at your side: every skill XP it sees in its own skill feeds
//!   it, and a General companion is fed by every skill. Its stats grow with its level, and each one has two perks that
//!   open at set levels. Rarer companions need more XP a level.
//!
//! XP is kept per companion key, in the pen, so a companion keeps its level when it is taken out and put back.
//! Each companion's item (name, recipe) is in `data::ITEMS`; this table adds what only a companion has. A test checks
//! the two tables match. Until critters roam the world, each one is befriended at the Workbench with its favourite
//! treats (its recipe).

use super::item::{Gear, Layer};
use super::profile::Profile;
use super::rarity::Rarity;
use crate::buttons::Skill;
use crate::stats::Stat;

/// How many companions the pen holds at the start.
pub const START_CAPACITY: usize = 6;
/// How many more each later pen upgrade adds.
pub const UPGRADE_STEP: usize = 3;
/// The highest level a companion reaches.
pub const MAX_LEVEL: u32 = 50;

/// Which critter model a companion is drawn with (`companion_forge`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Critter {
    Cat,
    Owl,
    Fox,
    Tortoise,
    Hedgehog,
    Mole,
    Bee,
    Hen,
    Frog,
    Otter,
    Wolf,
    Drake,
}

/// A bonus that opens at a level: a name for the page and one more stat line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Perk {
    pub level: u32,
    pub name: &'static str,
    pub stat: Stat,
    pub amount: f32,
}

/// What only a companion has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Companion {
    pub key: &'static str,
    /// The skill whose XP feeds it. General is fed by every skill.
    pub skill: Skill,
    pub rarity: Rarity,
    pub critter: Critter,
    /// Each stat at level 1 and at `MAX_LEVEL`; levels between grow evenly.
    pub stats: &'static [(Stat, f32, f32)],
    /// Two perks, lowest level first.
    pub perks: &'static [Perk],
    /// One line for the tooltip and the page.
    pub lore: &'static str,
}

const fn perk(level: u32, name: &'static str, stat: Stat, amount: f32) -> Perk {
    Perk {
        level,
        name,
        stat,
        amount,
    }
}

use Rarity::{Common, Epic, Legendary, Rare, Uncommon};
use Stat::*;

/// Every companion, by skill (General, Foraging, Mining, Farming, Fishing, Combat), the commoner one first.
pub const ALL: &[Companion] = &[
    Companion {
        key: "orvale:hearth_cat",
        skill: Skill::General,
        rarity: Common,
        critter: Critter::Cat,
        stats: &[(Health, 5.0, 40.0), (Defense, 1.0, 10.0)],
        perks: &[
            perk(10, "Warm Lap", Regeneration, 2.0),
            perk(30, "Nine Lives", Health, 25.0),
        ],
        lore: "Sleeps on the warmest stone in the village.",
    },
    Companion {
        key: "orvale:cairn_owl",
        skill: Skill::General,
        rarity: Legendary,
        critter: Critter::Owl,
        stats: &[(Intelligence, 10.0, 60.0), (MagicFind, 1.0, 10.0)],
        perks: &[
            perk(15, "Night Watch", Speed, 10.0),
            perk(35, "Old Wisdom", XpGain, 5.0),
        ],
        lore: "Has watched the cairn longer than the village has stood.",
    },
    Companion {
        key: "orvale:ember_fox",
        skill: Skill::Foraging,
        rarity: Uncommon,
        critter: Critter::Fox,
        stats: &[(ForagingFortune, 3.0, 35.0), (ChopPower, 1.0, 10.0)],
        perks: &[
            perk(10, "Den Sense", WisdomForaging, 3.0),
            perk(25, "Ember Tail", Speed, 8.0),
        ],
        lore: "Its tail glows like a coal when it is pleased.",
    },
    Companion {
        key: "orvale:moss_tortoise",
        skill: Skill::Foraging,
        rarity: Rare,
        critter: Critter::Tortoise,
        stats: &[(Defense, 5.0, 45.0), (ForagingFortune, 2.0, 20.0)],
        perks: &[
            perk(15, "Shell Garden", Health, 20.0),
            perk(35, "Old Grove", ChopPower, 8.0),
        ],
        lore: "A little garden grows on its shell, a season at a time.",
    },
    Companion {
        key: "orvale:burrow_hedgehog",
        skill: Skill::Mining,
        rarity: Common,
        critter: Critter::Hedgehog,
        stats: &[(MiningSpeed, 2.0, 25.0), (Defense, 1.0, 8.0)],
        perks: &[
            perk(10, "Quills", Defense, 5.0),
            perk(30, "Vein Nose", MiningFortune, 10.0),
        ],
        lore: "Snuffles at the rock until you dig where it points.",
    },
    Companion {
        key: "orvale:deep_mole",
        skill: Skill::Mining,
        rarity: Epic,
        critter: Critter::Mole,
        stats: &[(MiningFortune, 5.0, 50.0), (BreakingPower, 1.0, 6.0)],
        perks: &[
            perk(15, "Tunnel Sense", MiningSpeed, 12.0),
            perk(35, "Deep Breath", PressureResist, 10.0),
        ],
        lore: "Blind as a stone, and never once lost underground.",
    },
    Companion {
        key: "orvale:meadow_bee",
        skill: Skill::Farming,
        rarity: Common,
        critter: Critter::Bee,
        stats: &[(FarmingFortune, 3.0, 30.0), (Speed, 1.0, 5.0)],
        perks: &[
            perk(10, "Pollen Trail", WisdomFarming, 3.0),
            perk(30, "Busy Wings", FarmingFortune, 10.0),
        ],
        lore: "Hums the same tune as the wind over the wheat.",
    },
    Companion {
        key: "orvale:harvest_hen",
        skill: Skill::Farming,
        rarity: Uncommon,
        critter: Critter::Hen,
        stats: &[(FarmingFortune, 2.0, 25.0), (Health, 2.0, 20.0)],
        perks: &[
            perk(10, "Early Riser", Speed, 5.0),
            perk(25, "Golden Egg", MagicFind, 3.0),
        ],
        lore: "Up before the sun, and loud about it.",
    },
    Companion {
        key: "orvale:pond_frog",
        skill: Skill::Fishing,
        rarity: Common,
        critter: Critter::Frog,
        stats: &[(FishingSpeed, 2.0, 20.0), (Respiration, 1.0, 8.0)],
        perks: &[
            perk(10, "Lily Leap", Speed, 5.0),
            perk(30, "Long Tongue", FishingSpeed, 8.0),
        ],
        lore: "Knows every lily pad by name.",
    },
    Companion {
        key: "orvale:river_otter",
        skill: Skill::Fishing,
        rarity: Rare,
        critter: Critter::Otter,
        stats: &[(FishingSpeed, 3.0, 30.0), (WisdomFishing, 1.0, 8.0)],
        perks: &[
            perk(15, "Pearl Diver", MagicFind, 4.0),
            perk(35, "Strong Current", FishingSpeed, 10.0),
        ],
        lore: "Floats on its back and lets the river do the work.",
    },
    Companion {
        key: "orvale:ridge_wolf",
        skill: Skill::Combat,
        rarity: Rare,
        critter: Critter::Wolf,
        stats: &[(Strength, 3.0, 35.0), (CritChance, 1.0, 10.0)],
        perks: &[
            perk(15, "Pack Hunter", CritDamage, 15.0),
            perk(35, "Howl", Speed, 10.0),
        ],
        lore: "Came down from the ridges one winter and stayed.",
    },
    Companion {
        key: "orvale:ember_drake",
        skill: Skill::Combat,
        rarity: Epic,
        critter: Critter::Drake,
        stats: &[(Strength, 5.0, 50.0), (CritDamage, 3.0, 30.0)],
        perks: &[
            perk(15, "Hot Blood", Health, 30.0),
            perk(40, "Wingbeat", AttackSpeed, 10.0),
        ],
        lore: "Hatched in a forge fire. Still thinks the anvil is its mother.",
    },
];

/// A companion's data by its item key (with or without the `orvale:` namespace).
pub fn of(key: &str) -> Option<&'static Companion> {
    let bare = crate::ids::bare(key);
    ALL.iter().find(|c| crate::ids::bare(c.key) == bare)
}

/// Whether a piece of gear is a companion.
pub fn is_companion(gear: &Gear) -> bool {
    matches!(gear.def().map(|d| d.layer), Some(Layer::Companion))
}

/// The companion's name from its item.
pub fn name(c: &Companion) -> &'static str {
    super::data::item(c.key).map_or(c.key, |d| d.name)
}

/// How much more XP a level needs than a Common one, in percent.
const fn xp_scale(r: Rarity) -> u64 {
    match r {
        Rarity::Common => 100,
        Rarity::Uncommon => 125,
        Rarity::Rare => 150,
        Rarity::Epic => 200,
        _ => 300,
    }
}

/// Total XP that reaches `level` for a companion of rarity `r`. Level 1 needs none; each level after needs 10 XP more
/// than the one before (10, 20, 30, ...), times the rarity's scale.
pub const fn xp_for(level: u32, r: Rarity) -> u64 {
    let n = level as u64;
    if n <= 1 {
        return 0;
    }
    10 * n * (n - 1) / 2 * xp_scale(r) / 100
}

/// The level a total of XP reaches, 1 to `MAX_LEVEL`.
pub fn level_for(xp: u64, r: Rarity) -> u32 {
    let mut n = 1;
    while n < MAX_LEVEL && xp_for(n + 1, r) <= xp {
        n += 1;
    }
    n
}

/// The level, XP into it and XP the next level needs. At `MAX_LEVEL` the need is 0.
pub fn progress(xp: u64, r: Rarity) -> (u32, u64, u64) {
    let level = level_for(xp, r);
    if level >= MAX_LEVEL {
        return (level, 0, 0);
    }
    let lo = xp_for(level, r);
    (level, xp - lo, xp_for(level + 1, r) - lo)
}

/// A stat's value at `level`: even steps from its level 1 value to its `MAX_LEVEL` value, rounded to a whole number.
pub fn value_at(at1: f32, at_max: f32, level: u32) -> f32 {
    let t = (level.clamp(1, MAX_LEVEL) - 1) as f32 / (MAX_LEVEL - 1) as f32;
    (at1 + (at_max - at1) * t).round()
}

/// A companion's stat lines at `level`: its own stats, then each perk that is open, by its name. Perks that add to a
/// stat it already has stay separate rows, so the breakdown shows where each part comes from.
pub fn lines_at(c: &Companion, level: u32) -> Vec<(Stat, f32, &'static str)> {
    let own = c
        .stats
        .iter()
        .map(|&(s, a, b)| (s, value_at(a, b, level), "Level"));
    let perks = c
        .perks
        .iter()
        .filter(|p| level >= p.level)
        .map(|p| (p.stat, p.amount, p.name));
    own.chain(perks).collect()
}

/// Where a companion first appears in `ALL`: the pen sorts by this after rarity.
fn order(key: &str) -> usize {
    of(key)
        .and_then(|c| ALL.iter().position(|x| x.key == c.key))
        .unwrap_or(usize::MAX)
}

/// The order the pen keeps: rarest first, then table order, then by key.
fn sort_key(gear: &Gear) -> (std::cmp::Reverse<Rarity>, usize, &'static str) {
    (
        std::cmp::Reverse(super::rarity::of_gear(gear)),
        order(gear.item),
        gear.item,
    )
}

/// Why the pen refused a companion. A refused add changes nothing.
#[derive(Clone, Debug, PartialEq)]
pub enum PenError {
    /// The pen is at its capacity.
    Full,
    /// Only companions go in the pen.
    NotCompanion,
}

/// The Companions pen: no slots, sorted, up to `capacity` companions, one of them at your side. It also keeps each
/// companion's XP by key, so a level survives a trip to the Pack.
#[derive(Clone, Debug, PartialEq)]
pub struct CompanionPen {
    items: Vec<Gear>,
    capacity: usize,
    /// The key of the companion at your side. Always one that is in the pen.
    active: Option<&'static str>,
    /// XP per companion key, in the order first fed.
    xp: Vec<(&'static str, u64)>,
    /// How the companion at your side shows in the world (the pen page's options).
    pub show: Show,
}

/// How the companion at your side shows in the world: the options on the pen page. Saved with the pen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Show {
    /// Drawn in the world at all. Its stats count either way.
    pub visible: bool,
    /// Floats on your right (or your left).
    pub right: bool,
    /// The smaller of the two sizes.
    pub small: bool,
    /// Bobs up and down (or holds still).
    pub bob: bool,
}

impl Default for Show {
    fn default() -> Self {
        Show {
            visible: true,
            right: true,
            small: false,
            bob: true,
        }
    }
}

impl Show {
    /// The save line's words, in order: `shown|hidden right|left normal|small bob|still`.
    pub fn words(&self) -> [&'static str; 4] {
        [
            if self.visible { "shown" } else { "hidden" },
            if self.right { "right" } else { "left" },
            if self.small { "small" } else { "normal" },
            if self.bob { "bob" } else { "still" },
        ]
    }

    /// Reads the save line's words back; an unknown word keeps the default.
    pub fn from_words(w: &[&str]) -> Show {
        let d = Show::default();
        let at = |i: usize| w.get(i).copied().unwrap_or("");
        Show {
            visible: at(0) != "hidden" && d.visible,
            right: at(1) != "left" && d.right,
            small: at(2) == "small",
            bob: at(3) != "still" && d.bob,
        }
    }
}

impl Default for CompanionPen {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            capacity: START_CAPACITY,
            active: None,
            xp: Vec::new(),
            show: Show::default(),
        }
    }
}

impl CompanionPen {
    /// The companions inside, in the pen's sorted order.
    pub fn items(&self) -> &[Gear] {
        &self.items
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn is_full(&self) -> bool {
        self.items.len() >= self.capacity
    }

    /// Sets the capacity (an upgrade, or a save). Never below what the pen already holds, so nothing is lost.
    pub fn set_capacity(&mut self, n: usize) {
        self.capacity = n.max(self.items.len());
    }

    /// Where `gear` would land if it were put in now.
    pub fn landing(&self, gear: &Gear) -> usize {
        let k = sort_key(gear);
        self.items.iter().take_while(|g| sort_key(g) <= k).count()
    }

    /// Puts a companion in and returns the index it landed at. The first companion in an empty pen comes to your side.
    pub fn insert(&mut self, gear: Gear) -> Result<usize, (PenError, Gear)> {
        if !is_companion(&gear) {
            return Err((PenError::NotCompanion, gear));
        }
        if self.is_full() {
            return Err((PenError::Full, gear));
        }
        let at = self.landing(&gear);
        if self.active.is_none() {
            self.active = Some(gear.item);
        }
        self.items.insert(at, gear);
        Ok(at)
    }

    /// Takes the companion at `index` out of the pen. If it was at your side and no other of its kind is left, nobody
    /// is at your side until one is picked.
    pub fn take(&mut self, index: usize) -> Option<Gear> {
        if index >= self.items.len() {
            return None;
        }
        let gear = self.items.remove(index);
        if self.active == Some(gear.item) && !self.items.iter().any(|g| g.item == gear.item) {
            self.active = None;
        }
        Some(gear)
    }

    /// Loads a companion from a save without the capacity check; `set_capacity` then keeps it.
    pub fn restore(&mut self, gear: Gear) {
        if is_companion(&gear) {
            let at = self.landing(&gear);
            self.items.insert(at, gear);
            self.capacity = self.capacity.max(self.items.len());
        }
    }

    /// The companion at your side, if any.
    pub fn active(&self) -> Option<&Gear> {
        let key = self.active?;
        self.items.iter().find(|g| g.item == key)
    }

    /// The key of the companion at your side.
    pub fn active_key(&self) -> Option<&'static str> {
        self.active
    }

    /// Brings the companion `key` to your side. False, and nothing changes, if it is not in the pen.
    pub fn set_active(&mut self, key: &str) -> bool {
        match self
            .items
            .iter()
            .find(|g| g.item == key || crate::ids::bare(g.item) == key)
        {
            Some(g) => {
                self.active = Some(g.item);
                true
            }
            None => false,
        }
    }

    /// Clicking a companion in the pen: brings it to your side, or sends it back to the pen if it already is.
    /// Returns true when it is at your side afterwards.
    pub fn toggle(&mut self, index: usize) -> bool {
        let Some(key) = self.items.get(index).map(|g| g.item) else {
            return false;
        };
        if self.active == Some(key) {
            self.active = None;
            false
        } else {
            self.active = Some(key);
            true
        }
    }

    /// Sends the companion at your side back to the pen.
    pub fn dismiss(&mut self) {
        self.active = None;
    }

    /// The XP a companion has, by key.
    pub fn xp_of(&self, key: &str) -> u64 {
        self.xp
            .iter()
            .find(|(k, _)| *k == key || crate::ids::bare(k) == crate::ids::bare(key))
            .map_or(0, |(_, x)| *x)
    }

    /// Sets a companion's XP (a save, or a test). Unknown keys are ignored.
    pub fn set_xp(&mut self, key: &str, xp: u64) {
        let Some(c) = of(key) else { return };
        match self.xp.iter_mut().find(|(k, _)| *k == c.key) {
            Some((_, x)) => *x = xp,
            None => self.xp.push((c.key, xp)),
        }
    }

    /// Every companion's XP, for the save.
    pub fn all_xp(&self) -> &[(&'static str, u64)] {
        &self.xp
    }

    /// A companion's level from its XP.
    pub fn level_of(&self, key: &str) -> u32 {
        of(key).map_or(1, |c| level_for(self.xp_of(key), c.rarity))
    }
}

/// A level a companion reached.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelUp {
    pub key: &'static str,
    pub level: u32,
}

/// Feeds the companion at your side with skill XP from a press: all of it when the press's skill is the companion's,
/// or when the companion is a General one; none otherwise. Returns the new level when it went up.
pub fn feed(profile: &mut Profile, skill: Skill, xp: u64) -> Option<LevelUp> {
    let pen = &mut profile.companions;
    let key = pen.active?;
    let c = of(key)?;
    if xp == 0 || (c.skill != skill && c.skill != Skill::General) {
        return None;
    }
    let before = pen.level_of(key);
    let now_xp = pen.xp_of(key).saturating_add(xp);
    pen.set_xp(key, now_xp);
    let after = pen.level_of(key);
    (after > before).then_some(LevelUp { key, level: after })
}

/// The stat lines the companion at your side adds: `(stat, value, label)`, the label being "Level" for its own stats
/// or a perk's name.
pub fn active_lines(profile: &Profile) -> Vec<(Stat, f32, &'static str)> {
    let Some(gear) = profile.companions.active() else {
        return Vec::new();
    };
    let Some(c) = of(gear.item) else {
        return Vec::new();
    };
    lines_at(c, profile.companions.level_of(c.key))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::data;

    #[test]
    fn every_companion_has_an_item_and_every_companion_item_has_a_row() {
        for c in ALL {
            let def = data::item(c.key).unwrap_or_else(|| panic!("{} has no item", c.key));
            assert_eq!(def.layer, Layer::Companion, "{}", c.key);
            assert!(!def.recipe.is_empty(), "{} has no way to get it", c.key);
        }
        for def in data::ITEMS.iter().filter(|d| d.layer == Layer::Companion) {
            assert!(of(def.key).is_some(), "{} has no companion row", def.key);
        }
    }

    #[test]
    fn keys_are_unique_and_every_companion_grows_and_has_two_perks_in_order() {
        let mut keys: Vec<&str> = ALL.iter().map(|c| c.key).collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), ALL.len());
        for c in ALL {
            assert!(!c.stats.is_empty(), "{}", c.key);
            for &(_, a, b) in c.stats {
                assert!(b > a && a > 0.0, "{} must grow", c.key);
            }
            assert_eq!(c.perks.len(), 2, "{}", c.key);
            assert!(c.perks[0].level < c.perks[1].level, "{}", c.key);
            assert!(c.perks.iter().all(|p| p.level > 1 && p.level <= MAX_LEVEL));
        }
    }

    #[test]
    fn levels_run_from_one_to_the_cap_and_rarer_ones_need_more() {
        assert_eq!(level_for(0, Common), 1);
        assert_eq!(xp_for(2, Common), 10);
        assert_eq!(xp_for(3, Common), 30);
        assert_eq!(level_for(29, Common), 2);
        assert_eq!(level_for(30, Common), 3);
        assert_eq!(level_for(u64::MAX, Legendary), MAX_LEVEL);
        assert!(xp_for(20, Legendary) > xp_for(20, Common));
        assert_eq!(progress(xp_for(MAX_LEVEL, Rare), Rare), (MAX_LEVEL, 0, 0));
        let (l, into, need) = progress(35, Common);
        assert_eq!((l, into, need), (3, 5, 30));
    }

    #[test]
    fn stats_grow_evenly_and_perks_open_at_their_level() {
        let fox = of("ember_fox").unwrap();
        let at = |lvl| lines_at(fox, lvl);
        assert_eq!(at(1)[0].1, 3.0);
        assert_eq!(at(MAX_LEVEL)[0].1, 35.0);
        assert_eq!(at(9).len(), 2);
        assert_eq!(at(10).len(), 3);
        assert_eq!(at(10)[2].2, "Den Sense");
        assert_eq!(at(25).len(), 4);
    }

    #[test]
    fn the_pen_sorts_rarest_first_and_the_first_in_comes_to_your_side() {
        let mut pen = CompanionPen::default();
        assert_eq!(pen.insert(Gear::new("orvale:hearth_cat")), Ok(0));
        assert_eq!(pen.active_key(), Some("orvale:hearth_cat"));
        assert_eq!(pen.insert(Gear::new("orvale:cairn_owl")), Ok(0));
        assert_eq!(pen.insert(Gear::new("orvale:ember_fox")), Ok(1));
        assert_eq!(
            pen.active_key(),
            Some("orvale:hearth_cat"),
            "the side stays"
        );
        assert!(pen.insert(Gear::new("orvale:oak_axe")).is_err());
        pen.set_capacity(3);
        assert!(matches!(
            pen.insert(Gear::new("orvale:pond_frog")),
            Err((PenError::Full, _))
        ));
    }

    #[test]
    fn clicking_toggles_the_side_and_taking_it_out_clears_it() {
        let mut pen = CompanionPen::default();
        pen.insert(Gear::new("orvale:hearth_cat")).unwrap();
        pen.insert(Gear::new("orvale:ember_fox")).unwrap();
        let fox = pen
            .items()
            .iter()
            .position(|g| g.item == "orvale:ember_fox")
            .unwrap();
        assert!(pen.toggle(fox));
        assert_eq!(pen.active_key(), Some("orvale:ember_fox"));
        assert!(!pen.toggle(fox));
        assert_eq!(pen.active_key(), None);
        assert!(pen.toggle(fox));
        pen.take(fox);
        assert_eq!(pen.active_key(), None);
        assert!(pen.active().is_none());
    }

    #[test]
    fn only_the_companion_at_your_side_is_fed_and_counts() {
        let mut p = Profile::new();
        assert!(active_lines(&p).is_empty());
        p.companions.insert(Gear::new("orvale:ember_fox")).unwrap();
        assert_eq!(active_lines(&p)[0], (ForagingFortune, 3.0, "Level"));
        // Mining XP does not feed a Foraging fox; Foraging XP does, and enough of it levels it.
        assert_eq!(feed(&mut p, Skill::Mining, 100), None);
        assert_eq!(p.companions.xp_of("orvale:ember_fox"), 0);
        let up = feed(&mut p, Skill::Foraging, xp_for(10, Uncommon));
        assert_eq!(
            up,
            Some(LevelUp {
                key: "orvale:ember_fox",
                level: 10
            })
        );
        assert_eq!(active_lines(&p).len(), 3, "Den Sense opened");
        // A General companion takes every skill's XP. The fox keeps its XP out of the pen.
        p.companions.insert(Gear::new("orvale:hearth_cat")).unwrap();
        p.companions.set_active("orvale:hearth_cat");
        feed(&mut p, Skill::Mining, 40);
        assert_eq!(p.companions.xp_of("orvale:hearth_cat"), 40);
        let fox = p
            .companions
            .items()
            .iter()
            .position(|g| g.item == "orvale:ember_fox")
            .unwrap();
        p.companions.take(fox);
        assert_eq!(p.companions.level_of("orvale:ember_fox"), 10);
    }
}
