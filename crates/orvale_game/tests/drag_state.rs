//! Randomised checks for the Pack's drags and its click-held stack: the state machine in `hud` that moves a stack
//! between slots by a drag, or by clicks (left click takes or places the whole stack, right click one item).
//!
//! Each seed plays a long random run of the things a player does with the mouse in the Pack: left and right clicks on
//! slots, presses that start a drag, releases on a slot or on nothing, and closing the Pack with a stack in hand.
//! `hud::update` is not driven here (it needs a live egui frame), so the frame step is left out.
//!
//! After every event the tests check:
//! - Items are conserved: the bag plus the stack held by click always hold the same total of materials.
//! - A click while holding is consumed, and a refused click changes nothing.
//! - A dragged stack stays in its slot until a release is accepted, and the slot under it is drawn empty.
//! - Closing the Pack gives the held stack back to the bag, or keeps it held when the bag has no room.
//! - Nothing is stuck: after the run, with the hand emptied, no drag remains.

use egui::{pos2, vec2, Context, Rect};
use orvale_core::gameplay::inventory::{Stack, DEFAULT_SLOTS};
use orvale_core::gameplay::profile::Profile;
use orvale_core::gameplay::rng::Rng;
use orvale_core::gameplay::slots::{self, Slot};
use terrane_app::hud::{fresh_profile, hand_click, hand_held, hides, release, takes_release, Hud};

const SEEDS: u64 = 300;
const EVENTS: usize = 250;

/// Every slot of the Pack's grid in this test: the bag, the hotbar keys and the crafting cells.
fn all_slots() -> Vec<Slot> {
    let mut slots: Vec<Slot> = (0..DEFAULT_SLOTS).map(Slot::Bag).collect();
    slots.extend((0..9).map(Slot::Hotbar));
    slots.extend((0..4).map(Slot::Craft));
    slots
}

fn rect_for(index: usize) -> Rect {
    let x = (index % 12) as f32 * 60.0;
    let y = (index / 12) as f32 * 60.0;
    Rect::from_min_size(pos2(x, y), vec2(50.0, 50.0))
}

/// Puts a few known stacks in the bag so every move has something to carry.
fn start_profile(rng: &mut Rng) -> Profile {
    let mut profile = fresh_profile();
    for slot in 0..DEFAULT_SLOTS {
        profile.inventory.set_slot(slot, None);
    }
    for slot in 0..8 {
        let key = if rng.below(2) == 0 {
            "orvale:oak_log"
        } else {
            "orvale:sap"
        };
        profile.inventory.set_slot(
            slot,
            Some(Stack::Material {
                key,
                count: 1 + rng.below(40),
            }),
        );
    }
    profile
}

/// The bag as a list of its stacks, so a change in any slot shows.
fn bag_of(profile: &Profile) -> Vec<Option<Stack>> {
    profile.inventory.slots().to_vec()
}

/// The total of all materials in the bag, the crafting cells (real slots) and the stack held by click.
fn items(profile: &Profile, hud: &Hud) -> u64 {
    let bag: u64 = profile
        .inventory
        .slots()
        .iter()
        .flatten()
        .map(|s| match s {
            Stack::Material { count, .. } => u64::from(*count),
            Stack::Gear(_) => 0,
        })
        .sum();
    let hand: u64 = match hud.drag.as_ref() {
        Some(d) if d.held => match &d.stack {
            Stack::Material { count, .. } => u64::from(*count),
            Stack::Gear(_) => 0,
        },
        _ => 0,
    };
    let cells: u64 = hud.grid.iter().flatten().map(|&(_, n)| u64::from(n)).sum();
    bag + hand + cells
}

#[test]
fn a_run_of_clicks_drags_and_closes_never_loses_or_duplicates_an_item() {
    let ctx = Context::default();
    for seed in 0..SEEDS {
        let mut rng = Rng::new(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5151);
        let mut profile = start_profile(&mut rng);
        let mut hud = Hud::default();
        let total_at_start = items(&profile, &hud);
        let slots = all_slots();

        for event in 0..EVENTS {
            let before = bag_of(&profile);
            let holding = hud.drag.is_some();
            let mut label = "click";
            match rng.below(7) {
                // A left or right click on a slot. Holding: the click places (one item on a right click) and is consumed.
                0 | 1 | 2 => {
                    let slot = slots[rng.below(slots.len() as u32) as usize];
                    let index = match slot {
                        Slot::Bag(i) => i,
                        _ => 40,
                    };
                    let one = rng.below(2) == 0;
                    let consumed =
                        hand_click(&ctx, &mut hud, &mut profile, slot, rect_for(index), one);
                    if holding {
                        assert!(
                            consumed,
                            "seed {seed} event {event}: a click while holding must be consumed"
                        );
                    }
                    if !consumed {
                        assert_eq!(
                            bag_of(&profile),
                            before,
                            "seed {seed} event {event}: a click that is not taken changed the bag"
                        );
                    }
                }
                // A press that starts a drag from a slot, with the hand empty.
                3 => {
                    label = "press";
                    let slot = slots[rng.below(slots.len() as u32) as usize];
                    let index = match slot {
                        Slot::Bag(i) => i,
                        _ => 40,
                    };
                    if hud.drag.is_none() {
                        terrane_app::hud::start(&ctx, &mut hud, &profile, slot, rect_for(index));
                    }
                    assert_eq!(
                        bag_of(&profile),
                        before,
                        "seed {seed} event {event}: a press moved a stack"
                    );
                }
                // The mouse is released: a dragged stack is dropped on a slot, on nothing, or the drop is not taken.
                4 => {
                    label = "release";
                    if let Some(mut d) = hud.drag.take() {
                        if takes_release(&d, true) {
                            let target_index = rng.below(DEFAULT_SLOTS as u32) as usize;
                            let target = (Slot::Bag(target_index), rect_for(target_index));
                            let hit = (rng.below(4) != 0).then_some(target);
                            release(&mut d, hit, |from, to| {
                                slots::apply(&mut hud.grid, &mut profile, from, to)
                            });
                            // The dragged stack flies to its slot; the test ends it here, as the app does on arrival.
                        } else {
                            // A click-held stack is not put down by a release: it stays on the pointer.
                            hud.drag = Some(d);
                        }
                    } else {
                        assert_eq!(bag_of(&profile), before);
                    }
                }
                // The Pack closes with a stack in hand: it goes back into the bag, or stays held if there is no room.
                _ => {
                    label = "close pack";
                    // The crafting cells go back to the bag too, as far as it has room.
                    slots::return_grid(&mut hud.grid, &mut profile);
                    if let Some(mut d) = hud.drag.take() {
                        if d.held {
                            if let Err(stack) = slots::stow(&mut profile, d.stack.clone()) {
                                d.stack = stack;
                                hud.drag = Some(d);
                            }
                        }
                    }
                }
            }

            // Items are never created or lost by any of these events.
            assert_eq!(
                items(&profile, &hud),
                total_at_start,
                "seed {seed} event {event} ({label}): the bag and the hand no longer hold the same items"
            );
            // A dragged stack is still in its slot, which is drawn empty while the drag runs.
            if let Some(d) = hud.drag.as_ref().filter(|d| !d.held) {
                if let Slot::Bag(from) = d.from {
                    let after = bag_of(&profile);
                    assert!(
                        after[from].is_some(),
                        "seed {seed} event {event} ({label}): the dragged stack's slot is empty"
                    );
                    assert!(
                        hides(&hud, &profile, d.from),
                        "seed {seed} event {event} ({label}): the slot under a drag is not hidden"
                    );
                }
            }
        }

        // Settled: close the Pack with a stack in hand, so nothing is left held, and every item is in the bag.
        if let Some(d) = hud.drag.take() {
            if d.held {
                slots::stow(&mut profile, d.stack.clone())
                    .expect("the bag has room for what it gave up");
            }
        }
        assert!(
            !hand_held(&hud),
            "seed {seed}: a stack is still held after closing"
        );
        assert_eq!(
            items(&profile, &hud),
            total_at_start,
            "seed {seed}: items changed by the settle"
        );
    }
}

#[test]
fn a_click_held_stack_leaves_its_slot_and_is_placed_by_the_next_click() {
    let ctx = Context::default();
    let mut profile = fresh_profile();
    for slot in 0..DEFAULT_SLOTS {
        profile.inventory.set_slot(slot, None);
    }
    profile.inventory.set_slot(
        2,
        Some(Stack::Material {
            key: "orvale:oak_log",
            count: 6,
        }),
    );
    let mut hud = Hud::default();
    // An empty bag slot takes no click: the caller keeps its own click.
    assert!(!hand_click(
        &ctx,
        &mut hud,
        &mut profile,
        Slot::Bag(3),
        rect_for(3),
        false
    ));
    // The left click takes all six out of slot 2.
    assert!(hand_click(
        &ctx,
        &mut hud,
        &mut profile,
        Slot::Bag(2),
        rect_for(2),
        false
    ));
    assert!(hand_held(&hud));
    assert_eq!(profile.inventory.get(2), None);
    // A right click places one of them into slot 7, and five stay in the hand.
    assert!(hand_click(
        &ctx,
        &mut hud,
        &mut profile,
        Slot::Bag(7),
        rect_for(7),
        true
    ));
    assert_eq!(
        profile.inventory.get(7).cloned(),
        Some(Stack::Material {
            key: "orvale:oak_log",
            count: 1
        })
    );
    assert!(hand_held(&hud));
    assert!(
        !takes_release(hud.drag.as_ref().unwrap(), true),
        "a release does not put a click-held stack down"
    );
    assert_eq!(items(&profile, &hud), 6);
}
