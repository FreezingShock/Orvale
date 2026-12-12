//! The last page down each Hearthbook trail: what one step gives. A Collections milestone (Coal III) and a skill level
//! (Mining 10) each open a page with the step's icon, how far along it is, and every reward as its own row: stat
//! boosts, recipes (which open in the recipe viewer), Hearth XP and named unlocks.
//!
//! Data only, read from the profile; the Hearthbook's `book/rewards.rs` draws it.

use super::collections;
use super::skills::{self, HubSkill};
use crate::buttons;
use crate::gameplay::collection::{self, Reward, COLLECTION_TIERS};
use crate::gameplay::inventory::Stack;
use crate::gameplay::profile::Profile;

/// Which step a reward page is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of {
    /// A Collections material's milestone, from 0 (milestone I).
    Milestone(&'static str, u8),
    /// A skill's level, from 1.
    Level(HubSkill, u8),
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
    /// A named unlock ("Gilded crops unlock").
    Unlock(&'static str),
    /// What every level of a skill adds ("+4% Mining Wisdom").
    Bonus(&'static str),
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

fn roman(n: usize) -> &'static str {
    ["0", "I", "II", "III", "IV", "V"]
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
            Reward::Recipe(k) => recipes.push(Row::Recipe {
                key: k,
                name: crate::gameplay::recipe::by_key(k)
                    .map_or(k.to_string(), |r| r.name.to_string()),
            }),
        }
    }
    stats.extend(recipes);
    stats.push(Row::HearthXp(collection::HEARTH_XP_PER_MILESTONE));
    stats
}

/// The page for one step, or None for a material or skill the game does not have.
pub fn view(of: Of, p: &Profile) -> Option<View> {
    match of {
        Of::Milestone(key, i) => {
            let i = i as usize;
            let need = *COLLECTION_TIERS.get(i)?;
            let (name, _) = collection::ladder_for(key)?;
            let count = p.collections.count(key);
            let (reached, _) = collection::collection_tier(count);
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
                count: COLLECTION_TIERS.len(),
            })
        }
        Of::Level(skill, n) => {
            let n = n as u32;
            if n == 0 || n > skills::LEVEL_CAP {
                return None;
            }
            let track = skills::track(&p.buttons, skill);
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
            (0..COLLECTION_TIERS.len() as i32)
                .contains(&j)
                .then_some(Of::Milestone(k, j as u8))
        }
        Of::Level(s, n) => {
            let j = n as i32 + by;
            (1..=skills::LEVEL_CAP as i32)
                .contains(&j)
                .then_some(Of::Level(s, j as u8))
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
        assert_eq!(v.rows.last(), Some(&Row::HearthXp(5)));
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
