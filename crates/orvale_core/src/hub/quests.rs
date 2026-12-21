//! Quests: errands from the people of the village, read from the player's own progress.
//!
//! A quest is a short list of goals: gather an amount of a material (its lifetime count in Collections, so it never
//! goes back) or reach a level in a skill. It is done the moment every goal is met; there is nothing to hand in and no
//! quest state in the save, because every goal reads a number that only ever grows. A quest can wait on another one
//! (`after`), and a festival quest opens only in its season until it is done.
//!
//! Each finished quest adds its reward to Hearth XP (`hub::hearth_sources`). No goal reads the Hearth Level itself, so
//! the two never depend on each other. Data only, no drawing: the Hearthbook's Quests page draws it.

use super::first_hour;
use super::skills::{self, HubSkill};
use crate::gameplay::inventory::Stack;
use crate::gameplay::profile::Profile;
use crate::theme::Rgb;

/// Who gives a quest, which sets its tag, its colour and the name on the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    /// The guided first hour (`hub::first_hour`).
    FirstSteps,
    Hearth,
    Woods,
    Smithy,
    Fields,
    Shore,
    Festival,
    /// The Garden's people: Old Fennick's questline (20 Dec).
    Garden,
}

/// The chapters in the order the page lists them.
pub const LINES: [Line; 8] = [
    Line::FirstSteps,
    Line::Hearth,
    Line::Woods,
    Line::Smithy,
    Line::Fields,
    Line::Shore,
    Line::Garden,
    Line::Festival,
];

impl Line {
    /// The short tag on the card and in the tooltip.
    pub const fn name(self) -> &'static str {
        match self {
            Line::FirstSteps => "First Steps",
            Line::Hearth => "Hearth",
            Line::Woods => "Woods",
            Line::Smithy => "Smithy",
            Line::Fields => "Fields",
            Line::Shore => "Shore",
            Line::Festival => "Festival",
            Line::Garden => "Garden",
        }
    }

    /// A chapter's own sentence, for the top of its page.
    pub const fn blurb(self) -> &'static str {
        match self {
            Line::FirstSteps => "Elder Rowan's first lessons, from the cairn to the Garden.",
            Line::Hearth => "The village hearth, and whatever keeps it lit.",
            Line::Woods => "Trees to fell and trees to plant back.",
            Line::Smithy => "Stone, coal and iron for Tobin's forge.",
            Line::Fields => "Seed, soil and a second field.",
            Line::Shore => "The cove, the nets and the pearls.",
            Line::Garden => {
                "Old Fennick's worry about the island's soil, and a pair of steady hands."
            }
            Line::Festival => "One errand a season, open only while the festival is on.",
        }
    }

    /// The chapter's glyph code (Nate's glyph set), for the sidebar's quest rows.
    pub const fn glyph(self) -> &'static str {
        match self {
            Line::FirstSteps => "E03D",
            Line::Hearth => "E03D",
            Line::Woods => "E054",
            Line::Smithy => "E053",
            Line::Fields => "E051",
            Line::Shore => "E052",
            Line::Garden => "E05D",
            Line::Festival => "E03F",
        }
    }

    /// The sprite on the chapter's row in the list.
    pub const fn sprite(self) -> &'static str {
        match self {
            Line::FirstSteps => "quests",
            Line::Hearth => "level",
            Line::Woods => "skill_foraging",
            Line::Smithy => "skill_mining",
            Line::Fields => "skill_farming",
            Line::Shore => "skill_fishing",
            Line::Garden => "map",
            Line::Festival => "calendar",
        }
    }

    /// The person who asks, as the card names them.
    pub const fn giver(self) -> &'static str {
        match self {
            Line::FirstSteps => "Elder Rowan, by the cairn",
            Line::Hearth => "Elder Rowan, at the village hearth",
            Line::Woods => "Wren, who keeps the woods",
            Line::Smithy => "Tobin, the smith",
            Line::Fields => "Ida, of the fields",
            Line::Shore => "Old Hale, down at the shore",
            Line::Festival => "The festival board in the square",
            Line::Garden => "Old Fennick, in the Garden",
        }
    }

    /// The line's colour, from the chat palette.
    pub fn colour(self) -> Rgb {
        use crate::chat_palette::Chat;
        match self {
            Line::FirstSteps => Chat::Aqua,
            Line::Hearth => Chat::Gold,
            Line::Woods => Chat::Green,
            Line::Smithy => Chat::Gray,
            Line::Fields => Chat::Yellow,
            Line::Shore => Chat::Aqua,
            Line::Festival => Chat::LightPurple,
            Line::Garden => Chat::DarkGreen,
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
    /// Part `.1` of guided step `.0` (`hub::first_hour`).
    Guide(usize, usize),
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

use Goal::{Gather, Guide, Skill};

/// A step of the First Steps chapter: named and worded by `hub::first_hour`, waiting on the step before it.
const fn step(i: usize, goals: &'static [Goal], reward: u32) -> Quest {
    let s = &first_hour::STEPS[i];
    let after = if i == 0 {
        None
    } else {
        Some(first_hour::STEPS[i - 1].key)
    };
    q(
        s.key,
        s.name,
        Line::FirstSteps,
        s.blurb,
        goals,
        reward,
        after,
    )
}

/// Every quest, in the order the page lists them within a state.
pub const ALL: &[Quest] = &[
    step(0, &[Guide(0, 0)], 10),
    step(1, &[Guide(1, 0)], 10),
    step(2, &[Guide(2, 0)], 10),
    step(3, &[Guide(3, 0)], 10),
    step(4, &[Guide(4, 0)], 10),
    step(5, &[Guide(5, 0)], 10),
    step(6, &[Guide(6, 0)], 10),
    step(7, &[Guide(7, 0), Guide(7, 1)], 20),
    step(8, &[Guide(8, 0)], 10),
    step(9, &[Guide(9, 0)], 10),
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
        &[Gather("oak_sapling", 20), Skill(HubSkill::Foraging, 5)],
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
    q(
        "garden_settled",
        "Settled Fields",
        Line::Garden,
        "Show me the rows are steady: grain in the bin from every one.",
        &[
            Gather("orvale:wheat", 64),
            Gather("orvale:barley", 64),
            Gather("orvale:corn", 48),
        ],
        40,
        None,
    ),
    q(
        "garden_far_plots",
        "The Far Plots",
        Line::Garden,
        "The far plots regrow slower than they should. Work them and tell me what you see.",
        &[Gather("orvale:wheat", 200), Skill(HubSkill::Farming, 8)],
        60,
        Some("garden_settled"),
    ),
    q(
        "garden_scarecrows",
        "Scarecrows Facing the Wrong Way",
        Line::Garden,
        "They turn of a morning. Keep the barley and the corn coming and watch them.",
        &[Gather("orvale:barley", 150), Gather("orvale:corn", 150)],
        70,
        Some("garden_far_plots"),
    ),
    q(
        "garden_heart",
        "Under the Big Oak",
        Line::Garden,
        "Whatever the old keeper planted is still down there. You will need a steady hand.",
        &[Gather("orvale:wheat", 400), Skill(HubSkill::Farming, 15)],
        120,
        Some("garden_scarecrows"),
    ),
    festival(
        "blossom_fair",
        "Blossom Fair",
        "Saplings for the fair's new orchard row.",
        &[Gather("oak_sapling", 40)],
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
            have: skills::level(p, skill).min(need),
            need,
            item: None,
            sprite: skill.sprite(),
        },
        Guide(step, part) => {
            let (label, have, need) = first_hour::parts(p, step)[part];
            GoalView {
                label: label.to_string(),
                have,
                need,
                item: None,
                sprite: "quests",
            }
        }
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

/// One of the Garden's repeatable crop errands as the player stands with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Errand {
    /// The errand's own key (`garden::CropQuest::key`): it can be pinned like a quest.
    pub key: &'static str,
    pub giver: &'static str,
    pub crop_name: &'static str,
    pub crop: &'static str,
    pub count: u32,
    pub reward: u32,
    /// Taken and waiting for the crops.
    pub taken: bool,
    /// Times handed in.
    pub done: u32,
}

/// The three crop errands with their state from the villagers' bonds (kept in `villagers.txt`).
pub fn errands(p: &Profile) -> Vec<Errand> {
    use crate::villagers::garden::{Role, POSTS};
    POSTS
        .iter()
        .filter_map(|post| match post.role {
            Role::Quest(q) => {
                let b = p
                    .villager_bonds
                    .map
                    .get(post.name)
                    .copied()
                    .unwrap_or_default();
                Some(Errand {
                    key: q.key,
                    giver: post.name,
                    crop_name: q.crop_name,
                    crop: q.crop,
                    count: q.count,
                    reward: q.reward,
                    taken: b.taken,
                    done: b.done,
                })
            }
            _ => None,
        })
        .collect()
}

/// Whether `key` names a quest or one of the Garden's crop errands: what a pin may hold.
pub fn known_key(key: &str) -> bool {
    use crate::villagers::garden::{Role, POSTS};
    ALL.iter().any(|q| q.key == key)
        || POSTS
            .iter()
            .any(|p| matches!(p.role, Role::Quest(q) if q.key == key))
}

/// How many of the Garden chapter's quests are done: the story villager's talk follows it.
pub fn garden_progress(p: &Profile) -> usize {
    line_progress(p, Line::Garden).0
}

/// The most quests pinned to the sidebar at once.
pub const MAX_TRACKED: usize = 2;

/// Pins a quest (newest last; the oldest pin drops when the list is full). False when it is already pinned.
pub fn track(p: &mut Profile, key: &str) -> bool {
    if is_tracked(p, key) {
        return false;
    }
    if p.quest_tracks.len() >= MAX_TRACKED {
        p.quest_tracks.remove(0);
    }
    p.quest_tracks.push(key.to_string());
    true
}

/// Unpins a quest.
pub fn untrack(p: &mut Profile, key: &str) {
    p.quest_tracks.retain(|k| k != key);
}

/// Pins the quest when it is not, unpins it when it is. Returns whether it is now pinned.
pub fn toggle_track(p: &mut Profile, key: &str) -> bool {
    if is_tracked(p, key) {
        untrack(p, key);
        false
    } else {
        track(p, key)
    }
}

pub fn is_tracked(p: &Profile, key: &str) -> bool {
    p.quest_tracks.iter().any(|k| k == key)
}

/// The pinned quests that are still open, in pin order (a finished or locked one stays pinned but is not listed).
pub fn tracked(p: &Profile, season: u32) -> Vec<QuestView> {
    p.quest_tracks
        .iter()
        .filter_map(|k| ALL.iter().find(|q| q.key == *k))
        .map(|q| view(p, q, season))
        .filter(|v| v.state == State::Active)
        .collect()
}

/// The quest the sidebar shows: the first open pinned quest, else the first open one on the board.
pub fn headline(p: &Profile, season: u32) -> Option<QuestView> {
    tracked(p, season).into_iter().next().or_else(|| {
        board(p, season)
            .into_iter()
            .find(|v| v.state == State::Active)
    })
}

/// The quests of one chapter in authored order.
pub fn of_line(line: Line) -> impl Iterator<Item = &'static Quest> {
    ALL.iter().filter(move |q| q.line == line)
}

/// Done and all, for a chapter's bar.
pub fn line_progress(p: &Profile, line: Line) -> (usize, usize) {
    let all = of_line(line).count();
    (of_line(line).filter(|q| done(p, q)).count(), all)
}

/// A quest's place on its chapter's map: a column (how far along its chain) and a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Node {
    pub quest: &'static Quest,
    pub col: usize,
    pub row: usize,
    /// The quest it hangs from, when that one is in the same chapter.
    pub parent: Option<&'static Quest>,
}

/// The chapter's map: a chain runs left to right, a quest with no prerequisite starts a new row.
pub fn layout(line: Line) -> Vec<Node> {
    let mut nodes: Vec<Node> = Vec::new();
    // The ten first steps would not fit in one row: they snake, five across.
    if line == Line::FirstSteps {
        let all: Vec<&'static Quest> = of_line(line).collect();
        return all
            .iter()
            .enumerate()
            .map(|(i, &quest)| {
                let (row, at) = (i / 5, i % 5);
                Node {
                    quest,
                    col: if row % 2 == 0 { at } else { 4 - at },
                    row,
                    parent: i.checked_sub(1).map(|p| all[p]),
                }
            })
            .collect();
    }
    // A chapter with no chain at all (the festivals) is one row, left to right.
    if of_line(line).all(|q| q.after.is_none()) {
        return of_line(line)
            .enumerate()
            .map(|(col, quest)| Node {
                quest,
                col,
                row: 0,
                parent: None,
            })
            .collect();
    }
    for q in of_line(line) {
        let parent = q
            .after
            .and_then(|a| nodes.iter().find(|n| n.quest.key == a).copied());
        let col = parent.map_or(0, |n| n.col + 1);
        let mut row = parent.map_or(0, |n| n.row);
        while nodes.iter().any(|n| n.col == col && n.row == row) {
            row += 1;
        }
        nodes.push(Node {
            quest: q,
            col,
            row,
            parent: parent.map(|n| n.quest),
        });
    }
    nodes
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
    fn every_chapter_has_quests_and_a_map_with_no_overlap() {
        for line in LINES {
            let nodes = layout(line);
            assert!(!nodes.is_empty(), "{}", line.name());
            for (i, a) in nodes.iter().enumerate() {
                assert!(nodes[i + 1..]
                    .iter()
                    .all(|b| (a.col, a.row) != (b.col, b.row)));
            }
        }
        assert_eq!(
            ALL.len(),
            LINES.iter().map(|l| of_line(*l).count()).sum::<usize>()
        );
    }

    #[test]
    fn errands_follow_the_villagers_bonds() {
        let mut p = Profile::new();
        let e = errands(&p);
        assert_eq!(e.len(), 3);
        assert!(e.iter().all(|x| !x.taken && x.done == 0));
        p.villager_bonds.map.insert(
            "Hallie".into(),
            crate::villagers::bond::Bond {
                taken: true,
                done: 2,
                ..Default::default()
            },
        );
        let h = errands(&p)
            .into_iter()
            .find(|x| x.giver == "Hallie")
            .unwrap();
        assert!(h.taken && h.done == 2 && h.crop_name == "Wheat");
        assert_eq!(garden_progress(&p), 0);
    }

    #[test]
    fn pins_keep_two_newest_and_only_open_ones_show() {
        let mut p = Profile::new();
        for k in ["kindling", "sticky_work", "seed_money"] {
            assert!(track(&mut p, k));
        }
        assert_eq!(p.quest_tracks, ["sticky_work", "seed_money"]);
        assert!(!track(&mut p, "seed_money"));
        assert!(!toggle_track(&mut p, "seed_money"));
        assert_eq!(tracked(&p, 0).len(), 1);
        assert_eq!(headline(&p, 0).unwrap().quest.key, "sticky_work");
        // A locked quest stays pinned but does not headline.
        track(&mut p, "long_winter");
        assert!(tracked(&p, 0).iter().all(|v| v.quest.key != "long_winter"));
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
