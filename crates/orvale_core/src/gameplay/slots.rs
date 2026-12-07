//! The rules for moving a stack between slots: the Pack's bag, the hotbar keys, the four gear slots and the 2 by 2
//! crafting grid. Pure logic, so it is tested here and drawn by the HUD (`terrane_app`), which asks it what a drop
//! may do. A drop that is refused changes nothing.
//!
//! A drop onto a bag slot merges the same material up to the stack limit, swaps different stacks, and moves into an
//! empty slot. Gear goes only into the gear slot it fits. A crafting cell takes the kind of a material and never
//! holds a stack. A hotbar key points at a bag slot, so dragging a hotbar cell moves the bag slot it points at.

use super::inventory::{Stack, STACK_LIMIT};
use super::item::Gear;
use super::profile::Profile;

/// A slot in the Pack, the hotbar or the crafting grid. `Bag` and `Hotbar` hold the bag index and the hotbar key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Slot {
    Bag(usize),
    Hotbar(usize),
    /// Gear: 0 to 2 are the armour pieces, 3 is the first accessory (the Pack's four gear slots).
    Gear(usize),
    /// One of the four crafting cells.
    Craft(usize),
}

/// The bag index a slot holds, if it holds one: a bag slot, or the bag slot a hotbar key points at.
pub fn bag_of(slot: Slot, profile: &Profile) -> Option<usize> {
    match slot {
        Slot::Bag(a) => Some(a),
        Slot::Hotbar(k) => profile.hotbar.binding(k),
        Slot::Gear(_) | Slot::Craft(_) => None,
    }
}

/// The stack a slot shows, if any.
pub fn source_stack(
    grid: &[Option<(&'static str, u32)>; 4],
    profile: &Profile,
    slot: Slot,
) -> Option<Stack> {
    match slot {
        Slot::Bag(_) | Slot::Hotbar(_) => bag_of(slot, profile)
            .and_then(|a| profile.inventory.get(a))
            .cloned(),
        Slot::Gear(i) => gear_slot(profile, i).clone().map(Stack::Gear),
        Slot::Craft(c) => grid[c].map(|(key, count)| Stack::Material { key, count }),
    }
}

/// Gear slots 0 to 3 are the four armour pieces; 4 to 7 are the four trinket slots.
fn gear_slot(profile: &Profile, i: usize) -> &Option<Gear> {
    if i < 4 {
        &profile.equipment.armour[i]
    } else {
        &profile.equipment.accessories[i - 4]
    }
}

fn gear_slot_mut(profile: &mut Profile, i: usize) -> &mut Option<Gear> {
    if i < 4 {
        &mut profile.equipment.armour[i]
    } else {
        &mut profile.equipment.accessories[i - 4]
    }
}

/// Whether gear fits gear slot `i`: a piece in its armour slot, or a trinket in its own trinket slot.
fn gear_fits(i: usize, gear: &Gear) -> bool {
    use super::item::Layer;
    match gear.def().map(|d| d.layer) {
        Some(Layer::Armour(piece)) => i < 4 && piece.index() == i,
        Some(Layer::Accessory(t)) => i == 4 + t.index(),
        Some(Layer::Tool(_)) | Some(Layer::Break(_)) | None => false,
    }
}

/// Throws a bag or hotbar stack away: the slot is emptied. Returns false, and changes nothing, for a slot that
/// holds no bag stack (gear, the crafting cells, or an empty slot). Only the bag is discarded from; gear is never
/// thrown away by a drop, so it stays equipped.
pub fn discard(profile: &mut Profile, from: Slot) -> bool {
    let Some(a) = bag_of(from, profile) else {
        return false;
    };
    if profile.inventory.get(a).is_none() {
        return false;
    }
    profile.inventory.set_slot(a, None);
    true
}

/// Makes the change a drop asks for. Returns false, and changes nothing, when the stack cannot go there.
pub fn apply(
    grid: &mut [Option<(&'static str, u32)>; 4],
    profile: &mut Profile,
    from: Slot,
    to: Slot,
) -> bool {
    if from == to {
        return false;
    }
    let Some(stack) = source_stack(grid, profile, from) else {
        return false;
    };
    match to {
        Slot::Craft(c) => match (from, &stack) {
            // Two crafting cells swap their kinds.
            (Slot::Craft(s), _) => {
                grid.swap(s, c);
                true
            }
            // A material from the bag is copied into the cell as one. The bag keeps it; the count is set by clicks.
            (_, Stack::Material { key, .. }) => {
                grid[c] = Some((key, 1));
                true
            }
            _ => false,
        },
        // A hotbar key is its own bag slot, so a drop on it is a drop on that slot.
        Slot::Hotbar(j) => to_bag(profile, from, j, stack),
        Slot::Gear(i) => {
            let (Stack::Gear(gear), Some(a)) = (&stack, bag_of(from, profile)) else {
                return false;
            };
            if !gear_fits(i, gear) {
                return false;
            }
            // The piece in the slot goes back to the bag slot the gear came from.
            let displaced = gear_slot_mut(profile, i).replace(gear.clone());
            profile.inventory.set_slot(a, displaced.map(Stack::Gear));
            true
        }
        Slot::Bag(b) => to_bag(profile, from, b, stack),
    }
}

/// A drop onto bag slot `b`: a move into an empty slot, a merge of the same material up to the stack limit, or a
/// swap. Gear that comes off a gear slot swaps only with gear that fits that slot.
fn to_bag(profile: &mut Profile, from: Slot, b: usize, stack: Stack) -> bool {
    let target = profile.inventory.get(b).cloned();
    match from {
        Slot::Craft(_) => false,
        Slot::Gear(i) => {
            let Stack::Gear(gear) = stack else {
                return false;
            };
            match target {
                None => {
                    gear_slot_mut(profile, i).take();
                    profile.inventory.set_slot(b, Some(Stack::Gear(gear)));
                    true
                }
                Some(Stack::Gear(tg)) if gear_fits(i, &tg) => {
                    *gear_slot_mut(profile, i) = Some(tg);
                    profile.inventory.set_slot(b, Some(Stack::Gear(gear)));
                    true
                }
                Some(_) => false,
            }
        }
        Slot::Bag(_) | Slot::Hotbar(_) => {
            let Some(a) = bag_of(from, profile) else {
                return false;
            };
            if a == b {
                return false;
            }
            match target {
                None => {
                    profile.inventory.set_slot(a, None);
                    profile.inventory.set_slot(b, Some(stack));
                    true
                }
                Some(Stack::Material { key: tk, count: tc }) => {
                    if let Stack::Material { key: sk, count: sc } = stack {
                        if tk == sk {
                            let moved = STACK_LIMIT.saturating_sub(tc).min(sc);
                            if moved == 0 {
                                return false;
                            }
                            profile.inventory.set_slot(
                                b,
                                Some(Stack::Material {
                                    key: tk,
                                    count: tc + moved,
                                }),
                            );
                            let left = sc - moved;
                            profile.inventory.set_slot(
                                a,
                                (left > 0).then_some(Stack::Material {
                                    key: sk,
                                    count: left,
                                }),
                            );
                            return true;
                        }
                        // Different materials swap.
                        profile
                            .inventory
                            .set_slot(a, Some(Stack::Material { key: tk, count: tc }));
                        profile
                            .inventory
                            .set_slot(b, Some(Stack::Material { key: sk, count: sc }));
                        return true;
                    }
                    // Gear onto a material swaps as well.
                    profile
                        .inventory
                        .set_slot(a, Some(Stack::Material { key: tk, count: tc }));
                    profile.inventory.set_slot(b, Some(stack));
                    true
                }
                Some(other) => {
                    profile.inventory.set_slot(a, Some(other));
                    profile.inventory.set_slot(b, Some(stack));
                    true
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::inventory::HOTBAR_SIZE;

    fn log(count: u32) -> Stack {
        Stack::Material {
            key: "orvale:oak_log",
            count,
        }
    }

    fn setup() -> ([Option<(&'static str, u32)>; 4], Profile) {
        let mut profile = Profile::new();
        for key in 0..HOTBAR_SIZE {
            profile.hotbar.bind(key, key);
        }
        ([None; 4], profile)
    }

    #[test]
    fn dropping_a_stack_on_an_empty_slot_moves_it() {
        let (mut grid, mut profile) = setup();
        profile.inventory.set_slot(0, Some(log(5)));
        assert!(apply(&mut grid, &mut profile, Slot::Bag(0), Slot::Bag(20)));
        assert_eq!(profile.inventory.get(0), None);
        assert_eq!(profile.inventory.get(20), Some(&log(5)));
    }

    #[test]
    fn the_same_material_merges_up_to_the_stack_limit_and_keeps_the_rest() {
        let (mut grid, mut profile) = setup();
        profile.inventory.set_slot(0, Some(log(60)));
        profile.inventory.set_slot(1, Some(log(40)));
        assert!(apply(&mut grid, &mut profile, Slot::Bag(0), Slot::Bag(1)));
        assert_eq!(profile.inventory.get(1), Some(&log(99)));
        assert_eq!(profile.inventory.get(0), Some(&log(1)));
    }

    #[test]
    fn different_stacks_swap() {
        let (mut grid, mut profile) = setup();
        profile.inventory.set_slot(0, Some(log(3)));
        profile.inventory.set_slot(
            1,
            Some(Stack::Material {
                key: "orvale:sap",
                count: 2,
            }),
        );
        assert!(apply(&mut grid, &mut profile, Slot::Bag(0), Slot::Bag(1)));
        assert_eq!(
            profile.inventory.get(0).cloned(),
            Some(Stack::Material {
                key: "orvale:sap",
                count: 2
            })
        );
        assert_eq!(profile.inventory.get(1), Some(&log(3)));
    }

    #[test]
    fn a_full_stack_refuses_a_merge() {
        let (mut grid, mut profile) = setup();
        profile.inventory.set_slot(0, Some(log(4)));
        profile.inventory.set_slot(1, Some(log(STACK_LIMIT)));
        assert!(!apply(&mut grid, &mut profile, Slot::Bag(0), Slot::Bag(1)));
        assert_eq!(profile.inventory.get(0), Some(&log(4)));
    }

    #[test]
    fn gear_goes_only_in_the_slot_it_fits() {
        let (mut grid, mut profile) = setup();
        profile
            .inventory
            .set_slot(4, Some(Stack::Gear(Gear::new("orvale:oak_axe"))));
        profile
            .inventory
            .set_slot(5, Some(Stack::Gear(Gear::new("orvale:hearth_cloak"))));
        // An axe is a tool, which has no gear slot here.
        assert!(!apply(&mut grid, &mut profile, Slot::Bag(4), Slot::Gear(0)));
        // The cloak is the cloak trinket, gear slot 5 (4 + its trinket index 1).
        assert!(apply(&mut grid, &mut profile, Slot::Bag(5), Slot::Gear(5)));
        assert_eq!(
            profile.equipment.accessories[1],
            Some(Gear::new("orvale:hearth_cloak"))
        );
        assert_eq!(profile.inventory.get(5), None);
    }

    #[test]
    fn gear_taken_off_goes_back_to_the_bag_and_swaps_with_fitting_gear() {
        let (mut grid, mut profile) = setup();
        profile.equipment.accessories[1] = Some(Gear::new("orvale:hearth_cloak"));
        profile.inventory.set_slot(
            7,
            Some(Stack::Material {
                key: "orvale:sap",
                count: 1,
            }),
        );
        // Moving the cloak onto a material is refused: a cloak cannot be a material.
        assert!(!apply(&mut grid, &mut profile, Slot::Gear(5), Slot::Bag(7)));
        profile.inventory.set_slot(8, None);
        assert!(apply(&mut grid, &mut profile, Slot::Gear(5), Slot::Bag(8)));
        assert_eq!(profile.equipment.accessories[1], None);
        assert_eq!(
            profile.inventory.get(8),
            Some(&Stack::Gear(Gear::new("orvale:hearth_cloak")))
        );
    }

    /// The number of `key` in the whole bag, plus what the crafting grid and gear hold (the grid only mirrors counts).
    fn total(profile: &Profile, key: &str) -> u32 {
        profile.inventory.count(key)
    }

    #[test]
    fn a_hotbar_key_is_its_own_bag_slot_so_a_stack_is_never_listed_twice() {
        let (mut grid, mut profile) = setup();
        profile.inventory.set_slot(20, Some(log(2)));
        // Dropping bag slot 20 on key 5 moves the stack into slot 5. Slot 20 is empty afterwards.
        assert!(apply(
            &mut grid,
            &mut profile,
            Slot::Bag(20),
            Slot::Hotbar(5)
        ));
        assert_eq!(profile.inventory.get(5), Some(&log(2)));
        assert_eq!(profile.inventory.get(20), None);
        assert_eq!(profile.hotbar.binding(5), Some(5));
        assert_eq!(total(&profile, "orvale:oak_log"), 2);
    }

    #[test]
    fn two_hotbar_keys_swap_their_stacks() {
        let (mut grid, mut profile) = setup();
        profile.inventory.set_slot(0, Some(log(1)));
        profile.inventory.set_slot(
            1,
            Some(Stack::Material {
                key: "orvale:sap",
                count: 2,
            }),
        );
        assert!(apply(
            &mut grid,
            &mut profile,
            Slot::Hotbar(0),
            Slot::Hotbar(1)
        ));
        assert_eq!(
            profile.inventory.get(0),
            Some(&Stack::Material {
                key: "orvale:sap",
                count: 2
            })
        );
        assert_eq!(profile.inventory.get(1), Some(&log(1)));
    }

    #[test]
    fn item_counts_are_conserved_by_pickup_grab_place_and_tap_tap() {
        let (mut grid, mut profile) = setup();
        let key = "orvale:oak_log";
        // Pickups fill the hotbar first (slots 0 to 8), then the rest of the bag.
        profile.inventory.add_material(key, 5).unwrap();
        assert_eq!(profile.inventory.get(0), Some(&log(5)));
        profile.inventory.set_slot(14, Some(log(3)));
        assert_eq!(total(&profile, key), 8);
        // Grab is not a move: the stack stays in its slot until a place is accepted.
        assert_eq!(source_stack(&grid, &profile, Slot::Bag(14)), Some(log(3)));
        assert_eq!(total(&profile, key), 8);
        // Place bag 14 on hotbar 0: the two stacks merge, once, with nothing left behind or copied.
        assert!(apply(
            &mut grid,
            &mut profile,
            Slot::Bag(14),
            Slot::Hotbar(0)
        ));
        assert_eq!(profile.inventory.get(0), Some(&log(8)));
        assert_eq!(profile.inventory.get(14), None);
        assert_eq!(total(&profile, key), 8);
        // Tap hotbar 0, tap bag 20: it moves whole.
        assert!(apply(
            &mut grid,
            &mut profile,
            Slot::Hotbar(0),
            Slot::Bag(20)
        ));
        assert_eq!(profile.inventory.get(20), Some(&log(8)));
        assert_eq!(profile.inventory.get(0), None);
        assert_eq!(total(&profile, key), 8);
        // A refused move changes nothing.
        assert!(!apply(
            &mut grid,
            &mut profile,
            Slot::Bag(20),
            Slot::Bag(20)
        ));
        assert_eq!(total(&profile, key), 8);
    }

    #[test]
    fn a_crafting_cell_takes_a_material_and_never_gear() {
        let (mut grid, mut profile) = setup();
        profile.inventory.set_slot(0, Some(log(9)));
        profile
            .inventory
            .set_slot(1, Some(Stack::Gear(Gear::new("orvale:oak_axe"))));
        assert!(apply(&mut grid, &mut profile, Slot::Bag(0), Slot::Craft(2)));
        assert_eq!(grid[2], Some(("orvale:oak_log", 1)));
        assert!(!apply(
            &mut grid,
            &mut profile,
            Slot::Bag(1),
            Slot::Craft(3)
        ));
        assert_eq!(grid[3], None);
        // The bag keeps the logs: the cell only copies the kind.
        assert_eq!(profile.inventory.get(0), Some(&log(9)));
    }
}

#[cfg(test)]
mod discard_tests {
    use super::*;
    use crate::gameplay::inventory::Stack;

    #[test]
    fn a_bag_stack_is_thrown_away_and_the_slot_empties() {
        let mut profile = Profile::default();
        profile.inventory.set_slot(
            3,
            Some(Stack::Material {
                key: "orvale:sap",
                count: 4,
            }),
        );
        assert!(discard(&mut profile, Slot::Bag(3)));
        assert!(profile.inventory.get(3).is_none());
    }

    #[test]
    fn a_hotbar_key_throws_away_the_bag_slot_it_points_at() {
        let mut profile = Profile::default();
        profile.inventory.set_slot(
            2,
            Some(Stack::Material {
                key: "orvale:sap",
                count: 4,
            }),
        );
        assert!(discard(&mut profile, Slot::Hotbar(2)));
        assert!(profile.inventory.get(2).is_none());
    }

    #[test]
    fn an_empty_slot_and_gear_and_crafting_cells_are_left_alone() {
        let mut profile = Profile::default();
        assert!(!discard(&mut profile, Slot::Bag(7)));
        assert!(!discard(&mut profile, Slot::Gear(0)));
        assert!(!discard(&mut profile, Slot::Craft(0)));
    }
}
