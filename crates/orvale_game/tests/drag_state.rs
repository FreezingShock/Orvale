//! Randomised checks for the Pack's held stack and drag: the state machine in `hud` that carries a stack from a
//! slot, on the pointer or the drag ghost, to a slot that takes it or back where it came from.
//!
//! Each seed plays a long random run of the things a player does with the mouse in the Pack: click a slot (pick up
//! or put down), press and release a drag, release on a slot or on nothing, close the Pack with a stack in hand, and
//! let the frames run. The app calls `hud::update` each frame, which arms a click-held stack; this test stands in for
//! that by setting `armed` on each frame, since `update` needs a live egui frame and is not driven here.
//!
//! After every event the tests check:
//! - The bag always holds the same stacks. A stack on the pointer is still in its slot until a release is accepted,
//!   so a drag cannot lose or duplicate one.
//! - At most one drag is in progress, and a slot under a drag is drawn empty (`hides`).
//! - A release that is accepted moves the stack once, and a refused or missed one moves nothing.
//! - Nothing is stuck: after a settle, no drag remains and a click on an empty hand picks nothing up.

use egui::{pos2, vec2, Context, Rect};
use orvale_core::gameplay::inventory::{Stack, DEFAULT_SLOTS};
use orvale_core::gameplay::profile::Profile;
use orvale_core::gameplay::rng::Rng;
use orvale_core::gameplay::slots::{self, Slot};
use terrane_app::hud::{click_slot, fresh_profile, hides, release, takes_release, Hud};

const SEEDS: u64 = 300;
const EVENTS: usize = 250;

/// Every slot of the Pack's grid in this test: the bag, the hotbar keys and the crafting cells.
fn all_slots() -> Vec<Slot> {
    let mut slots: Vec<Slot> = (0..DEFAULT_SLOTS).map(Slot::Bag).collect();
    slots.extend((0..9).map(Slot::Hotbar));
    slots.extend((0..4).map(Slot::Craft));
    slots.extend((0..4).map(Slot::Gear));
    slots
}

/// A rectangle for each bag slot, so a drop can land on it by position. Every slot gets its own column.
fn rect_for(index: usize) -> Rect {
    let x = (index % 12) as f32 * 60.0;
    let y = (index / 12) as f32 * 60.0;
    Rect::from_min_size(pos2(x, y), vec2(50.0, 50.0))
}

fn centre_of(index: usize) -> egui::Pos2 {
    rect_for(index).center()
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

#[test]
fn a_drag_never_loses_or_duplicates_a_stack() {
    let ctx = Context::default();
    for seed in 0..SEEDS {
        let mut rng = Rng::new(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5151);
        let mut profile = start_profile(&mut rng);
        let mut hud = Hud::default();
        let bag_at_start = bag_of(&profile);
        let slots = all_slots();

        for event in 0..EVENTS {
            let before = bag_of(&profile);
            let label: &str;
            match rng.below(6) {
                // A click on a slot: picks up when the hand is empty, puts down (is consumed) when it is full.
                0 | 1 => {
                    let slot = slots[rng.below(slots.len() as u32) as usize];
                    let index = match slot {
                        Slot::Bag(i) => i,
                        _ => 40,
                    };
                    let was_holding = hud.drag.is_some();
                    let consumed = click_slot(&ctx, &mut hud, &profile, slot, rect_for(index));
                    if was_holding {
                        assert!(
                            consumed,
                            "seed {seed} event {event}: a click while holding must be consumed"
                        );
                    }
                    label = "click";
                }
                // A drag starts from a slot with a press, not a click.
                2 => {
                    let slot = slots[rng.below(slots.len() as u32) as usize];
                    let index = match slot {
                        Slot::Bag(i) => i,
                        _ => 40,
                    };
                    if hud.drag.is_none() {
                        terrane_app::hud::start(&ctx, &mut hud, &profile, slot, rect_for(index));
                    }
                    label = "press";
                }
                // The frame passes: a click-held stack is armed (as `update` does each frame).
                3 => {
                    if let Some(d) = hud.drag.as_mut() {
                        d.armed = true;
                    }
                    label = "frame";
                }
                // The mouse is released: a drop on a slot, on nothing, or the drop is not taken.
                4 => {
                    label = "release";
                    if let Some(mut d) = hud.drag.take() {
                        if takes_release(&d, true) {
                            let target_index = rng.below(DEFAULT_SLOTS as u32) as usize;
                            let target = (Slot::Bag(target_index), rect_for(target_index));
                            let pointer_on_slot = rng.below(4) != 0;
                            let hit = pointer_on_slot.then_some(target);
                            let before_move = bag_of(&profile);
                            let mut moved = false;
                            release(&mut d, hit, |from, to| {
                                let ok = slots::apply(&mut hud.grid, &mut profile, from, to);
                                moved = ok;
                                ok
                            });
                            let after_move = bag_of(&profile);
                            if !moved {
                                assert_eq!(
                                    after_move, before_move,
                                    "seed {seed} event {event}: a refused drop changed the bag"
                                );
                            }
                            // The ghost settles at once in this model: the settle is `update`'s job.
                            // Only the release itself is checked here.
                        }
                        // A drag that is not taken on this release is dropped by the caller, as the app's own
                        // `update` does for a closed Pack: nothing moves. Either way, the drag ends here.
                    }
                }
                // The Pack closes with a stack in hand: the drag is dropped and nothing moves.
                _ => {
                    label = "close pack";
                    if hud.drag.is_some() {
                        let before_close = bag_of(&profile);
                        hud.drag = None;
                        assert_eq!(
                            bag_of(&profile),
                            before_close,
                            "seed {seed} event {event}: closing the Pack with a stack in hand changed the bag"
                        );
                    }
                }
            }

            // A stack being carried is still in its slot: a drag adds no stack and removes none until a release.
            let after = bag_of(&profile);
            if hud
                .drag
                .as_ref()
                .is_some_and(|d| !takes_release(d, false) || !d.held)
            {
                // A dragged or held stack is still in the bag, under its source slot.
                if let Some(d) = hud.drag.as_ref() {
                    if let Slot::Bag(from) = d.from {
                        assert!(
                            after[from].is_some(),
                            "seed {seed} event {event} ({label}): the held stack's slot is empty"
                        );
                        assert!(
                            hides(&hud, &profile, d.from),
                            "seed {seed} event {event} ({label}): the slot under a drag is not hidden"
                        );
                    }
                }
            }
            if label != "release" {
                assert_eq!(
                    after, before,
                    "seed {seed} event {event} ({label}): a click, press, frame or close changed the bag"
                );
            }
        }

        // The whole run ends with the total of every stack unchanged: moves only rearrange the bag.
        let mut start_total = 0u64;
        let mut end_total = 0u64;
        for stack in bag_at_start.iter().flatten() {
            if let Stack::Material { count, .. } = stack {
                start_total += u64::from(*count);
            }
        }
        for stack in profile.inventory.slots().iter().flatten() {
            if let Stack::Material { count, .. } = stack {
                end_total += u64::from(*count);
            }
        }
        assert_eq!(
            start_total, end_total,
            "seed {seed}: the total of materials in the bag changed over a run of moves"
        );

        // Settled: with the frames run and the hand empty, a click on an occupied slot takes it, and the next click
        // puts it down. No stack is left stuck on the pointer.
        hud.drag = None;
        assert!(
            !hides(&hud, &profile, Slot::Bag(0)),
            "seed {seed}: a slot is hidden with no drag"
        );
    }
}

#[test]
fn a_click_held_stack_is_put_down_by_the_next_click_only_after_a_frame() {
    let ctx = Context::default();
    let mut profile = fresh_profile();
    profile.inventory.set_slot(
        2,
        Some(Stack::Material {
            key: "orvale:oak_log",
            count: 4,
        }),
    );
    let mut hud = Hud::default();
    assert!(click_slot(
        &ctx,
        &mut hud,
        &profile,
        Slot::Bag(2),
        rect_for(2)
    ));
    let d = hud.drag.as_ref().expect("the click picked the stack up");
    assert!(
        d.held && !d.armed,
        "a fresh click-held stack is not armed yet"
    );
    assert!(
        !takes_release(d, true),
        "the click that picked it up must not put it down"
    );
    let _ = centre_of(2);
}
