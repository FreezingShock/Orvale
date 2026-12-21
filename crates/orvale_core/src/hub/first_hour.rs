//! The guided first hour (21 Dec 2026, Nate): ten steps from the first talk with the village elder to the first
//! errand in the Garden. Each step is one quest of the First Steps chapter (`hub::quests`), and reads what the profile
//! already counts: collections, recipes made, kinds slain, villager bonds and skill levels. Only two things are new
//! (the elder was met, the Quests page was opened), plus the player's choice to skip and how many rewards were paid.

use super::skills::{self, HubSkill};
use crate::gameplay::hearth::Find;
use crate::gameplay::profile::Profile;

/// Farming level that opens the Garden's Thinway (Nate, 21 Dec).
pub const GARDEN_LEVEL: u32 = 5;

/// `Profile::guide` bits.
pub const MET_ELDER: u8 = 1;
pub const OPENED_QUESTS: u8 = 2;
pub const SKIPPED: u8 = 4;

/// The step that needs a zombie: the elder calls one up, so nobody waits for night.
pub const FIGHT: usize = 7;

/// One step as authored.
pub struct Step {
    pub key: &'static str,
    pub name: &'static str,
    /// What the quest window says.
    pub blurb: &'static str,
    /// The short goal on the sidebar plate.
    pub goal: &'static str,
    /// The notice when the step starts. `{talk}`, `{pack}`, `{book}` and `{wheel}` become the player's keys.
    pub hint: &'static str,
    /// What the elder says while this is the step to do.
    pub elder: &'static str,
    /// Handed over when the step is done.
    pub gift: Option<(&'static str, u32)>,
}

pub const STEPS: [Step; 10] = [
    Step {
        key: "first_meet",
        name: "By the Cairn",
        blurb: "Elder Rowan waits on the paving near the cairn.",
        goal: "Talk to Elder Rowan",
        hint: "Find Elder Rowan by the cairn. Talk with {talk}.",
        elder: "Ah, you're awake. Walk with me, one small thing at a time.",
        gift: None,
    },
    Step {
        key: "first_wood",
        name: "First Armful",
        blurb: "Everything starts with wood. Fell some oak.",
        goal: "Break 10 oak logs",
        hint: "Hold the left button on an oak trunk to break it.",
        elder: "Wood first. Ten oak logs. Hold your swing on the trunk until it gives.",
        gift: None,
    },
    Step {
        key: "first_table",
        name: "A Place to Work",
        blurb: "Turn logs into planks, and four planks into a crafting table.",
        goal: "Make a crafting table",
        hint: "Press {pack} for your pack. Craft planks, then a crafting table.",
        elder: "Open your pack. Logs make planks, and four planks make a crafting table.",
        gift: Some(("orvale:sap", 2)),
    },
    Step {
        key: "first_book",
        name: "The Hearthbook",
        blurb: "The Hearthbook keeps your skills, your quests and what you've found.",
        goal: "Open the Quests page",
        hint: "Press {book} for the Hearthbook, then open Quests.",
        elder: "That book of yours remembers everything. Open it and look at your quests.",
        gift: None,
    },
    Step {
        key: "first_stone",
        name: "Below the Grass",
        blurb: "Dig down to the stone and bring some up.",
        goal: "Dig 20 cobblestone",
        hint: "Dig through the dirt to stone. Don't dig straight down.",
        elder: "Stone next. Twenty pieces. Dig at a slope, so you can walk back out.",
        gift: None,
    },
    Step {
        key: "first_harvest",
        name: "The Village Rows",
        blurb: "The village fields are ripe in places. Harvest wheat, and put seed back.",
        goal: "Harvest 8 wheat",
        hint: "Break ripe wheat, then right-click the soil with seeds to replant.",
        elder: "The fields by the houses could use you. Take ripe wheat, and put seed back.",
        gift: Some(("orvale:wheat_seeds", 8)),
    },
    Step {
        key: "first_trade",
        name: "Hearth Marks",
        blurb: "Villagers buy what their trade uses and pay in Hearth Marks.",
        goal: "Trade with a villager",
        hint: "Talk to a villager with {talk}, then ask to see their wares.",
        elder: "Now learn what things are worth. Trade with anyone who has a bench. The growers buy wheat.",
        gift: Some(("orvale:hearth_mark", 3)),
    },
    Step {
        key: "first_fight",
        name: "Keep Your Feet",
        blurb: "Make a sword and put down one zombie.",
        goal: "Make a sword, beat a zombie",
        hint: "Craft a sword in your pack, then ask Elder Rowan for a practice zombie.",
        elder: "Nights bite. Make yourself a sword. When it's ready, I'll call up something to try it on.",
        gift: Some(("orvale:sap", 3)),
    },
    Step {
        key: "first_fields",
        name: "Green Hands",
        blurb: "The way to the Garden opens to a practised farmer.",
        goal: "Reach Farming 5",
        hint: "Keep harvesting and replanting until Farming 5.",
        elder: "There's a Garden beyond the Thinway, but it only opens to a farmer. Reach Farming 5.",
        gift: None,
    },
    Step {
        key: "first_garden",
        name: "The Thinway",
        blurb: "Step through to the Garden and take a crop errand from someone there.",
        goal: "Take a Garden errand",
        hint: "Hold {wheel}, pick the Garden, walk through, and ask for work.",
        elder: "You're ready. Call the Thinway, choose the Garden, and ask the folk there for work.",
        gift: None,
    },
];

/// The keys of the steps as quest keys, in order.
pub fn index_of(key: &str) -> Option<usize> {
    STEPS.iter().position(|s| s.key == key)
}

fn crafted_sword(p: &Profile) -> bool {
    crate::gameplay::data::ITEMS
        .iter()
        .any(|d| d.key.ends_with("_sword") && p.hearth.has(Find::Craft, d.key))
}

/// The parts of step `i`: what each says, how far along it is, and how far it must go.
pub fn parts(p: &Profile, i: usize) -> Vec<(&'static str, u32, u32)> {
    let step = &STEPS[i];
    let flag = |on: bool| u32::from(on);
    let count = |key: &str, need: u32| vec![(step.goal, p.collections.count(key).min(need), need)];
    match i {
        0 => vec![(step.goal, flag(p.guide & MET_ELDER != 0), 1)],
        1 => count("orvale:oak_log", 10),
        2 => vec![(
            step.goal,
            flag(p.hearth.has(Find::Craft, "crafting_table")),
            1,
        )],
        3 => vec![(step.goal, flag(p.guide & OPENED_QUESTS != 0), 1)],
        4 => count("cobble", 20),
        5 => count("orvale:wheat", 8),
        6 => vec![(
            step.goal,
            flag(p.villager_bonds.map.values().any(|b| b.trades > 0)),
            1,
        )],
        FIGHT => vec![
            ("Make a sword", flag(crafted_sword(p)), 1),
            ("Beat a zombie", flag(p.hearth.has(Find::Slay, "Zombie")), 1),
        ],
        8 => vec![(
            step.goal,
            skills::level(p, HubSkill::Farming).min(GARDEN_LEVEL),
            GARDEN_LEVEL,
        )],
        _ => {
            let taken = crate::hub::quests::errands(p)
                .iter()
                .any(|e| e.taken || e.done > 0);
            vec![(step.goal, flag(taken), 1)]
        }
    }
}

fn met(p: &Profile, i: usize) -> bool {
    parts(p, i).iter().all(|&(_, have, need)| have >= need)
}

/// Steps finished in order: also the index of the step to do now (`STEPS.len()` when all are done).
pub fn done_count(p: &Profile) -> usize {
    (0..STEPS.len()).take_while(|&i| met(p, i)).count()
}

/// The step the elder and the sidebar lead with, unless the player skipped the guide or finished it.
pub fn current(p: &Profile) -> Option<usize> {
    let n = done_count(p);
    (p.guide & SKIPPED == 0 && n < STEPS.len()).then_some(n)
}

/// Hands over the gifts of every step finished since the last call. True when a step was newly finished.
pub fn claim_gifts(p: &mut Profile) -> bool {
    let done = done_count(p);
    let paid = usize::from(p.guide_paid);
    for step in STEPS.iter().take(done).skip(paid) {
        if let Some((key, n)) = step.gift {
            // A full bag loses the gift rather than stall the guide.
            let _ = p.inventory.add_material(key, n);
        }
    }
    p.guide_paid = done.max(paid) as u8;
    done > paid
}

/// Whether the Garden's Thinway is open to this player.
pub fn garden_open(p: &Profile) -> bool {
    skills::level(p, HubSkill::Farming) >= GARDEN_LEVEL
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_player_starts_at_the_elder_and_the_garden_is_shut() {
        let mut p = Profile::new();
        assert_eq!(current(&p), Some(0));
        assert!(!garden_open(&p));
        p.guide |= MET_ELDER;
        assert_eq!(current(&p), Some(1));
        p.collections.record("orvale:oak_log", 10);
        assert_eq!(current(&p), Some(2));
        p.guide |= SKIPPED;
        assert_eq!(current(&p), None);
    }

    #[test]
    fn steps_count_only_in_order() {
        let mut p = Profile::new();
        p.collections.record("cobble", 50);
        assert_eq!(done_count(&p), 0);
    }

    #[test]
    fn a_gift_is_handed_over_once() {
        let mut p = Profile::new();
        p.guide = MET_ELDER;
        p.collections.record("orvale:oak_log", 10);
        p.hearth
            .record(crate::gameplay::hearth::Find::Craft, "crafting_table");
        assert!(claim_gifts(&mut p));
        assert_eq!(p.inventory.count("orvale:sap"), 2);
        assert!(!claim_gifts(&mut p));
        assert_eq!(p.inventory.count("orvale:sap"), 2);
    }

    #[test]
    fn every_gift_is_an_item_the_bag_takes() {
        for s in &STEPS {
            if let Some((key, n)) = s.gift {
                let mut p = Profile::new();
                assert!(p.inventory.add_material(key, n).is_ok(), "{key}");
            }
        }
    }
}
