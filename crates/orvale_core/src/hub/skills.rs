//! The Hearthbook's Skills page: seven skills, each with its own page of 50 levels.
//!
//! Five of the seven are trained by a button on the pad (`buttons::Skill`). Enchanting is trained at the enchanting
//! table (`gameplay::enchant::Enchanting`, on the profile). Carpentry has no system yet, so it sits at Lv 1. General is a pad family, not a skill, so it is not
//! listed here: its presses count only toward Hearth Level. Data only, no drawing.
//!
//! A skill page shows its levels 1 to 25 on one screen, and a switcher opens 26 to 50 (`PAGE_LEVELS`).
use std::ops::Range;

use super::{LevelSlot, LevelState, Slot};
use crate::buttons::{self, Skill};
use crate::gameplay::profile::Profile;
use crate::perks::Perk;

/// The highest level a Hearthbook skill shows. The pad's own ledger goes higher; the book stops here.
pub const LEVEL_CAP: u32 = 50;
/// Levels on one screen of a skill page. Two screens make `LEVEL_CAP`.
pub const PAGE_LEVELS: u32 = 25;
/// The switcher's two halves, in order.
pub const HALVES: [&str; 2] = ["1 to 25", "26 to 50"];

/// One skill on the Skills page. The order is the order on the page: five in the top row, two centred below.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HubSkill {
    Combat,
    Mining,
    Foraging,
    Farming,
    Fishing,
    Enchanting,
    Carpentry,
}

impl HubSkill {
    pub const ALL: [HubSkill; 7] = [
        HubSkill::Combat,
        HubSkill::Mining,
        HubSkill::Foraging,
        HubSkill::Farming,
        HubSkill::Fishing,
        HubSkill::Enchanting,
        HubSkill::Carpentry,
    ];

    /// The row sizes on the Skills page: five, then two.
    pub const ROWS: [usize; 2] = [5, 2];

    /// The name a capture preset uses: `hub_track_mining` opens Mining's first half.
    pub const fn key(self) -> &'static str {
        match self {
            HubSkill::Combat => "combat",
            HubSkill::Mining => "mining",
            HubSkill::Foraging => "foraging",
            HubSkill::Farming => "farming",
            HubSkill::Fishing => "fishing",
            HubSkill::Enchanting => "enchanting",
            HubSkill::Carpentry => "carpentry",
        }
    }

    pub fn from_key(k: &str) -> Option<HubSkill> {
        HubSkill::ALL.into_iter().find(|s| s.key() == k)
    }

    pub const fn name(self) -> &'static str {
        match self {
            HubSkill::Combat => "Combat",
            HubSkill::Mining => "Mining",
            HubSkill::Foraging => "Foraging",
            HubSkill::Farming => "Farming",
            HubSkill::Fishing => "Fishing",
            HubSkill::Enchanting => "Enchanting",
            HubSkill::Carpentry => "Carpentry",
        }
    }

    /// The skill's own icon: Nate's skill glyph (`glyphs::skill_glyph`), one per skill, each unique.
    pub const fn sprite(self) -> &'static str {
        match self {
            HubSkill::Combat => "skill_combat",
            HubSkill::Mining => "skill_mining",
            HubSkill::Foraging => "skill_foraging",
            HubSkill::Farming => "skill_farming",
            HubSkill::Fishing => "skill_fishing",
            HubSkill::Enchanting => "skill_enchanting",
            HubSkill::Carpentry => "skill_carpentry",
        }
    }

    /// The pad button that trains this skill, if one exists yet.
    pub const fn button(self) -> Option<Skill> {
        match self {
            HubSkill::Combat => Some(Skill::Combat),
            HubSkill::Mining => Some(Skill::Mining),
            HubSkill::Foraging => Some(Skill::Foraging),
            HubSkill::Farming => Some(Skill::Farming),
            HubSkill::Fishing => Some(Skill::Fishing),
            HubSkill::Enchanting | HubSkill::Carpentry => None,
        }
    }

    /// What the skill is, in one line for its header and tooltip. Unique per skill.
    pub const fn blurb(self) -> &'static str {
        match self {
            HubSkill::Combat => "Fights in the rings. Every press of the Combat button trains Ruby, and Ruby lifts your fight.",
            HubSkill::Mining => "Stone, ore and gems. Every press of the Mining button trains Hardness, and deeper veins open with the level.",
            HubSkill::Foraging => "Wood, sap and the trees. Every press of the Foraging button trains Knot, and Knot speeds up your chopping.",
            HubSkill::Farming => "Fields and crops. Every press of the Farming button trains Grain, and Grain lifts your harvest.",
            HubSkill::Fishing => "The pond and the cove. Every press of the Fishing button trains Pearl, and Pearl makes fish bite sooner.",
            HubSkill::Enchanting => "Runes and gilding. Every enchant written at the enchanting table trains it, and each level opens stronger enchants.",
            HubSkill::Carpentry => "Planks, chests and barns. Carpentry trains once its bench is built, so it stays at Lv 1 until then.",
        }
    }

    /// The bonus each level adds, in the words the tooltips use.
    pub const fn bonus(self) -> &'static str {
        match self {
            HubSkill::Combat => "+1% fight power",
            HubSkill::Mining => "+1% mine power",
            HubSkill::Foraging => "+1% chop speed",
            HubSkill::Farming => "+1% crop yield",
            HubSkill::Fishing => "+1% bite speed",
            HubSkill::Enchanting => "+1% surge chance",
            HubSkill::Carpentry => "+1% build speed",
        }
    }

    /// Milestones on the track: the level, and what it opens. Other levels give only the bonus.
    fn milestones(self) -> &'static [(u32, &'static str)] {
        match self {
            // Combat's unlocks are its perks (`crate::perks`).
            HubSkill::Combat => &[],
            HubSkill::Mining => &[
                (5, "Iron Pickaxe II recipe"),
                (10, "Iron Satchel recipe"),
                (15, "Gem veins in Ring 3"),
                (20, "Title: Stonekeeper"),
                (35, "Marble veins can drop"),
                (50, "Title: Deepwarden"),
            ],
            HubSkill::Foraging => &[
                (5, "Honey Sickle II recipe"),
                (10, "Honey Satchel recipe"),
                (15, "Royal comb can drop"),
                (20, "Title: Meadowkin"),
                (35, "Old oaks show their rings"),
                (50, "Title: Woodwarden"),
            ],
            HubSkill::Farming => &[
                (5, "Gilded crops unlock"),
                (10, "Grain Satchel recipe"),
                (20, "A second field opens"),
                (35, "Coloured barns unlock"),
                (50, "Title: Harvestlord"),
            ],
            HubSkill::Fishing => &[
                (5, "Pearl Rod II recipe"),
                (10, "Pearl Satchel recipe"),
                (15, "Deep cove fish"),
                (20, "Title: Tidecaller"),
                (40, "Night fish bite"),
            ],
            HubSkill::Enchanting => &[
                (5, "First rune recipe"),
                (10, "Enchanting table recipe"),
                (20, "Talisman slot in the Pack"),
                (35, "Gilded enchants"),
                (50, "Title: Runesmith"),
            ],
            HubSkill::Carpentry => &[
                (5, "Oak plank recipe"),
                (10, "Chest recipe"),
                (20, "Fence recipe"),
                (35, "Barn recipe"),
                (50, "Title: Joiner"),
            ],
        }
    }
}

/// A skill's shown level (1 to `LEVEL_CAP`). Every skill starts at Lv 1, including skills with no button yet.
pub fn level(p: &Profile, s: HubSkill) -> u32 {
    match (s, s.button()) {
        (_, Some(b)) => buttons::shown_level(p.buttons.skill_level(b)).min(LEVEL_CAP),
        (HubSkill::Enchanting, None) => p.enchanting.level(),
        _ => 1,
    }
}

/// The shown level, XP into it and XP the next level needs, for a skill that trains. None for one with no system.
fn xp_progress(p: &Profile, s: HubSkill) -> Option<(u32, u64, u64)> {
    match (s, s.button()) {
        (_, Some(b)) => Some(p.buttons.skill_progress(b)),
        (HubSkill::Enchanting, None) => Some(p.enchanting.progress()),
        _ => None,
    }
}

/// The level, the fill toward the next, and an "into / need" label, for the skill's slot and header.
pub fn progress(p: &Profile, s: HubSkill) -> (u32, f32, String) {
    let lv = level(p, s);
    if lv >= LEVEL_CAP {
        return (lv, 1.0, "Max".into());
    }
    match xp_progress(p, s) {
        Some((_, into, need)) => {
            let fill = into as f32 / need.max(1) as f32;
            (lv, fill, format!("{into} / {need}"))
        }
        None => (lv, 0.0, "Not built yet".into()),
    }
}

/// The levels a skill page shows for `half` (0 for 1 to 25, 1 for 26 to 50).
pub fn half_range(half: u8) -> Range<usize> {
    let lo = half as usize * PAGE_LEVELS as usize;
    lo..lo + PAGE_LEVELS as usize
}

/// The full track: every level up to `LEVEL_CAP`, with its state and what it opens.
pub fn track(p: &Profile, s: HubSkill) -> Vec<LevelSlot> {
    let lv = level(p, s);
    (1..=LEVEL_CAP)
        .map(|n| {
            // A perk's level shows the perk. A skill without perks yet keeps its named unlocks, with every other fifth
            // level a plain step.
            let perk = Perk::ALL
                .into_iter()
                .find(|k| k.skill() == s && k.level() == n);
            let has_perks = Perk::ALL.iter().any(|k| k.skill() == s);
            let milestone = perk.map(Perk::line).or_else(|| {
                s.milestones()
                    .iter()
                    .find(|m| m.0 == n)
                    .map(|m| m.1)
                    .or((n % 5 == 0 && !has_perks).then_some("Milestone step"))
            });
            // The shown level is reached (green). The level above it is the one being worked toward (yellow).
            let state = match n {
                n if n <= lv => LevelState::Reached,
                n if n == lv + 1 => LevelState::Current,
                _ => LevelState::Later,
            };
            let mut lines = vec![("Bonus".to_string(), s.bonus().to_string())];
            match s.button() {
                Some(b) => lines.push((
                    "Stat".to_string(),
                    format!("{} +1 per press", b.stat().name()),
                )),
                None if s == HubSkill::Enchanting => {
                    lines.push(("Opens".to_string(), crate::gameplay::enchant::opens_at(n)))
                }
                None => lines.push(("Trained by".to_string(), "Its system, once built".into())),
            }
            if let Some(m) = milestone {
                lines.push(("Unlocks".to_string(), m.to_string()));
            }
            lines.push(("Total XP".to_string(), buttons::xp_for(n).to_string()));
            LevelSlot {
                level: n,
                state,
                milestone,
                lines,
            }
        })
        .collect()
}

/// The Skills page: one slot per skill, in `HubSkill::ALL` order. Each opens that skill's page.
pub fn overview(p: &Profile) -> Vec<Slot> {
    HubSkill::ALL
        .iter()
        .map(|&s| {
            let (lv, _, _) = progress(p, s);
            let mut slot = Slot::new(
                s.sprite(),
                s.name(),
                format!("Lv {}", buttons::shown_level(lv)),
                s.blurb(),
            )
            .line("Bonus per level", s.bonus());
            match (s.button(), xp_progress(p, s)) {
                (Some(b), Some((shown, into, need))) => {
                    // The same XP bar as Collections: the level, and the XP into the level out of the XP it needs.
                    slot = slot.progress(format!("Level {shown}"), into, need).line(
                        "Trained by",
                        format!("The {} button by the plaza", b.name()),
                    );
                }
                (None, Some((shown, into, need))) => {
                    slot = slot
                        .progress(format!("Level {shown}"), into, need)
                        .line("Trained by", "The enchanting table");
                }
                _ => {
                    slot = slot.line("Trained by", "Coming with its system").locked();
                }
            }
            slot.opens = Some(s);
            slot
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_skill_has_a_unique_sprite_and_key() {
        for s in HubSkill::ALL {
            assert_eq!(HubSkill::from_key(s.key()), Some(s));
            assert!(
                crate::glyphs::skill_glyph(s.sprite()).is_some(),
                "{s:?} has no skill glyph"
            );
        }
        for (i, a) in HubSkill::ALL.iter().enumerate() {
            for b in &HubSkill::ALL[i + 1..] {
                assert_ne!(a.sprite(), b.sprite(), "{a:?} and {b:?} share a sprite");
            }
        }
    }

    #[test]
    fn the_page_is_five_then_two() {
        assert_eq!(HubSkill::ROWS.iter().sum::<usize>(), HubSkill::ALL.len());
        assert_eq!(overview(&Profile::new()).len(), 7);
    }

    #[test]
    fn a_track_has_fifty_levels_and_two_screens() {
        let t = track(&Profile::new(), HubSkill::Mining);
        assert_eq!(t.len(), LEVEL_CAP as usize);
        assert_eq!(half_range(0), 0..25);
        assert_eq!(half_range(1), 25..50);
        assert!(t.iter().any(|l| l.milestone.is_some()));
    }

    #[test]
    fn every_skill_starts_at_level_one() {
        let l = Profile::new();
        for s in HubSkill::ALL {
            assert_eq!(level(&l, s), 1, "{s:?}");
        }
    }

    #[test]
    fn level_one_is_reached_and_level_two_is_next_at_the_start() {
        let t = track(&Profile::new(), HubSkill::Mining);
        assert_eq!(t[0].state, LevelState::Reached);
        assert_eq!(t[1].state, LevelState::Current);
        assert_eq!(t[2].state, LevelState::Later);
    }

    #[test]
    fn the_track_follows_the_shown_level() {
        let mut l = Profile::new();
        l.buttons.skill_xp[Skill::Mining.index()] = buttons::xp_for(7);
        let t = track(&l, HubSkill::Mining);
        assert_eq!(level(&l, HubSkill::Mining), 7);
        assert_eq!(t[6].state, LevelState::Reached);
        assert_eq!(t[7].state, LevelState::Current);
        assert_eq!(t[8].state, LevelState::Later);
    }

    #[test]
    fn enchanting_levels_from_its_own_xp() {
        let mut p = Profile::new();
        p.enchanting.xp = buttons::xp_for(12);
        assert_eq!(level(&p, HubSkill::Enchanting), 12);
        let (lv, fill, label) = progress(&p, HubSkill::Enchanting);
        assert_eq!((lv, fill), (12, 0.0));
        assert!(label.ends_with(&(buttons::xp_for(13) - buttons::xp_for(12)).to_string()));
        assert_eq!(level(&p, HubSkill::Carpentry), 1);
    }
}
