//! Sacks: the bags that hold only materials, in bulk, apart from the Pack's slots (Nate, 18 Dec 2026).
//!
//! Five sacks live in the Sack of Sacks: Farming, Flower, Foraging, Mining and Combat. Each one accepts a fixed list of
//! materials, and each material belongs to exactly one sack. A sack holds up to its capacity of EACH material it
//! accepts, not of all of them together. Every sack starts at `BASE` (128) per material. Reaching a collection tier in
//! the sack's two anchor collections upgrades the capacity: when both anchors have reached tier N, the sack holds
//! `BASE * 4^N` of each material. A sack's level is N + 1, I to VII, one per rarity (Common to Divine); the badge wears
//! that rarity's colour. Capacity: 128, 512, 2k, 8k, 32k, 131k, 524k. The level is derived from the Collections on
//! every read and never saved. Collections reach level VI; VII is the `/sacks` cheat's until a source is built.
//!
//! The moves are plain: `insert_inventory` puts the Pack's materials in (as far as each material has room),
//! `pickup_all` takes everything out that the Pack has room for, and `take` pulls one material out. Nothing here
//! touches the Collections: counts there are lifetime gathered, and a sack only moves what is already held.
//!
//! The saved form is one `sack <key> <count>` line per stored material (`save/codec.rs`).

use super::collection::{self, Collections, COLLECTION_TIERS};
use super::inventory::{self, Stack};
use super::profile::Profile;
use std::collections::BTreeMap;

/// What every sack holds of each material before any upgrade.
pub const BASE: u32 = 128;
/// The most upgrades a sack takes (one per collection tier).
pub const MAX_TIER: u32 = COLLECTION_TIERS.len() as u32;

/// The five sacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SackKind {
    Farming,
    Flower,
    Foraging,
    Mining,
    Combat,
}

const FARMING: &[&str] = &[
    "orvale:wheat_seeds",
    "orvale:wheat",
    "orvale:barley",
    "orvale:rice",
    "orvale:corn",
    "orvale:cherry",
    "orvale:onion",
    "orvale:apple",
    "orvale:pear",
    "orvale:carrot",
    "orvale:potato",
    "sugarcane",
    "cactus",
    "dirt",
    "orvale:honeycomb",
    "orvale:wool",
];
const FLOWER: &[&str] = &[
    "flower_yellow",
    "flower_blue",
    "poppy",
    "rose",
    "daisy_white",
    "daisy_pink",
    "aster",
    "poppy_orange",
    "heather",
    "marigold",
    "sunflower",
    "lavender",
    "foxglove",
    "clover",
    "yarrow",
    "bluebell",
];
const FORAGING: &[&str] = &[
    "orvale:oak_log",
    "birch",
    "spruce_log",
    "maple_log",
    "cherry_log",
    "acacia_log",
    "willow_log",
    "palm_log",
    "orvale:sap",
    "oak_sapling",
    "mushroom",
    "moss_block",
    "orvale:feather",
];
const MINING: &[&str] = &[
    "cobble",
    "stone",
    "dark_stone",
    "granite",
    "diorite",
    "andesite",
    "slate",
    "calcite",
    "glow_stone",
    "sand",
    "sandstone",
    "gravel",
    "clay",
    "orvale:coal",
    "orvale:iron_bars",
    "orvale:gold_bars",
    "orvale:lapis_lazuli",
    "orvale:gem_dust",
    "orvale:redspark_dust",
    "orvale:diamond",
    "orvale:emerald",
    "orvale:flint",
];
const COMBAT: &[&str] = &[
    "orvale:hide",
    "orvale:antler",
    "orvale:rotting_flesh",
    "orvale:tattered_cloth",
    "orvale:bone",
    "orvale:fox_tail",
    "orvale:egg",
    "orvale:raw_venison",
    "orvale:cooked_venison",
    "orvale:raw_rabbit",
    "orvale:cooked_rabbit",
    "orvale:raw_chicken",
    "orvale:cooked_chicken",
    "orvale:raw_mutton",
    "orvale:cooked_mutton",
    "orvale:raw_pork",
    "orvale:cooked_pork",
];

impl SackKind {
    pub const ALL: [SackKind; 5] = [
        SackKind::Farming,
        SackKind::Flower,
        SackKind::Foraging,
        SackKind::Mining,
        SackKind::Combat,
    ];

    /// The name a capture preset and a script use (`bags_sack_mining`).
    pub const fn key(self) -> &'static str {
        match self {
            SackKind::Farming => "farming",
            SackKind::Flower => "flower",
            SackKind::Foraging => "foraging",
            SackKind::Mining => "mining",
            SackKind::Combat => "combat",
        }
    }

    pub fn from_key(key: &str) -> Option<SackKind> {
        SackKind::ALL.into_iter().find(|k| k.key() == key)
    }

    pub const fn name(self) -> &'static str {
        match self {
            SackKind::Farming => "Farming Sack",
            SackKind::Flower => "Flower Sack",
            SackKind::Foraging => "Foraging Sack",
            SackKind::Mining => "Mining Sack",
            SackKind::Combat => "Combat Sack",
        }
    }

    pub const fn blurb(self) -> &'static str {
        match self {
            SackKind::Farming => "Crops, seeds, wool and honey from the fields.",
            SackKind::Flower => "Every flower of the valley, picked and kept.",
            SackKind::Foraging => "Logs, saplings, sap, mushrooms and moss.",
            SackKind::Mining => "Stone, sand, ores, bars and gems.",
            SackKind::Combat => "What creatures drop, raw, cooked and otherwise.",
        }
    }

    /// The materials this sack accepts, in the order its page shows them.
    pub const fn accepts(self) -> &'static [&'static str] {
        match self {
            SackKind::Farming => FARMING,
            SackKind::Flower => FLOWER,
            SackKind::Foraging => FORAGING,
            SackKind::Mining => MINING,
            SackKind::Combat => COMBAT,
        }
    }

    /// The two collections that upgrade this sack: it reaches tier N when both have reached collection tier N.
    pub const fn anchors(self) -> [&'static str; 2] {
        match self {
            SackKind::Farming => ["orvale:wheat", "orvale:potato"],
            SackKind::Flower => ["poppy", "sunflower"],
            SackKind::Foraging => ["orvale:oak_log", "birch"],
            SackKind::Mining => ["cobble", "orvale:coal"],
            SackKind::Combat => ["orvale:rotting_flesh", "orvale:bone"],
        }
    }

    /// The glyph key the sack's tile and page header draw: the skill's own glyph, or the Flower glyph (`E0B3`).
    pub const fn glyph(self) -> &'static str {
        match self {
            SackKind::Farming => "skill_farming",
            SackKind::Flower => "glyph_E0B3",
            SackKind::Foraging => "skill_foraging",
            SackKind::Mining => "skill_mining",
            SackKind::Combat => "skill_combat",
        }
    }

    /// An item the sack's tile shows as its icon.
    pub const fn icon_item(self) -> &'static str {
        match self {
            SackKind::Farming => "orvale:wheat",
            SackKind::Flower => "poppy",
            SackKind::Foraging => "orvale:oak_log",
            SackKind::Mining => "orvale:coal",
            SackKind::Combat => "orvale:bone",
        }
    }
}

/// The sack that takes material `key`, if any sack does.
pub fn kind_of(key: &str) -> Option<SackKind> {
    SackKind::ALL
        .into_iter()
        .find(|k| k.accepts().contains(&key))
}

/// The sack's own copy of a key (`'static`), for a key read from a save.
pub fn static_key(key: &str) -> Option<&'static str> {
    SackKind::ALL
        .into_iter()
        .flat_map(|k| k.accepts().iter().copied())
        .find(|k| *k == key)
}

/// The collection tier (0 to `MAX_TIER`) both of a sack's anchors have claimed.
pub fn tier(kind: SackKind, c: &Collections) -> u32 {
    kind.anchors()
        .iter()
        .map(|k| c.claimed_tier(k))
        .min()
        .unwrap_or(0)
        .min(MAX_TIER)
}

/// The highest level the collections alone give (level 6); level 7 is only reached by the `/sacks` cheat for now.
pub const MAX_EARNED_LEVEL: u32 = MAX_TIER + 1;
/// The highest sack level: one per rarity, Common (I) to Divine (VII).
pub const MAX_LEVEL: u32 = super::rarity::ALL.len() as u32;

/// The sack's level, 1 to `MAX_LEVEL`: one more than its collection tier, or the `/sacks` cheat's level if higher.
pub fn level(p: &Profile, kind: SackKind) -> u32 {
    (tier(kind, &p.collections) + 1)
        .max(p.sacks.boost)
        .min(MAX_LEVEL)
}

/// How many of each material a sack of `level` holds: 128, then four times as many each level (131k at VI, 524k at VII).
pub const fn capacity_at(level: u32) -> u32 {
    let l = if level < 1 {
        1
    } else if level > MAX_LEVEL {
        MAX_LEVEL
    } else {
        level
    };
    BASE << (2 * (l - 1))
}

/// A level's rarity, which colours the sack's badge: Common at I up to Divine at VII.
pub fn rarity_of(level: u32) -> super::rarity::Rarity {
    super::rarity::ALL[(level.clamp(1, MAX_LEVEL) - 1) as usize]
}

/// How many of each material `kind` holds now.
pub fn capacity(p: &Profile, kind: SackKind) -> u32 {
    capacity_at(level(p, kind))
}

/// What the sacks hold: a count per material (a material lives in one sack only).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sacks {
    held: BTreeMap<&'static str, u32>,
    /// A level the `/sacks` cheat gave every sack (0 for none). Not saved: a load starts clean.
    boost: u32,
}

impl Sacks {
    /// Sets the cheat level (0 clears it).
    pub fn set_boost(&mut self, level: u32) {
        self.boost = level.min(MAX_LEVEL);
    }

    /// How many of `key` are stored.
    pub fn count(&self, key: &str) -> u32 {
        self.held.get(key).copied().unwrap_or(0)
    }

    /// Every material stored in `kind`, in its page order, with its count (zeros left out).
    pub fn stored(&self, kind: SackKind) -> Vec<(&'static str, u32)> {
        kind.accepts()
            .iter()
            .filter_map(|&k| Some((k, self.count(k))).filter(|&(_, n)| n > 0))
            .collect()
    }

    /// Items stored in one sack, all materials together.
    pub fn total(&self, kind: SackKind) -> u64 {
        kind.accepts()
            .iter()
            .map(|&k| u64::from(self.count(k)))
            .sum()
    }

    /// Items stored in every sack.
    pub fn grand_total(&self) -> u64 {
        self.held.values().map(|&n| u64::from(n)).sum()
    }

    /// Every stored material and count, in key order, for the save.
    pub fn items(&self) -> impl Iterator<Item = (&'static str, u32)> + '_ {
        self.held.iter().map(|(&k, &n)| (k, n))
    }

    /// Restores one saved line: the count is kept as written, even over today's capacity (a sack never loses items).
    pub fn restore(&mut self, key: &str, n: u32) -> bool {
        match static_key(key) {
            Some(k) if n > 0 => {
                self.held.insert(k, n);
                true
            }
            Some(_) => true,
            None => false,
        }
    }

    fn add(&mut self, key: &'static str, n: u32) {
        *self.held.entry(key).or_insert(0) += n;
    }

    fn remove(&mut self, key: &str, n: u32) {
        if let Some(c) = self.held.get_mut(key) {
            *c = c.saturating_sub(n);
            if *c == 0 {
                self.held.remove(key);
            }
        }
    }
}

/// How many more of `key` its sack takes now (0 for a material no sack takes).
pub fn room(p: &Profile, key: &str) -> u32 {
    kind_of(key).map_or(0, |k| capacity(p, k).saturating_sub(p.sacks.count(key)))
}

/// Moves up to `n` of `key` from the Pack into its sack. Returns how many moved: the least of `n`, what the bag holds
/// and what the sack has room for.
pub fn deposit(p: &mut Profile, key: &str, n: u32) -> u32 {
    let Some(key) = static_key(key) else {
        return 0;
    };
    let moved = n.min(p.inventory.count(key)).min(room(p, key));
    if moved == 0 || p.inventory.take_material(key, moved).is_err() {
        return 0;
    }
    p.sacks.add(key, moved);
    moved
}

/// Picks up `n` of `key` straight into its sack, ahead of the Pack. Returns how many went in: the least of `n` and
/// what the sack has room for (0 for a material no sack takes).
pub fn absorb(p: &mut Profile, key: &str, n: u32) -> u32 {
    let Some(key) = static_key(key) else {
        return 0;
    };
    let moved = n.min(room(p, key));
    if moved > 0 {
        p.sacks.add(key, moved);
    }
    moved
}

/// Puts the Pack's materials into the sacks, one sack (`Some`) or all five (`None`). Returns how many items moved.
/// Gear and materials no sack takes stay in the bag; so does whatever a full sack has no room for.
pub fn insert_inventory(p: &mut Profile, only: Option<SackKind>) -> u32 {
    let mut keys: Vec<&'static str> = Vec::new();
    for stack in p.inventory.slots().iter().flatten() {
        if let Stack::Material { key, .. } = stack {
            if only.is_none_or(|k| kind_of(key) == Some(k)) && kind_of(key).is_some() {
                keys.push(key);
            }
        }
    }
    keys.sort_unstable();
    keys.dedup();
    keys.into_iter()
        .map(|k| {
            let have = p.inventory.count(k);
            deposit(p, k, have)
        })
        .sum()
}

/// Takes up to `n` of `key` out of its sack into the Pack. Returns how many moved: the least of `n`, what the sack
/// holds and what the bag has room for.
pub fn take(p: &mut Profile, key: &str, n: u32) -> u32 {
    let Some(key) = static_key(key) else {
        return 0;
    };
    let mut want = n.min(p.sacks.count(key));
    // Add all-or-nothing, so settle on the biggest amount the bag takes.
    let room = p.inventory.room_for(key).min(u64::from(u32::MAX)) as u32;
    want = want.min(room);
    if want == 0 || p.inventory.add_material(key, want).is_err() {
        return 0;
    }
    p.sacks.remove(key, want);
    want
}

/// Takes everything out that the bag has room for, one sack (`Some`) or all five (`None`). Returns how many moved.
pub fn pickup_all(p: &mut Profile, only: Option<SackKind>) -> u32 {
    let keys: Vec<&'static str> = p
        .sacks
        .items()
        .map(|(k, _)| k)
        .filter(|k| only.is_none_or(|s| kind_of(k) == Some(s)))
        .collect();
    keys.into_iter()
        .map(|k| {
            let have = p.sacks.count(k);
            take(p, k, have)
        })
        .sum()
}

/// A material's name for a tooltip.
pub fn name_of(key: &str) -> &'static str {
    collection::ladder_for(key)
        .map(|(n, _)| n)
        .or_else(|| super::data::material(key).map(|m| m.name))
        .unwrap_or("Unknown")
}

/// A count in the short form a slot's tag has room for: 987, 1.2k, 32k, 131k.
pub fn short(n: u32) -> String {
    match n {
        0..=999 => n.to_string(),
        1_000..=9_999 => format!("{:.1}k", n as f32 / 1000.0),
        _ => format!("{}k", n / 1000),
    }
}

/// Capture presets only (`+sacks`): fills the sacks with a spread of counts, and gives the Mining sack two upgrades, so
/// the pages have something to show.
pub fn demo_fill(p: &mut Profile) {
    for kind in SackKind::ALL {
        for (i, &key) in kind.accepts().iter().enumerate() {
            // Every third material stays empty; the rest cover short counts, hundreds and thousands.
            let n = match i % 6 {
                0 | 3 => 0,
                1 => 7 + i as u32,
                2 => 128,
                4 => 1_234,
                _ => 42 * (i as u32 + 1),
            };
            p.sacks.restore(key, n);
        }
    }
    for a in SackKind::Mining.anchors() {
        p.collections.record(a, 150);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absorb_fills_the_sack_then_leaves_the_rest() {
        let mut p = Profile::default();
        let cap = capacity(&p, SackKind::Farming);
        assert_eq!(absorb(&mut p, "orvale:wheat", cap + 5), cap);
        assert_eq!(absorb(&mut p, "orvale:wheat", 3), 0);
        assert_eq!(absorb(&mut p, "diamond_nonexistent", 3), 0);
        assert_eq!(p.inventory.count("orvale:wheat"), 0);
    }

    #[test]
    fn every_accepted_key_is_a_real_collection_item_and_lives_in_one_sack() {
        let mut seen = std::collections::BTreeSet::new();
        for kind in SackKind::ALL {
            for &key in kind.accepts() {
                assert!(seen.insert(key), "{key} is in two sacks");
                assert!(
                    collection::ladder_for(key).is_some(),
                    "{key} has no collection"
                );
                assert!(
                    super::super::data::material(key).is_some()
                        || inventory::item_block(key).is_some(),
                    "{key} is not an item"
                );
                assert_eq!(kind_of(key), Some(kind));
            }
            for a in kind.anchors() {
                assert!(collection::ladder_for(a).is_some(), "anchor {a}");
            }
        }
    }

    #[test]
    fn level_and_capacity_follow_the_collection_tiers_and_the_cheat() {
        let mut p = Profile::new();
        assert_eq!(level(&p, SackKind::Mining), 1);
        assert_eq!(capacity(&p, SackKind::Mining), 128);
        p.collections.record("cobble", 40);
        // Only one anchor is at tier II, so the sack stays at level I.
        assert_eq!(level(&p, SackKind::Mining), 1);
        p.collections.record("orvale:coal", 10);
        assert_eq!(level(&p, SackKind::Mining), 2);
        assert_eq!(capacity(&p, SackKind::Mining), 512);
        p.collections.record("cobble", 2000);
        p.collections.record("orvale:coal", 2000);
        assert_eq!(level(&p, SackKind::Mining), MAX_EARNED_LEVEL);
        assert_eq!(capacity(&p, SackKind::Mining), 131_072);
        p.sacks.set_boost(7);
        assert_eq!(level(&p, SackKind::Farming), 7);
        assert_eq!(capacity(&p, SackKind::Farming), 524_288);
        p.sacks.set_boost(0);
        assert_eq!(level(&p, SackKind::Farming), 1);
    }

    #[test]
    fn there_is_one_level_for_each_rarity_and_capacity_grows_fourfold() {
        use super::super::rarity::ALL;
        assert_eq!(MAX_LEVEL as usize, ALL.len());
        for l in 1..=MAX_LEVEL {
            assert_eq!(rarity_of(l), ALL[(l - 1) as usize]);
            if l > 1 {
                assert_eq!(capacity_at(l), capacity_at(l - 1) * 4);
            }
        }
    }

    #[test]
    fn deposit_and_take_move_exactly_what_fits_and_nothing_is_lost() {
        let mut p = Profile::new();
        p.inventory.add_material("cobble", 99).unwrap();
        p.inventory.add_material("cobble", 99).unwrap();
        assert_eq!(deposit(&mut p, "cobble", 150), 128, "capped at the base");
        assert_eq!(p.sacks.count("cobble"), 128);
        assert_eq!(p.inventory.count("cobble"), 70);
        assert_eq!(deposit(&mut p, "cobble", 70), 0, "full");
        assert_eq!(
            p.inventory.count("cobble"),
            70,
            "a refused deposit changes nothing"
        );
        assert_eq!(take(&mut p, "cobble", 100), 100);
        assert_eq!(p.sacks.count("cobble"), 28);
        assert_eq!(p.inventory.count("cobble"), 170);
        assert_eq!(deposit(&mut p, "orvale:feather", 5), 0, "none in the bag");
        assert_eq!(deposit(&mut p, "bedrock", 5), 0, "no sack takes it");
    }

    #[test]
    fn insert_inventory_sorts_by_sack_and_leaves_the_rest() {
        let mut p = Profile::new();
        p.inventory.add_material("poppy", 5).unwrap();
        p.inventory.add_material("orvale:bone", 7).unwrap();
        p.inventory.add_material("orvale:paper", 3).unwrap();
        assert_eq!(insert_inventory(&mut p, Some(SackKind::Flower)), 5);
        assert_eq!(p.inventory.count("orvale:bone"), 7);
        assert_eq!(insert_inventory(&mut p, None), 7);
        assert_eq!(p.inventory.count("orvale:paper"), 3, "paper has no sack");
        assert_eq!(p.sacks.total(SackKind::Combat), 7);
        assert_eq!(p.sacks.grand_total(), 12);
    }

    #[test]
    fn pickup_all_stops_when_the_bag_is_full() {
        let mut p = Profile::new();
        p.sacks.restore("cobble", 100_000);
        let slots = p.inventory.slots().len() as u32;
        let moved = pickup_all(&mut p, Some(SackKind::Mining));
        assert_eq!(moved, slots * inventory::stack_limit("cobble"));
        assert_eq!(p.sacks.count("cobble"), 100_000 - moved);
        assert_eq!(p.inventory.free_slots(), 0);
        assert_eq!(pickup_all(&mut p, None), 0, "a full bag takes nothing");
    }

    #[test]
    fn short_counts_fit_a_slot() {
        assert_eq!(short(0), "0");
        assert_eq!(short(987), "987");
        assert_eq!(short(1234), "1.2k");
        assert_eq!(short(32_768), "32k");
    }
}
