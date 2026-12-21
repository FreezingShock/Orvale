//! The last page down each Hearthbook trail: what one step gives. A Collections milestone (Coal III) and a skill level
//! (Mining 10) each open a page with the step's icon, how far along it is, and every reward as its own row: stat
//! boosts, recipes (which open in the recipe viewer), Hearth XP and named unlocks.
//!
//! Data only, read from the profile; the Hearthbook's `book/rewards.rs` draws it.

use super::collections;
use super::skills::{self, HubSkill};
use crate::buttons;
use crate::gameplay::collection::{self, Reward};
use crate::gameplay::inventory::Stack;
use crate::gameplay::profile::Profile;

/// Which step a reward page is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of {
    /// A Collections material's milestone, from 0 (milestone I).
    Milestone(&'static str, u8),
    /// A skill's level, from 1.
    Level(HubSkill, u8),
    /// A creature's Bestiary tier, from 1 (`hub::bestiary`).
    Tier(crate::creatures::Kind, u8),
    /// A Bestiary milestone, from 1.
    Bestiary(u8),
}

/// Where the step stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Reached,
    /// The next one to reach.
    Next,
    Later,
}

impl Status {
    /// The status colour (chat palette): reached green, next yellow, later red, as on the milestone and level slots.
    pub fn colour(self) -> crate::theme::Rgb {
        use crate::chat_palette::Chat;
        match self {
            Status::Reached => Chat::Green,
            Status::Next => Chat::Yellow,
            Status::Later => Chat::Red,
        }
        .rgb()
    }

    pub const fn label(self) -> &'static str {
        match self {
            Status::Reached => "Reached",
            Status::Next => "Next up",
            Status::Later => "Not reached",
        }
    }
}

/// One reward row.
#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    /// A permanent stat boost.
    Stat {
        stat: crate::stats::Stat,
        name: String,
        amount: u32,
    },
    /// A recipe it unlocks: its key (opens in the recipe viewer) and its name.
    Recipe {
        key: &'static str,
        name: String,
    },
    HearthXp(u32),
    /// A stat boost with the "+" in the value's colour.
    StatGain {
        stat: crate::stats::Stat,
        name: String,
        amount: u32,
    },
    /// A stat that stacks on the tier before: the running total `from` then `to`, with the gain arrow.
    StatStep {
        stat: crate::stats::Stat,
        name: String,
        from: u32,
        to: u32,
    },
    /// Hearth XP as a stat row (glyph, dotted leader, value on the right).
    HearthXpRow(u32),
    HearthXpStep {
        from: u32,
        to: u32,
    },
    /// A named unlock ("Gilded crops unlock").
    Unlock(&'static str),
    /// What every level of a skill adds ("+4% Mining Wisdom").
    Bonus(&'static str),
    /// A line in chat colour codes with the sprite drawn before it ("&8+&35% &7Combat XP from Zombies").
    Line {
        sprite: &'static str,
        text: String,
    },
}

/// One reward page.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub title: String,
    /// The real item drawn big (a milestone's material).
    pub item: Option<Stack>,
    /// The sprite drawn big when there is no item (a skill's glyph), and the header's icon.
    pub sprite: &'static str,
    pub status: Status,
    /// The bar under the big icon: its label, the amount had and the amount needed.
    pub bar: (String, u64, u64),
    /// One line about the step.
    pub blurb: String,
    pub rows: Vec<Row>,
    /// The step's place among its siblings (0-based) and how many there are, for the step arrows.
    pub index: usize,
    pub count: usize,
}

/// A number with thousands commas (5,000).
fn comma(n: u32) -> String {
    let d = n.to_string();
    let mut out = String::new();
    for (i, c) in d.chars().enumerate() {
        if i > 0 && (d.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn roman(n: usize) -> &'static str {
    [
        "0", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI",
    ]
    .get(n)
    .copied()
    .unwrap_or("+")
}

/// The rows a milestone grants: stat boosts, then recipes, then its Hearth XP.
pub fn milestone_rows(key: &str, index: usize) -> Vec<Row> {
    let mut stats = Vec::new();
    let mut recipes = Vec::new();
    for r in collection::rewards_at(key, index) {
        match r {
            Reward::Stat { stat, amount } => stats.push(Row::Stat {
                stat: collections::stat_for(stat),
                name: collections::stat_name(stat),
                amount,
            }),
            Reward::FarmingXp(n) => stats.push(Row::Line {
                sprite: "farming",
                text: format!("&6+{} Farming XP", comma(n)),
            }),
            Reward::Recipe(k) => recipes.push(Row::Recipe {
                key: k,
                name: crate::gameplay::recipe::by_key(k)
                    .map_or(k.to_string(), |r| r.name.to_string()),
            }),
        }
    }
    // Hearth XP sits right under the attributes, ahead of the recipes (Nate, 18 Dec).
    stats.push(Row::HearthXpRow(collection::hearth_xp_for(key)));
    stats.extend(recipes);
    stats
}

/// A Bestiary tooltip reward as a reward-page row.
fn row_of(r: super::SlotReward, sprite: &'static str) -> Row {
    use super::SlotReward as R;
    match r {
        R::Stat { stat, name, amount } => Row::Stat { stat, name, amount },
        R::StatGain { stat, name, amount } => Row::StatGain { stat, name, amount },
        R::StatStep {
            stat,
            name,
            from,
            to,
        } => Row::StatStep {
            stat,
            name,
            from,
            to,
        },
        R::Recipe(name) => Row::Line {
            sprite: "recipes",
            text: format!("&9{name} &7Recipe"),
        },
        R::HearthXp(n) => Row::HearthXp(n),
        R::HearthXpRow(n) => Row::HearthXpRow(n),
        R::HearthXpStep { from, to } => Row::HearthXpStep { from, to },
        R::Head(text) | R::HeadCentre(text) | R::Line(text) => Row::Line { sprite, text },
    }
}

/// The page for one step, or None for a material or skill the game does not have.
pub fn view(of: Of, p: &Profile) -> Option<View> {
    match of {
        Of::Tier(kind, t) => {
            use crate::gameplay::bestiary::{entry, kills_for, roman};
            let need = kills_for(t)?;
            let e = entry(kind);
            let kills = p.bestiary.kills(kind);
            let tier = p.bestiary.tier(kind);
            let status = match (kills >= need, t == tier + 1) {
                (true, _) => Status::Reached,
                (_, true) => Status::Next,
                _ => Status::Later,
            };
            Some(View {
                title: format!("{} {}", kind.name(), roman(u32::from(t))),
                item: None,
                sprite: e.sprite,
                status,
                bar: ("Kills".into(), u64::from(kills.min(need)), u64::from(need)),
                blurb: format!(
                    "Defeat &{}{need} {}s&7 over the whole save.",
                    e.colour.code(),
                    kind.name()
                ),
                rows: super::bestiary::tier_rewards(e, u32::from(t))
                    .into_iter()
                    .map(|r| row_of(r, "skill_combat"))
                    .collect(),
                index: usize::from(t) - 1,
                count: usize::from(crate::gameplay::bestiary::MAX_TIER),
            })
        }
        Of::Bestiary(n) => {
            use crate::gameplay::bestiary::{roman, MILESTONES, TIERS_PER_MILESTONE};
            let n = u32::from(n);
            if n == 0 || n > MILESTONES {
                return None;
            }
            let need = n * TIERS_PER_MILESTONE;
            let tiers = p.bestiary.total_tiers();
            let status = match (tiers >= need, n == p.bestiary.milestone() + 1) {
                (true, _) => Status::Reached,
                (_, true) => Status::Next,
                _ => Status::Later,
            };
            Some(View {
                title: format!("Bestiary Milestone {}", roman(n)),
                item: None,
                sprite: super::bestiary::SPRITE,
                status,
                bar: ("Tiers".into(), u64::from(tiers.min(need)), u64::from(need)),
                blurb: format!("Unlock {need} creature tiers across the Bestiary."),
                rows: super::bestiary::milestone_rewards()
                    .into_iter()
                    .map(|r| row_of(r, super::bestiary::SPRITE))
                    .collect(),
                index: n as usize - 1,
                count: MILESTONES as usize,
            })
        }
        Of::Milestone(key, i) => {
            let i = i as usize;
            let need = *collection::tiers_for(key).get(i)?;
            let (name, _) = collection::ladder_for(key)?;
            let count = p.collections.count(key);
            let (reached, _) = collection::tier_of(key, count);
            let status = match (count >= need, i as u32 == reached) {
                (true, _) => Status::Reached,
                (_, true) => Status::Next,
                _ => Status::Later,
            };
            Some(View {
                title: format!("{name} {}", roman(i + 1)),
                item: collections::stack_of(key),
                sprite: collections::cat_of(key).map_or("collections", |c| c.sprite()),
                status,
                bar: (
                    format!("Milestone {}", i + 1),
                    count.min(need) as u64,
                    need as u64,
                ),
                blurb: format!("Gather {need} {name} over the whole save."),
                rows: milestone_rows(key, i),
                index: i,
                count: collection::tiers_for(key).len(),
            })
        }
        Of::Level(skill, n) => {
            let n = n as u32;
            if n == 0 || n > skills::LEVEL_CAP {
                return None;
            }
            let track = skills::track(p, skill);
            let slot = track.get(n as usize - 1)?;
            let status = match slot.state {
                super::LevelState::Reached => Status::Reached,
                super::LevelState::Current => Status::Next,
                super::LevelState::Later => Status::Later,
            };
            let have = skill.button().map_or(0, |b| p.buttons.skill_xp[b.index()]);
            let need = buttons::xp_for(n);
            let mut rows = vec![Row::Bonus(skill.bonus())];
            if let Some(m) = slot.milestone.filter(|m| *m != "Milestone step") {
                rows.push(Row::Unlock(m));
            }
            if skill.button().is_some() {
                rows.push(Row::HearthXp(10));
            }
            Some(View {
                // The number goes in the header's Level chip: the title face draws 1 as I and 0 as O.
                title: skill.name().to_string(),
                item: None,
                sprite: skill.sprite(),
                status,
                bar: ("Total XP".into(), have.min(need), need.max(1)),
                blurb: match skill.button() {
                    Some(b) => format!("Trained by the {} button by the plaza.", b.name()),
                    None => format!(
                        "{} has no button yet; it opens with its system.",
                        skill.name()
                    ),
                },
                rows,
                index: n as usize - 1,
                count: skills::LEVEL_CAP as usize,
            })
        }
    }
}

/// The step before or after `of` among its siblings (milestone I to V, level 1 to 50), or None at the ends.
pub fn step(of: Of, by: i32) -> Option<Of> {
    match of {
        Of::Milestone(k, i) => {
            let j = i as i32 + by;
            (0..collection::tiers_for(k).len() as i32)
                .contains(&j)
                .then_some(Of::Milestone(k, j as u8))
        }
        Of::Level(s, n) => {
            let j = n as i32 + by;
            (1..=skills::LEVEL_CAP as i32)
                .contains(&j)
                .then_some(Of::Level(s, j as u8))
        }
        Of::Tier(k, t) => {
            let j = t as i32 + by;
            (1..=crate::gameplay::bestiary::MAX_TIER as i32)
                .contains(&j)
                .then_some(Of::Tier(k, j as u8))
        }
        Of::Bestiary(n) => {
            let j = n as i32 + by;
            (1..=crate::gameplay::bestiary::MILESTONES as i32)
                .contains(&j)
                .then_some(Of::Bestiary(j as u8))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_milestone_page_lists_its_stats_recipes_and_hearth_xp() {
        let mut p = Profile::new();
        p.collections.record("cobble", 60);
        let v = view(Of::Milestone("cobble", 1), &p).unwrap();
        assert_eq!(v.title, "Cobblestone II");
        assert_eq!(v.status, Status::Reached);
        assert!(v.rows.iter().any(|r| matches!(r, Row::Stat { .. })));
        assert!(v
            .rows
            .iter()
            .any(|r| matches!(r, Row::Recipe { key, .. } if *key == "orvale:slate_boots")));
        // Hearth XP sits right under the stats, ahead of the recipes.
        let at = |f: &dyn Fn(&Row) -> bool| v.rows.iter().position(|r| f(r)).unwrap();
        assert!(
            at(&|r| matches!(r, Row::Stat { .. })) < at(&|r| matches!(r, Row::HearthXpRow(5)))
                && at(&|r| matches!(r, Row::HearthXpRow(5)))
                    < at(&|r| matches!(r, Row::Recipe { .. }))
        );
        assert_eq!(
            view(Of::Milestone("cobble", 2), &p).unwrap().status,
            Status::Next
        );
        assert_eq!(
            view(Of::Milestone("cobble", 4), &p).unwrap().status,
            Status::Later
        );
        assert!(view(Of::Milestone("cobble", 5), &p).is_none());
        assert!(view(Of::Milestone("nothing", 0), &p).is_none());
    }

    #[test]
    fn bestiary_tier_and_milestone_pages() {
        use crate::creatures::Kind;
        let mut p = Profile::new();
        p.bestiary.set(Kind::Skeleton, 20, 0);
        let v = view(Of::Tier(Kind::Skeleton, 2), &p).unwrap();
        assert_eq!(v.title, "Skeleton II");
        assert_eq!(v.status, Status::Reached);
        assert_eq!(v.rows.last(), Some(&Row::HearthXpStep { from: 5, to: 10 }));
        assert_eq!(
            view(Of::Tier(Kind::Skeleton, 3), &p).unwrap().status,
            Status::Next
        );
        assert!(view(Of::Tier(Kind::Skeleton, 11), &p).is_none());
        assert!(view(Of::Tier(Kind::Skeleton, 0), &p).is_none());
        assert_eq!(step(Of::Tier(Kind::Skeleton, 10), 1), None);
        let m = view(Of::Bestiary(1), &p).unwrap();
        assert_eq!(m.status, Status::Next);
        assert!(m
            .rows
            .iter()
            .any(|r| matches!(r, Row::Stat { amount: 2, .. })));
        assert!(view(Of::Bestiary(0), &p).is_none());
    }

    #[test]
    fn a_level_page_names_its_unlock_and_the_steps_stop_at_the_ends() {
        let p = Profile::new();
        let v = view(Of::Level(HubSkill::Farming, 5), &p).unwrap();
        assert!(v.rows.contains(&Row::Unlock("Gilded crops unlock")));
        assert_eq!(v.status, Status::Later);
        assert_eq!(
            view(Of::Level(HubSkill::Farming, 1), &p).unwrap().status,
            Status::Reached
        );
        assert!(view(Of::Level(HubSkill::Farming, 51), &p).is_none());
        assert_eq!(step(Of::Level(HubSkill::Mining, 1), -1), None);
        assert_eq!(step(Of::Level(HubSkill::Mining, 50), 1), None);
        assert_eq!(step(Of::Milestone("cobble", 4), 1), None);
        assert_eq!(
            step(Of::Milestone("cobble", 0), 1),
            Some(Of::Milestone("cobble", 1))
        );
    }
}
