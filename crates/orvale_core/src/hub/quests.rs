//! Quests: errands from the people of the village, read from the player's own progress.
//!
//! A quest is a short list of goals: gather an amount of a material (its lifetime count in Collections, so it never
//! goes back) or reach a level in a skill. It is done the moment every goal is met; there is nothing to hand in and no
//! quest state in the save, because every goal reads a number that only ever grows. A quest can wait on another one
//! (`after`), and a festival quest opens only in its season until it is done.
//!
//! Each finished quest adds its reward to Hearth XP (`hub::hearth_sources`). No goal reads the Hearth Level itself, so
//! the two never depend on each other. Data only, no drawing: the Hearthbook's Quests page draws it.

use super::skills::{self, HubSkill};
use crate::gameplay::inventory::Stack;
use crate::gameplay::profile::Profile;
use crate::theme::Rgb;

/// Who gives a quest, which sets its tag, its colour and the name on the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Hearth,
    Woods,
    Smithy,
    Fields,
    Shore,
    Festival,
}

impl Line {
    /// The short tag on the card and in the tooltip.
    pub const fn name(self) -> &'static str {
        match self {
            Line::Hearth => "Hearth",
            Line::Woods => "Woods",
            Line::Smithy => "Smithy",
            Line::Fields => "Fields",
            Line::Shore => "Shore",
            Line::Festival => "Festival",
        }
    }

    /// The person who asks, as the card names them.
    pub const fn giver(self) -> &'static str {
        match self {
            Line::Hearth => "Elder Maren, at the village hearth",
            Line::Woods => "Wren, who keeps the woods",
            Line::Smithy => "Tobin, the smith",
            Line::Fields => "Ida, of the fields",
            Line::Shore => "Old Hale, down at the shore",
            Line::Festival => "The festival board in the square",
        }
    }

    /// The line's colour, from the chat palette.
    pub fn colour(self) -> Rgb {
        use crate::chat_palette::Chat;
        match self {
            Line::Hearth => Chat::Gold,
            Line::Woods => Chat::Green,
            Line::Smithy => Chat::Gray,
            Line::Fields => Chat::Yellow,
            Line::Shore => Chat::Aqua,
            Line::Festival => Chat::LightPurple,
        }
        .rgb()
    }
}

/// One goal of a quest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    /// Gather this many of a material, counted over the whole save (its Collections count).
    Gather(&'static str, u32),
    /// Reach this level in a skill.
    Skill(HubSkill, u32),
}

/// One quest as authored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quest {
    pub key: &'static str,
    pub name: &'static str,
    pub line: Line,
    /// What the giver asks, in one line.
    pub blurb: &'static str,
    pub goals: &'static [Goal],
    /// Hearth XP the quest adds once it is done.
    pub reward: u32,
    /// A quest that must be done first.
    pub after: Option<&'static str>,
    /// A festival quest opens only in this season (0 Spring to 3 Winter) until it is done.
    pub season: Option<u32>,
}

const fn q(
    key: &'static str,
    name: &'static str,
    line: Line,
    blurb: &'static str,
    goals: &'static [Goal],
    reward: u32,
    after: Option<&'static str>,
) -> Quest {
    Quest {
        key,
        name,
        line,
        blurb,
        goals,
        reward,
        after,
        season: None,
    }
}

const fn festival(
    key: &'static str,
    name: &'static str,
    blurb: &'static str,
    goals: &'static [Goal],
    reward: u32,
    season: u32,
) -> Quest {
    Quest {
        key,
        name,
        line: Line::Festival,
        blurb,
        goals,
        reward,
        after: None,
        season: Some(season),
    }
}

use Goal::{Gather, Skill};

/// Every quest, in the order the page lists them within a state.
pub const ALL: &[Quest] = &[
    q(
        "kindling",
        "Kindling",
        Line::Hearth,
        "The hearth is low. Bring in a first armful of oak.",
        &[Gather("orvale:oak_log", 10)],
        20,
        None,
    ),
    q(
        "long_winter",
        "Wood for the Long Winter",
        Line::Hearth,
        "Stack the woodshed high before the frost comes.",
        &[Gather("orvale:oak_log", 150)],
        50,
        Some("kindling"),
    ),
    q(
        "sticky_work",
        "Sticky Work",
        Line::Woods,
        "Sap seals the barrels. Shake some from the leaves.",
        &[Gather("orvale:sap", 10)],
        20,
        None,
    ),
    q(
        "new_growth",
        "New Growth",
        Line::Woods,
        "Every tree you fell, plant one back.",
        &[Gather("orvale:sapling", 20), Skill(HubSkill::Foraging, 5)],
        40,
        Some("sticky_work"),
    ),
    q(
        "under_the_ridge",
        "Under the Ridge",
        Line::Smithy,
        "The forge eats stone and coal. Dig out a start.",
        &[Gather("cobble", 40), Gather("orvale:coal", 10)],
        30,
        None,
    ),
    q(
        "bellows",
        "Bellows and Bars",
        Line::Smithy,
        "Iron for the new bellows, and a hand that knows the pick.",
        &[Gather("orvale:iron_bars", 10), Skill(HubSkill::Mining, 5)],
        50,
        Some("under_the_ridge"),
    ),
    q(
        "anvil_gem",
        "A Gem for the Anvil",
        Line::Smithy,
        "Tobin swears a diamond in the anvil makes it ring true.",
        &[Gather("orvale:diamond", 3), Skill(HubSkill::Mining, 10)],
        80,
        Some("bellows"),
    ),
    q(
        "seed_money",
        "Seed Money",
        Line::Fields,
        "The first field needs seed before it needs rain.",
        &[Gather("orvale:wheat_seeds", 20)],
        20,
        None,
    ),
    q(
        "second_field",
        "A Second Field",
        Line::Fields,
        "Show Ida you can work the soil, and she'll give you more of it.",
        &[
            Gather("orvale:wheat_seeds", 100),
            Skill(HubSkill::Farming, 5),
        ],
        50,
        Some("seed_money"),
    ),
    q(
        "pearl_diver",
        "Pearl Diver",
        Line::Shore,
        "Hale's net came up empty. The cove still has pearls.",
        &[Gather("orvale:pearl", 5), Skill(HubSkill::Fishing, 3)],
        40,
        None,
    ),
    festival(
        "blossom_fair",
        "Blossom Fair",
        "Saplings for the fair's new orchard row.",
        &[Gather("orvale:sapling", 40)],
        40,
        0,
    ),
    festival(
        "tide_regatta",
        "Tide Regatta",
        "Honey cakes for the crews of the regatta.",
        &[Gather("orvale:honeycomb", 12)],
        40,
        1,
    ),
    festival(
        "harvest_festival",
        "Harvest Festival",
        "The long table needs grain from every field.",
        &[Gather("orvale:wheat_seeds", 200)],
        40,
        2,
    ),
    festival(
        "lantern_night",
        "Lantern Night",
        "Embers to light every lantern on the longest night.",
        &[Gather("orvale:ember", 20)],
        40,
        3,
    ),
];

/// Where a quest stands for one player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Open: its goals are being worked on.
    Active,
    Done,
    /// Waiting on another quest, or on its festival's season.
    Locked,
}

impl State {
    /// The status colour (chat palette, the same as Collections milestones): done green, active yellow, locked red.
    pub fn colour(self) -> Rgb {
        use crate::chat_palette::Chat;
        match self {
            State::Done => Chat::Green,
            State::Active => Chat::Yellow,
            State::Locked => Chat::Red,
        }
        .rgb()
    }

    pub const fn label(self) -> &'static str {
        match self {
            State::Done => "Done",
            State::Active => "In progress",
            State::Locked => "Locked",
        }
    }
}

/// One goal as it stands: what it says, how far along it is, and the item or skill it shows.
#[derive(Clone, Debug, PartialEq)]
pub struct GoalView {
    pub label: String,
    pub have: u32,
    pub need: u32,
    /// The item drawn beside the goal (a Gather goal).
    pub item: Option<Stack>,
    /// The sprite drawn beside the goal (a Skill goal: the skill's glyph).
    pub sprite: &'static str,
}

impl GoalView {
    pub fn done(&self) -> bool {
        self.have >= self.need
    }
}

/// One quest as it stands for one player.
#[derive(Clone, Debug, PartialEq)]
pub struct QuestView {
    pub quest: &'static Quest,
    pub state: State,
    pub goals: Vec<GoalView>,
    /// Why a locked quest is locked ("Finish Kindling first", "Opens in Winter"); empty otherwise.
    pub why: String,
}

impl QuestView {
    /// The item that stands for the quest: its first Gather goal's.
    pub fn item(&self) -> Option<&Stack> {
        self.goals.iter().find_map(|g| g.item.as_ref())
    }
    /// The sprite that stands for the quest when it has no item.
    pub fn sprite(&self) -> &'static str {
        self.goals.first().map_or("quests", |g| g.sprite)
    }
    /// Goals met, of all.
    pub fn met(&self) -> (usize, usize) {
        (
            self.goals.iter().filter(|g| g.done()).count(),
            self.goals.len(),
        )
    }
}

fn material_name(key: &str) -> String {
    crate::gameplay::collection::ladder_for(key).map_or_else(
        || {
            crate::gameplay::data::item(key).map_or_else(
                || key.trim_start_matches("orvale:").to_string(),
                |d| d.name.to_string(),
            )
        },
        |(n, _)| n.to_string(),
    )
}

fn goal_view(p: &Profile, g: Goal) -> GoalView {
    match g {
        Gather(key, need) => GoalView {
            label: material_name(key),
            have: p.collections.count(key).min(need),
            need,
            item: super::collections::stack_of(key),
            sprite: "collections",
        },
        Skill(skill, need) => GoalView {
            label: format!("{} level", skill.name()),
            have: skills::level(&p.buttons, skill).min(need),
            need,
            item: None,
            sprite: skill.sprite(),
        },
    }
}

/// Every goal met, read straight from the profile (no state, no order).
fn goals_met(p: &Profile, quest: &Quest) -> bool {
    quest.goals.iter().all(|&g| goal_view(p, g).done())
}

/// Whether the quest with `key` is done.
pub fn is_done(p: &Profile, key: &str) -> bool {
    ALL.iter()
        .find(|q| q.key == key)
        .is_some_and(|q| done(p, q))
}

/// Done: every goal met and the quest it waits on done too. A festival quest done in its season stays done.
fn done(p: &Profile, quest: &Quest) -> bool {
    quest.after.is_none_or(|a| is_done(p, a)) && goals_met(p, quest)
}

/// One quest as it stands for the player, in season `season` (0 to 3).
pub fn view(p: &Profile, quest: &'static Quest, season: u32) -> QuestView {
    let goals = quest.goals.iter().map(|&g| goal_view(p, g)).collect();
    let waiting = quest
        .after
        .filter(|a| !is_done(p, a))
        .and_then(|a| ALL.iter().find(|q| q.key == a));
    let (state, why) = if done(p, quest) {
        (State::Done, String::new())
    } else if let Some(first) = waiting {
        (State::Locked, format!("Finish {} first", first.name))
    } else if let Some(s) = quest.season.filter(|&s| s != season) {
        (
            State::Locked,
            format!("Opens in {}", crate::seasons::NAMES[s as usize % 4]),
        )
    } else {
        (State::Active, String::new())
    };
    QuestView {
        quest,
        state,
        goals,
        why,
    }
}

/// Every quest for the page: open ones first, then done, then locked; authored order within each.
pub fn board(p: &Profile, season: u32) -> Vec<QuestView> {
    let mut all: Vec<QuestView> = ALL.iter().map(|q| view(p, q, season)).collect();
    all.sort_by_key(|v| match v.state {
        State::Active => 0,
        State::Done => 1,
        State::Locked => 2,
    });
    all
}

/// Hearth XP from finished quests.
pub fn hearth_xp(p: &Profile) -> u32 {
    ALL.iter().filter(|q| done(p, q)).map(|q| q.reward).sum()
}

/// Open and done counts, for the tile and the page's chips.
pub fn counts(p: &Profile, season: u32) -> (usize, usize) {
    let b = board(p, season);
    (
        b.iter().filter(|v| v.state == State::Active).count(),
        b.iter().filter(|v| v.state == State::Done).count(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_unique_and_every_after_names_a_quest() {
        for (i, a) in ALL.iter().enumerate() {
            assert!(ALL[i + 1..].iter().all(|b| b.key != a.key), "{}", a.key);
            if let Some(k) = a.after {
                assert!(ALL.iter().any(|q| q.key == k), "{} waits on {k}", a.key);
            }
            assert!(!a.goals.is_empty() && a.reward > 0, "{}", a.key);
        }
    }

    #[test]
    fn every_gather_goal_is_a_collections_material_with_an_icon() {
        for qst in ALL {
            for g in qst.goals {
                if let Gather(key, _) = g {
                    assert!(
                        crate::gameplay::collection::ladder_for(key).is_some(),
                        "{} gathers {key}, which has no collection",
                        qst.key
                    );
                    assert!(
                        super::super::collections::stack_of(key).is_some(),
                        "{key} has no icon"
                    );
                }
            }
        }
    }

    #[test]
    fn a_new_player_has_open_quests_and_no_xp_from_them() {
        let p = Profile::new();
        let b = board(&p, 0);
        assert!(b.iter().any(|v| v.state == State::Active));
        assert!(b.iter().all(|v| v.state != State::Done));
        assert_eq!(hearth_xp(&p), 0);
        // The chain's second quest waits on the first; a festival out of season waits for it.
        let lw = b.iter().find(|v| v.quest.key == "long_winter").unwrap();
        assert_eq!(
            (lw.state, lw.why.as_str()),
            (State::Locked, "Finish Kindling first")
        );
        let ln = b.iter().find(|v| v.quest.key == "lantern_night").unwrap();
        assert_eq!(ln.state, State::Locked);
        assert_eq!(view(&p, ln.quest, 3).state, State::Active);
    }

    #[test]
    fn gathering_finishes_a_quest_opens_the_next_and_adds_hearth_xp() {
        let mut p = Profile::new();
        p.collections.record("orvale:oak_log", 12);
        assert!(is_done(&p, "kindling"));
        assert_eq!(hearth_xp(&p), 20);
        let b = board(&p, 2);
        let lw = b.iter().find(|v| v.quest.key == "long_winter").unwrap();
        assert_eq!(lw.state, State::Active);
        assert_eq!(lw.goals[0].have, 12);
        // Done quests sort after open ones.
        let first_done = b.iter().position(|v| v.state == State::Done).unwrap();
        assert!(b[..first_done].iter().all(|v| v.state == State::Active));
    }
}
