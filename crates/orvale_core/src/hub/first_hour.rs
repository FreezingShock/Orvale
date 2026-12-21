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
        gift: Some(("orvale:hearth_mark", 3)),
    },
    Step {
        key: "first_trade",
        name: "Hearth Marks",
        blurb: "Villagers buy what their trade uses and pay in Hearth Marks.",
        goal: "Trade with a villager",
        hint: "Talk to a villager with {talk}, then ask to see their wares.",
        elder: "Now learn what things are worth. Take these marks and buy something from anyone with a bench.",
        gift: Some(("orvale:wheat_seeds", 8)),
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
        blurb: "The Garden opens at Farming 5. Harvest ripe crops and plant each one again. While they grow back, sell spare wheat or gather wood and stone.",
        goal: "XP to Farming 5",
        hint: "Harvest and replant to Farming 5. While crops regrow, trade or gather.",
        elder: "The Garden only opens at Farming 5. Harvest, and plant every one again. While they grow, sell your spare wheat or fetch wood and stone.",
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

/// A sword made at some point, or one in the bag (found or bought counts, so nobody is stuck).
fn has_sword(p: &Profile) -> bool {
    let held = p.inventory.slots().iter().flatten().any(
        |s| matches!(s, crate::gameplay::inventory::Stack::Gear(g) if g.item.ends_with("_sword")),
    );
    held || crate::gameplay::data::ITEMS
        .iter()
        .any(|d| d.key.ends_with("_sword") && p.hearth.has(Find::Craft, d.key))
}

/// The parts of step `i`: what each says, how far along it is, and how far it must go.
pub fn parts(p: &Profile, i: usize) -> Vec<(&'static str, u32, u32)> {
    let mut parts = counted(p, i);
    // A step already paid out stays done: villager bonds load after the profile, and a sword can be lost.
    if i < usize::from(p.guide_paid) {
        for part in &mut parts {
            part.1 = part.2;
        }
    }
    parts
}

fn counted(p: &Profile, i: usize) -> Vec<(&'static str, u32, u32)> {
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
            ("Make a sword", flag(has_sword(p)), 1),
            ("Beat a zombie", flag(p.hearth.has(Find::Slay, "Zombie")), 1),
        ],
        // Counted in XP, so the bar moves with every harvest and not only five times.
        8 => {
            let need = crate::buttons::xp_for(GARDEN_LEVEL) as u32;
            let xp = p.buttons.skill_xp[crate::buttons::Skill::Farming.index()];
            vec![(step.goal, xp.min(u64::from(need)) as u32, need)]
        }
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

    /// Does what step `i` asks, the way the game counts it.
    fn play(p: &mut Profile, i: usize) {
        use crate::gameplay::hearth::Find;
        match i {
            0 => p.guide |= MET_ELDER,
            1 => drop(p.collections.record("orvale:oak_log", 10)),
            2 => drop(p.hearth.record(Find::Craft, "crafting_table")),
            3 => p.guide |= OPENED_QUESTS,
            4 => drop(p.collections.record("cobble", 20)),
            5 => drop(p.collections.record("orvale:wheat", 8)),
            6 => {
                p.villager_bonds
                    .map
                    .entry(Default::default())
                    .or_default()
                    .trades = 1
            }
            FIGHT => {
                p.hearth.record(Find::Craft, "orvale:wood_sword");
                p.hearth.record(Find::Slay, "Zombie");
            }
            8 => p.buttons.skill_xp[crate::buttons::Skill::Farming.index()] = u64::MAX / 2,
            _ => {
                p.villager_bonds
                    .map
                    .entry("Hallie".into())
                    .or_default()
                    .done = 1;
            }
        }
    }

    /// Saves and loads the profile as the game does. Villager bonds live in their own file, so they come back empty.
    fn reload(p: &Profile) -> Profile {
        use crate::save::codec;
        let mut snap = codec::tests::sample();
        snap.profile = p.clone();
        codec::decode(&codec::encode(&snap, 0))
            .unwrap()
            .snapshot
            .profile
    }

    #[test]
    fn all_ten_steps_finish_in_order_and_survive_a_reload() {
        let mut p = Profile::new();
        for i in 0..STEPS.len() {
            assert_eq!(current(&p), Some(i), "before step {}", i + 1);
            play(&mut p, i);
            claim_gifts(&mut p);
            assert_eq!(done_count(&p), i + 1, "after step {}", i + 1);
            let back = reload(&p);
            assert_eq!(done_count(&back), i + 1, "reload after step {}", i + 1);
        }
        assert!(garden_open(&p));
        assert_eq!(current(&p), None);
    }

    #[test]
    fn a_finished_step_never_comes_undone() {
        let mut p = Profile::new();
        for i in 0..=FIGHT {
            play(&mut p, i);
        }
        claim_gifts(&mut p);
        p.villager_bonds = Default::default();
        assert_eq!(current(&p), Some(8));
    }

    #[test]
    fn the_marks_arrive_before_the_trade_step() {
        let mut p = Profile::new();
        for i in 0..6 {
            play(&mut p, i);
        }
        claim_gifts(&mut p);
        assert_eq!(current(&p), Some(6));
        assert!(p.inventory.count("orvale:hearth_mark") >= 1);
    }

    #[test]
    fn a_found_sword_counts_for_the_fight() {
        let mut p = Profile::new();
        p.inventory
            .add_gear(crate::gameplay::item::Gear {
                item: "orvale:wood_sword",
                prefix: None,
                enchants: Vec::new(),
            })
            .unwrap();
        assert_eq!(parts(&p, FIGHT)[0].1, 1);
    }

    #[test]
    fn the_farming_step_counts_xp_and_ends_when_the_garden_opens() {
        let mut p = Profile::new();
        let need = crate::buttons::xp_for(GARDEN_LEVEL);
        let farm = crate::buttons::Skill::Farming.index();
        p.buttons.skill_xp[farm] = need - 1;
        assert_eq!(parts(&p, 8)[0].1, need as u32 - 1);
        assert!(!garden_open(&p));
        p.buttons.skill_xp[farm] = need;
        assert_eq!(parts(&p, 8)[0].1, need as u32);
        assert!(garden_open(&p));
    }
}
