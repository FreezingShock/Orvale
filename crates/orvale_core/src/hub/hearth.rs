//! The Hearth Level's tasks ("Ways to Climb"): every way the game gives Hearth XP, grouped, with what each gives so far
//! and the most it can give. Data only, no drawing. The level is the sum of all of them (`hearth_level`); the rules of the
//! level itself (curve, rewards, titles) are in `gameplay::hearth`.
//!
//! Every task is read from the profile, so nothing is "claimed" and nothing here is saved. The first-time finds
//! (biomes, crafts, catches, kills) live on `profile.hearth` and are recorded by the game as they happen.

use super::{quests, skills::HubSkill};
use crate::gameplay::bestiary;
use crate::gameplay::collection::{tier_of, HEARTH_XP_PER_MILESTONE};
use crate::gameplay::hearth::{self, Find};
use crate::gameplay::profile::Profile;
use crate::gameplay::{data, recipe, stat};

/// One way to earn Hearth XP.
#[derive(Clone, Debug, PartialEq)]
pub struct Task {
    pub name: &'static str,
    /// The rule in one line ("+5 per skill level to Lv 10").
    pub rule: String,
    pub xp: u32,
    /// The most this task can give (0 when open-ended).
    pub max: u32,
}

/// A group of tasks: one page of "Ways to Climb".
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub key: &'static str,
    pub name: &'static str,
    pub sprite: &'static str,
    pub blurb: &'static str,
    pub tasks: Vec<Task>,
}

impl Group {
    pub fn xp(&self) -> u32 {
        self.tasks.iter().map(|t| t.xp).sum()
    }
    pub fn max(&self) -> u32 {
        self.tasks.iter().map(|t| t.max).sum()
    }
}

/// XP a skill level gives, by tier: 5 to Lv 10, 10 to Lv 25, 20 to Lv 40, 30 beyond.
pub fn skill_level_xp(level: u32) -> u32 {
    match level {
        0 | 1 => 0,
        2..=10 => 5,
        11..=25 => 10,
        26..=40 => 20,
        _ => 30,
    }
}

/// XP a skill at `level` has given in all.
pub fn skill_xp_total(level: u32) -> u32 {
    (1..=level).map(skill_level_xp).sum()
}

fn task(name: &'static str, rule: impl Into<String>, xp: u32, max: u32) -> Task {
    Task {
        name,
        rule: rule.into(),
        xp,
        max,
    }
}

/// The key a biome is recorded under (its name as the biome card writes it).
pub fn biome_key(b: terrane_core::terrain::Biome) -> &'static str {
    use terrane_core::terrain::Biome::*;
    match b {
        Ocean => "Ocean",
        Beach => "Beach",
        Meadow => "Meadow",
        Forest => "Forest",
        PineForest => "Pine Forest",
        Autumn => "Autumn",
        Desert => "Desert",
        Snow => "Snow",
        Highland => "Highland",
        Marsh => "Marsh",
        Steppe => "Steppe",
        MapleSpruce => "Maple Spruce Forest",
        Cherry => "Cherry Blossom Forest",
        OldGrowth => "Old Growth Spruce Forest",
    }
}

/// The creature kinds, fish and biomes a first find can name.
pub fn find_keys(kind: Find) -> Vec<String> {
    match kind {
        Find::Biome => [
            "Ocean",
            "Beach",
            "Meadow",
            "Forest",
            "Pine Forest",
            "Autumn",
            "Desert",
            "Snow",
            "Highland",
            "Marsh",
            "Steppe",
            "Maple Spruce Forest",
            "Cherry Blossom Forest",
            "Old Growth Spruce Forest",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect(),
        Find::Catch => crate::fishing::FISH
            .iter()
            .map(|f| f.raw.to_string())
            .collect(),
        Find::Slay => crate::creatures::Kind::ALL
            .iter()
            .map(|k| k.def().name.to_string())
            .collect(),
        Find::Craft => recipe::list().iter().map(|r| r.key.to_string()).collect(),
    }
}

/// How many first finds of a kind exist, and the XP each gives.
fn finds_task(p: &Profile, kind: Find, name: &'static str, what: &str) -> Task {
    let total = match kind {
        Find::Biome => 14,
        Find::Catch => crate::fishing::FISH.len(),
        Find::Slay => crate::creatures::Kind::ALL.len(),
        Find::Craft => recipe::list().len(),
    } as u32;
    let have = (p.hearth.count(kind) as u32).min(total);
    task(
        name,
        format!("+{} for each {what} ({have} / {total})", kind.xp()),
        have * kind.xp(),
        total * kind.xp(),
    )
}

/// Every group, in the order the page lists them.
pub fn groups(p: &Profile) -> Vec<Group> {
    let skill_levels: Vec<u32> = HubSkill::ALL
        .iter()
        .map(|s| super::skills::level(p, *s))
        .collect();
    let skills_xp: u32 = skill_levels.iter().map(|l| skill_xp_total(*l)).sum();
    let skills_max = skill_xp_total(super::skills::LEVEL_CAP) * HubSkill::ALL.len() as u32;
    let stat_levels: u32 = p
        .xp_by_index()
        .iter()
        .map(|&xp| stat::level_from_xp(xp))
        .sum();
    let found = data::MATERIALS
        .iter()
        .filter(|m| p.collections.count(m.key) > 0)
        .count() as u32;
    let tier_xp: u32 = data::MATERIALS
        .iter()
        .map(|m| {
            tier_of(m.key, p.collections.count(m.key)).0
                * crate::gameplay::collection::hearth_xp_for(m.key)
        })
        .sum();
    let tier_xp_max: u32 = data::MATERIALS
        .iter()
        .map(|m| {
            crate::gameplay::collection::tiers_for(m.key).len() as u32
                * crate::gameplay::collection::hearth_xp_for(m.key)
        })
        .sum();
    let n_mats = data::MATERIALS.len() as u32;
    let known = recipe::list()
        .iter()
        .filter(|r| p.collections.recipe_unlocked(r.key))
        .count() as u32;
    let gear = p.equipment.iter().count() as u32;
    let (counted, _) = crate::gameplay::talisman::tally(p);
    let comp_levels: u32 = p
        .companions
        .items()
        .iter()
        .map(|g| p.companions.level_of(g.item).saturating_sub(1))
        .sum();
    let bt = bestiary::HEARTH_XP_PER_TIER;
    let bm = bestiary::HEARTH_XP_PER_MILESTONE;
    let best_max_tiers = bestiary::ENTRIES.len() as u32 * bestiary::MAX_TIER as u32;
    let quest_max: u32 = quests::ALL.iter().map(|q| q.reward).sum();
    vec![
        Group {
            key: "skills",
            name: "Skills",
            sprite: "skills",
            blurb: "Every skill level counts, and the later ones count more.",
            tasks: vec![
                task(
                    "Skill levels",
                    "+5 to Lv 10, +10 to Lv 25, +20 to Lv 40, +30 after",
                    skills_xp,
                    skills_max,
                ),
                task("Stat levels", "+10 per stat level", stat_levels * 10, 0),
                task(
                    "Player level",
                    "+2 per XP level",
                    p.xp.level().min(100) * 2,
                    200,
                ),
            ],
        },
        Group {
            key: "collections",
            name: "Collections",
            sprite: "collections",
            blurb: "Find a material, then gather it in bulk.",
            tasks: vec![
                task(
                    "Materials found",
                    "+5 per new material",
                    found * 5,
                    n_mats * 5,
                ),
                task(
                    "Milestones",
                    format!("+{HEARTH_XP_PER_MILESTONE} per milestone"),
                    tier_xp,
                    tier_xp_max,
                ),
                task(
                    "Recipes learned",
                    "+2 per recipe",
                    known * 2,
                    recipe::list().len() as u32 * 2,
                ),
            ],
        },
        Group {
            key: "exploring",
            name: "Exploring",
            sprite: "map",
            blurb: "Walk into a biome for the first time.",
            tasks: vec![finds_task(p, Find::Biome, "Biomes", "new biome")],
        },
        Group {
            key: "making",
            name: "Making",
            sprite: "workbench",
            blurb: "Make something at a bench for the first time.",
            tasks: vec![finds_task(p, Find::Craft, "First crafts", "new item made")],
        },
        Group {
            key: "hunting",
            name: "Hunting",
            sprite: "glyph_E05B",
            blurb: "Fell each kind of creature once.",
            tasks: vec![
                finds_task(p, Find::Slay, "First kills", "kind of creature"),
                task(
                    "Bestiary tiers",
                    format!("+{bt} per creature tier"),
                    p.bestiary.total_tiers() * bt,
                    best_max_tiers * bt,
                ),
                task(
                    "Bestiary milestones",
                    format!("+{bm} per milestone"),
                    p.bestiary.milestone() * bm,
                    bestiary::MILESTONES * bm,
                ),
            ],
        },
        Group {
            key: "fishing",
            name: "Fishing",
            sprite: "skill_fishing",
            blurb: "Land each kind of fish once.",
            tasks: vec![finds_task(p, Find::Catch, "First catches", "kind of fish")],
        },
        Group {
            key: "quests",
            name: "Quests",
            sprite: "quests",
            blurb: "The village's errands, each with a reward.",
            tasks: vec![task(
                "Quests done",
                "Each quest's reward",
                quests::hearth_xp(p),
                quest_max,
            )],
        },
        Group {
            key: "gear",
            name: "Gear",
            sprite: "talismans",
            blurb: "Wear it, carry it, raise it.",
            tasks: vec![
                task("Gear worn", "+20 per piece worn", gear * 20, 0),
                task(
                    "Talismans carried",
                    "+10 per talisman that counts",
                    counted as u32 * 10,
                    0,
                ),
                task(
                    "Companion levels",
                    "+3 per companion level",
                    comp_levels * 3,
                    0,
                ),
            ],
        },
    ]
}

/// The Hearth Level's state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HearthLevel {
    pub level: u32,
    pub xp: u32,
    /// XP into the current level, and the XP the next level needs.
    pub into: u32,
    pub need: u32,
}

impl HearthLevel {
    /// How full the bar is, 0 to 1.
    pub fn fill(&self) -> f32 {
        self.into as f32 / self.need.max(1) as f32
    }
}

/// Total Hearth XP from every group.
pub fn total_xp(p: &Profile) -> u32 {
    groups(p).iter().map(Group::xp).sum()
}

pub fn hearth_level(p: &Profile) -> HearthLevel {
    let xp = total_xp(p);
    let (level, into, need) = hearth::progress(xp);
    HearthLevel {
        level,
        xp,
        into,
        need,
    }
}

/// Capture presets only: fills the profile with finds and collections until it reaches `level`, then caches it.
pub fn demo_fill(p: &mut Profile, level: u32) {
    for kind in Find::ALL {
        if kind == Find::Craft {
            continue;
        }
        for k in find_keys(kind) {
            p.hearth.record(kind, &k);
        }
    }
    for r in recipe::list().iter().take(12) {
        p.hearth.record(Find::Craft, r.key);
    }
    let keys: Vec<&str> = data::MATERIALS.iter().map(|m| m.key).collect();
    for k in keys {
        if hearth_level(p).level >= level {
            break;
        }
        p.collections.record(k, 120);
    }
    p.sync_hearth();
    p.hearth.told = p.hearth.level;
    p.grant_hearth(5);
}

/// The chips on the Hearth Level page's header.
pub fn group_chip(p: &Profile) -> Vec<(&'static str, String)> {
    let h = hearth_level(p);
    vec![
        ("Hearth Level", h.level.to_string()),
        ("Total XP", h.xp.to_string()),
    ]
}

/// A line of what a group is worth now against what it can give, for the page's bars.
pub fn group_line(g: &Group) -> String {
    match g.max() {
        0 => format!("{} XP", g.xp()),
        m => format!("{} / {m} XP", g.xp().min(m)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_player_is_level_zero_and_every_group_has_tasks() {
        let p = Profile::new();
        let h = hearth_level(&p);
        assert_eq!((h.level, h.into), (0, 0));
        let g = groups(&p);
        assert!(g.len() >= 8);
        assert!(g.iter().all(|g| !g.tasks.is_empty() && !g.name.is_empty()));
    }

    #[test]
    fn skill_levels_pay_by_tier() {
        assert_eq!(skill_level_xp(2), 5);
        assert_eq!(skill_xp_total(10), 45);
        assert_eq!(skill_xp_total(25), 45 + 150);
        assert_eq!(skill_xp_total(50), 45 + 150 + 300 + 300);
    }

    #[test]
    fn first_finds_pay_once_and_cap() {
        let mut p = Profile::new();
        assert!(p.hearth.record(Find::Biome, "Forest"));
        p.hearth.record(Find::Slay, "Zombie");
        let a = total_xp(&p);
        assert_eq!(a, Find::Biome.xp() + Find::Slay.xp());
        p.hearth.record(Find::Biome, "Forest");
        assert_eq!(total_xp(&p), a);
    }

    #[test]
    fn the_total_can_reach_the_cap() {
        // The group maxima must cover the level cap, or the top of the ladder is unreachable.
        let p = Profile::new();
        let max: u32 = groups(&p).iter().map(Group::max).sum();
        assert!(
            max + 1500 >= hearth::total_for(hearth::LEVEL_CAP),
            "capped tasks give {max}"
        );
    }

    #[test]
    fn reaching_levels_grants_marks_stats_and_room() {
        use crate::stats::{totals, Stat};
        let mut p = Profile::new();
        let base = totals(&p).get(Stat::Health);
        p.hearth.level = 5;
        let granted = p.grant_hearth(5);
        assert!(granted.contains(&hearth::Reward::Mark(1)));
        assert_eq!(p.talismans.len(), 1);
        // +5 Health from levels, +5 from the Mark's own line, +0.5 per level from the Mark's growth.
        let hp = totals(&p).get(Stat::Health);
        assert!(
            (hp - base - (5.0 + 5.0 + 2.5)).abs() < 0.01,
            "{hp} vs {base}"
        );
        // Rank 2 replaces rank 1.
        p.hearth.level = 20;
        p.grant_hearth(20);
        assert_eq!(p.talismans.len(), 1);
        assert_eq!(p.talismans.items()[0].item, hearth::MARK_KEYS[1]);
        // Bag room opens with the level.
        p.hearth.level = 15;
        let before = p.talismans.capacity();
        p.hearth.level = 35;
        p.sync_talisman_room();
        assert_eq!(p.talismans.capacity(), before.max(12 + 2 * 2));
    }

    #[test]
    fn the_first_sync_is_silent_and_later_ones_list_new_levels() {
        let mut p = Profile::new();
        for _ in 0..3 {
            p.collections.record("cobble", 500);
        }
        assert!(p.sync_hearth().is_empty());
        let before = p.hearth.level;
        p.collections.record("orvale:coal", 500);
        p.collections.record("sand", 500);
        let new = p.sync_hearth();
        assert_eq!(new.len() as u32, p.hearth.level - before);
        assert!(p.sync_hearth().is_empty());
    }

    #[test]
    fn find_keys_are_listed_for_every_kind() {
        for k in Find::ALL {
            assert!(!find_keys(k).is_empty());
        }
    }
}
