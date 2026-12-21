//! The rules for moving a stack between slots: the Pack's bag, the hotbar keys, the four gear slots and the 2 by 2
//! crafting grid. Pure logic, so it is tested here and drawn by the HUD (`terrane_app`), which asks it what a drop
//! may do. A drop that is refused changes nothing.
//!
//! A drop onto a bag slot merges the same material up to the stack limit, swaps different stacks, and moves into an
//! empty slot. Gear goes only into the gear slot it fits. A crafting cell is a real slot for materials: what is put in
//! it leaves the bag (or the hand) and stays there until it is taken back or crafted, so a drop can never be lost or
//! copied. A cell holds one kind, up to the stack limit, and never gear. A hotbar key points at a bag slot, so
//! dragging a hotbar cell moves the bag slot it points at.

use super::inventory::{stack_limit, Stack, STACK_LIMIT};
use super::item::Gear;
use super::profile::Profile;

/// The 2 by 2 crafting grid: each cell is a material key and how many of it, or empty.
pub type Grid = [Option<(&'static str, u32)>; 4];

/// One crafting cell: a material key and how many of it, or empty. The rules below take any run of cells, so the
/// Pack's 2 by 2 grid and the Hearthbook Workbench's 3 by 3 grid share them.
pub type Cell = Option<(&'static str, u32)>;
/// The HUD keeps every crafting cell in one row: the Pack's four first (`Slot::Craft(0)` to `Craft(3)`), then the
/// Workbench's nine (`Slot::Craft(BENCH)` on). Both are real slots: what sits in them has left the bag.
pub const PACK_CELLS: usize = 4;
/// The index of the Workbench's first cell.
pub const BENCH: usize = PACK_CELLS;
pub const BENCH_CELLS: usize = 9;
pub const CELLS: usize = PACK_CELLS + BENCH_CELLS;
/// Every crafting cell the HUD holds.
pub type AllCells = [Cell; CELLS];

/// The Pack's four cells out of the whole row.
pub fn pack_cells(all: &AllCells) -> &Grid {
    all[..PACK_CELLS].try_into().expect("four pack cells")
}

/// The Pack's four cells out of the whole row, to change.
pub fn pack_cells_mut(all: &mut AllCells) -> &mut Grid {
    (&mut all[..PACK_CELLS])
        .try_into()
        .expect("four pack cells")
}

/// A slot in the Pack, the hotbar or the crafting grid. `Bag` and `Hotbar` hold the bag index and the hotbar key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Slot {
    Bag(usize),
    Hotbar(usize),
    /// Gear: 0 to 2 are the armour pieces, 3 is the first accessory (the Pack's four gear slots).
    Gear(usize),
    /// One of the four crafting cells.
    Craft(usize),
    /// The pouch (the Talismans bag or the Companions pen, whichever `Profile::pouch` names) as one drop target: a
    /// piece dropped anywhere on it lands in its sorted place.
    Pouch,
    /// One piece in the pouch, by its sorted index.
    PouchItem(usize),
}

/// The bag index a slot holds, if it holds one: a bag slot, or the bag slot a hotbar key points at.
pub fn bag_of(slot: Slot, profile: &Profile) -> Option<usize> {
    match slot {
        Slot::Bag(a) => Some(a),
        Slot::Hotbar(k) => profile.hotbar.binding(k),
        Slot::Gear(_) | Slot::Craft(_) | Slot::Pouch | Slot::PouchItem(_) => None,
    }
}

/// The stack a slot shows, if any.
pub fn source_stack(grid: &[Cell], profile: &Profile, slot: Slot) -> Option<Stack> {
    match slot {
        Slot::Bag(_) | Slot::Hotbar(_) => bag_of(slot, profile)
            .and_then(|a| profile.inventory.get(a))
            .cloned(),
        Slot::Gear(i) => gear_slot(profile, i).clone().map(Stack::Gear),
        Slot::Craft(c) => grid[c].map(|(key, count)| Stack::Material { key, count }),
        Slot::Pouch => None,
        Slot::PouchItem(i) => profile.pouch_items().get(i).cloned().map(Stack::Gear),
    }
}

/// Whether `stack` may go in the pouch now: the pouch's kind (a talisman, or a companion), and the pouch has room.
pub fn pouch_takes(profile: &Profile, stack: &Stack) -> bool {
    matches!(stack, Stack::Gear(g) if profile.pouch_accepts(g)) && !profile.pouch_is_full()
}

/// Moves the talisman in a bag or hotbar slot into the pouch, where it lands in its sorted place. Returns the index
/// it landed at, or None (and changes nothing) when the slot holds no talisman or the pouch is full.
pub fn to_pouch(profile: &mut Profile, from: Slot) -> Option<usize> {
    let a = bag_of(from, profile)?;
    let stack = profile.inventory.get(a)?.clone();
    if !pouch_takes(profile, &stack) {
        return None;
    }
    let Stack::Gear(gear) = stack else {
        return None;
    };
    let at = profile.pouch_insert(gear).ok()?;
    profile.inventory.set_slot(a, None);
    Some(at)
}

/// Moves the talisman at pouch index `i` into the first free bag slot, and returns that slot. None, and nothing
/// changes, when the bag is full or there is no talisman there.
pub fn from_pouch(profile: &mut Profile, i: usize) -> Option<usize> {
    if i >= profile.pouch_len() || profile.inventory.free_slots() == 0 {
        return None;
    }
    let gear = profile.pouch_take(i)?;
    profile.inventory.add_gear(gear).ok()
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
        Some(Layer::Tool(_))
        | Some(Layer::Break(_))
        | Some(Layer::Talisman)
        | Some(Layer::Companion)
        | Some(Layer::Book)
        | Some(Layer::Bow)
        | None => false,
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

/// How many items a stack holds: a material's count, and 1 for a piece of gear.
fn items(stack: &Stack) -> u32 {
    match stack {
        Stack::Material { count, .. } => *count,
        Stack::Gear(_) => 1,
    }
}

/// Splits what a click places: one item, or the whole stack. The second part is what stays in the hand.
fn split(held: Stack, one: bool) -> (Stack, Option<Stack>) {
    match held {
        Stack::Material { key, count } if one && count > 1 => (
            Stack::Material { key, count: 1 },
            Some(Stack::Material {
                key,
                count: count - 1,
            }),
        ),
        whole => (whole, None),
    }
}

/// Click pickup. Takes the whole stack from `from`, or one item when `one` is set, and returns it for the hand.
/// Nothing is taken from an empty slot. The slot keeps the rest. A crafting cell gives its material back like a bag slot.
pub fn pick(grid: &mut [Cell], profile: &mut Profile, from: Slot, one: bool) -> Option<Stack> {
    match from {
        Slot::Craft(c) => {
            let (key, count) = grid[c]?;
            let take = if one { 1 } else { count };
            grid[c] = (count > take).then_some((key, count - take));
            Some(Stack::Material { key, count: take })
        }
        Slot::Gear(i) => gear_slot_mut(profile, i).take().map(Stack::Gear),
        Slot::Pouch => None,
        Slot::PouchItem(i) => profile.pouch_take(i).map(Stack::Gear),
        Slot::Bag(_) | Slot::Hotbar(_) => {
            let a = bag_of(from, profile)?;
            if one {
                profile.inventory.take_one(a)
            } else {
                let whole = profile.inventory.get(a).cloned()?;
                profile.inventory.set_slot(a, None);
                Some(whole)
            }
        }
    }
}

/// Click placement: puts the held stack on `to`, all of it or one item when `one` is set, and updates `hand` to what
/// is still held. Returns false, and changes nothing, when the click is refused.
///
/// A placed item merges into the same material up to the stack limit. A whole stack swaps with a different item.
/// One item never swaps with a different item (the held stack stays as it was). Gear goes only into the gear slot it
/// fits, and the piece it replaces comes into the hand. A crafting cell takes the kind of a material, and the hand
/// keeps it.
pub fn place_held(
    grid: &mut [Cell],
    profile: &mut Profile,
    hand: &mut Option<Stack>,
    to: Slot,
    one: bool,
) -> bool {
    let Some(held) = hand.clone() else {
        return false;
    };
    let held_items = items(&held);
    let (piece, rest) = split(held.clone(), one);
    let new_hand: Option<Option<Stack>> = match (to, piece) {
        (Slot::Craft(c), piece @ Stack::Material { .. }) => {
            let cell = cell_stack(grid[c]);
            let one_of_many = one && held_items > 1;
            match merge_or_swap(cell, piece) {
                // A single item never swaps with a different kind: the cell and the hand stay as they were.
                Some((_, Some(Stack::Material { .. })))
                    if one_of_many && is_swap(grid[c], &held) =>
                {
                    None
                }
                Some((new_cell, left)) => {
                    grid[c] = to_cell(new_cell);
                    // What the cell gave back or could not take returns to the hand, with the rest of the held stack.
                    Some(join(rest, left))
                }
                None => None,
            }
        }
        (Slot::Gear(i), Stack::Gear(gear)) if gear_fits(i, &gear) => {
            let displaced = gear_slot_mut(profile, i).replace(gear);
            Some(displaced.map(Stack::Gear))
        }
        (Slot::Bag(_) | Slot::Hotbar(_), piece) => {
            bag_of(to, profile).and_then(|b| put_in_bag(profile, b, piece, rest, one, held_items))
        }
        // A held piece of the pouch's kind goes in, in its sorted place, whichever piece the click was on.
        (Slot::Pouch | Slot::PouchItem(_), Stack::Gear(gear))
            if pouch_takes(profile, &Stack::Gear(gear.clone())) =>
        {
            profile.pouch_insert(gear).ok().map(|_| rest)
        }
        _ => None,
    };
    match new_hand {
        Some(next) => {
            *hand = next;
            true
        }
        None => false,
    }
}

/// The bag half of `place_held`: `piece` goes to bag slot `b`. Returns what the hand holds afterwards, or None
/// when the bag slot refuses the piece.
fn put_in_bag(
    profile: &mut Profile,
    b: usize,
    piece: Stack,
    rest: Option<Stack>,
    one: bool,
    held_items: u32,
) -> Option<Option<Stack>> {
    match profile.inventory.get(b).cloned() {
        None => {
            profile.inventory.set_slot(b, Some(piece));
            Some(rest)
        }
        Some(Stack::Material { key: tk, count: tc }) => match piece {
            Stack::Material { key: sk, count: sc } if sk == tk => {
                let moved = stack_limit(tk).saturating_sub(tc).min(sc);
                if moved == 0 {
                    return None;
                }
                profile.inventory.set_slot(
                    b,
                    Some(Stack::Material {
                        key: tk,
                        count: tc + moved,
                    }),
                );
                // What did not fit stays in the hand, with the rest of the held stack.
                let left = sc - moved;
                let kept = match rest {
                    Some(Stack::Material { count, .. }) => count + left,
                    _ => left,
                };
                Some((kept > 0).then_some(Stack::Material {
                    key: sk,
                    count: kept,
                }))
            }
            other => {
                if one && held_items > 1 {
                    return None;
                }
                profile.inventory.set_slot(b, Some(other));
                Some(Some(Stack::Material { key: tk, count: tc }))
            }
        },
        Some(gear @ Stack::Gear(_)) => {
            if one && held_items > 1 {
                return None;
            }
            profile.inventory.set_slot(b, Some(piece));
            Some(Some(gear))
        }
    }
}

/// Puts a stack that is still in the hand back into the bag, when the Pack closes. Merges first, then takes the first
/// free slot. Gives the stack back when the bag has no room, so the caller can keep holding it.
pub fn stow(profile: &mut Profile, held: Stack) -> Result<(), Stack> {
    profile.inventory.add_stack(held.clone()).map_err(|_| held)
}

/// Makes the change a drop asks for. Returns false, and changes nothing, when the stack cannot go there.
pub fn apply(grid: &mut [Cell], profile: &mut Profile, from: Slot, to: Slot) -> bool {
    if from == to {
        return false;
    }
    let Some(stack) = source_stack(grid, profile, from) else {
        return false;
    };
    if let (Slot::Craft(s), Slot::Bag(_) | Slot::Hotbar(_)) = (from, to) {
        return cell_to_bag(grid, profile, s, to, stack);
    }
    // Into the pouch: from the bag or the hotbar only. Inside the pouch nothing moves, since it keeps its own order.
    if matches!(to, Slot::Pouch | Slot::PouchItem(_)) {
        return matches!(from, Slot::Bag(_) | Slot::Hotbar(_)) && to_pouch(profile, from).is_some();
    }
    // Out of the pouch: onto an empty bag slot, or a swap with a piece of the pouch's kind there.
    if let Slot::PouchItem(i) = from {
        let Some(b) = bag_of(to, profile) else {
            return false;
        };
        return match profile.inventory.get(b).cloned() {
            None => {
                let Some(gear) = profile.pouch_take(i) else {
                    return false;
                };
                profile.inventory.set_slot(b, Some(Stack::Gear(gear)));
                true
            }
            Some(Stack::Gear(other)) if profile.pouch_accepts(&other) => {
                let Some(gear) = profile.pouch_take(i) else {
                    return false;
                };
                profile.pouch_restore(other);
                profile.inventory.set_slot(b, Some(Stack::Gear(gear)));
                true
            }
            Some(_) => false,
        };
    }
    match to {
        Slot::Craft(c) => {
            if !matches!(stack, Stack::Material { .. }) {
                return false;
            }
            match from {
                Slot::Craft(s) => {
                    let Some((new_cell, left)) = merge_or_swap(cell_stack(grid[c]), stack) else {
                        return false;
                    };
                    grid[c] = to_cell(new_cell);
                    grid[s] = left.and_then(|l| to_cell(Some(l)));
                    true
                }
                Slot::Bag(_) | Slot::Hotbar(_) => {
                    let Some(a) = bag_of(from, profile) else {
                        return false;
                    };
                    let Some((new_cell, left)) = merge_or_swap(cell_stack(grid[c]), stack) else {
                        return false;
                    };
                    grid[c] = to_cell(new_cell);
                    profile.inventory.set_slot(a, left);
                    true
                }
                Slot::Gear(_) | Slot::Pouch | Slot::PouchItem(_) => false,
            }
        }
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
        Slot::Pouch | Slot::PouchItem(_) => false,
    }
}

/// A drop onto bag slot `b`: a move into an empty slot, a merge of the same material up to the stack limit, or a
/// swap. Gear that comes off a gear slot swaps only with gear that fits that slot.
fn to_bag(profile: &mut Profile, from: Slot, b: usize, stack: Stack) -> bool {
    let target = profile.inventory.get(b).cloned();
    match from {
        // Craft cells are handled in `apply_from_cell`, which needs the grid; the pouch in `apply`.
        Slot::Craft(_) | Slot::Pouch | Slot::PouchItem(_) => false,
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
                            let moved = stack_limit(tk).saturating_sub(tc).min(sc);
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

/// A cell's content as a stack.
fn cell_stack(cell: Option<(&'static str, u32)>) -> Option<Stack> {
    cell.map(|(key, count)| Stack::Material { key, count })
}

/// A stack as a cell's content. Only a material fits, and an empty count is an empty cell.
fn to_cell(stack: Option<Stack>) -> Option<(&'static str, u32)> {
    match stack {
        Some(Stack::Material { key, count }) if count > 0 => Some((key, count)),
        _ => None,
    }
}

/// Puts `moving` onto a slot that holds `target`: into an empty slot, merged into the same material up to the stack
/// limit, or swapped with a different stack. Returns what the slot holds afterwards and what is left over for the
/// place `moving` came from (the remainder of a merge, or the swapped-out stack). `None` when a full stack of the
/// same material leaves no room.
fn merge_or_swap(target: Option<Stack>, moving: Stack) -> Option<(Option<Stack>, Option<Stack>)> {
    match (target, moving) {
        (None, moving) => Some((Some(moving), None)),
        (Some(Stack::Material { key: tk, count: tc }), Stack::Material { key: mk, count: mc })
            if tk == mk =>
        {
            let moved = stack_limit(tk).saturating_sub(tc).min(mc);
            if moved == 0 {
                return None;
            }
            let left = mc - moved;
            Some((
                Some(Stack::Material {
                    key: tk,
                    count: tc + moved,
                }),
                (left > 0).then_some(Stack::Material {
                    key: mk,
                    count: left,
                }),
            ))
        }
        (Some(other), moving) => Some((Some(moving), Some(other))),
    }
}

/// Whether putting `held` on a cell holding `cell` would swap (a different kind) and not merge or fill.
fn is_swap(cell: Option<(&'static str, u32)>, held: &Stack) -> bool {
    match (cell, held) {
        (Some((ck, _)), Stack::Material { key, .. }) => ck != *key,
        _ => false,
    }
}

/// The hand after a placement: the rest of the held stack, plus anything the slot gave back, merged when it is the
/// same material.
fn join(rest: Option<Stack>, left: Option<Stack>) -> Option<Stack> {
    match (rest, left) {
        (None, x) | (x, None) => x,
        (
            Some(Stack::Material { key: a, count: ac }),
            Some(Stack::Material { key: b, count: bc }),
        ) if a == b => Some(Stack::Material {
            key: a,
            count: ac + bc,
        }),
        // A different kind cannot join the rest: the swap is only taken for a whole stack, where there is no rest.
        (Some(r), Some(_)) => Some(r),
    }
}

/// A crafting cell's stack dropped on a bag or hotbar slot: moved, merged or swapped. Gear in the target refuses it,
/// because a cell holds only materials.
fn cell_to_bag(grid: &mut [Cell], profile: &mut Profile, s: usize, to: Slot, stack: Stack) -> bool {
    let Some(b) = bag_of(to, profile) else {
        return false;
    };
    let target = profile.inventory.get(b).cloned();
    if matches!(target, Some(Stack::Gear(_))) {
        return false;
    }
    let Some((new_bag, left)) = merge_or_swap(target, stack) else {
        return false;
    };
    profile.inventory.set_slot(b, new_bag);
    grid[s] = to_cell(left);
    true
}

/// Where a shift-click sends a stack, Minecraft's way: a bag stack moves between the hotbar and the storage rows
/// (armour goes on instead), a stack in a crafting cell or a gear slot goes back to the bag. The grid is never a
/// target of a shift-click. Returns true when something moved.
pub fn shift_move(grid: &mut [Cell], profile: &mut Profile, from: Slot) -> bool {
    let Some(stack) = source_stack(grid, profile, from) else {
        return false;
    };
    match from {
        Slot::Craft(c) => {
            let before = stack.clone();
            match profile.inventory.add_stack(before) {
                Ok(()) => {
                    grid[c] = None;
                    true
                }
                Err(_) => false,
            }
        }
        Slot::Gear(i) => {
            // Off the gear slot into the first free bag slot.
            if profile.inventory.free_slots() == 0 {
                return false;
            }
            if let Stack::Gear(g) = stack {
                gear_slot_mut(profile, i).take();
                let _ = profile.inventory.add_gear(g);
                true
            } else {
                false
            }
        }
        Slot::Bag(_) | Slot::Hotbar(_) => {
            let Some(a) = bag_of(from, profile) else {
                return false;
            };
            // The slots a stack may move to: the hotbar's own bag slots when it is in storage, else storage.
            let hot: Vec<usize> = (0..super::inventory::HOTBAR_SIZE)
                .filter_map(|k| profile.hotbar.binding(k))
                .collect();
            let n = profile.inventory.slots().len();
            let from_hotbar = hot.contains(&a);
            let targets: Vec<usize> = (0..n)
                .filter(|i| hot.contains(i) != from_hotbar && *i != a)
                .collect();
            move_into(profile, a, stack, &targets)
        }
        Slot::PouchItem(i) => from_pouch(profile, i).is_some(),
        Slot::Pouch => false,
    }
}

/// Moves the stack in bag slot `a` into the first of `targets` that merges with it, then the first empty one.
/// Whatever does not fit stays in `a`. Returns true when anything moved.
fn move_into(profile: &mut Profile, a: usize, stack: Stack, targets: &[usize]) -> bool {
    let (key, mut left) = match &stack {
        Stack::Material { key, count } => (Some(*key), *count),
        Stack::Gear(_) => (None, 1),
    };
    if let Some(key) = key {
        for &t in targets {
            if left == 0 {
                break;
            }
            if let Some(Stack::Material { key: tk, count: tc }) = profile.inventory.get(t).cloned()
            {
                if tk == key && tc < stack_limit(key) {
                    let moved = (stack_limit(key) - tc).min(left);
                    profile.inventory.set_slot(
                        t,
                        Some(Stack::Material {
                            key,
                            count: tc + moved,
                        }),
                    );
                    left -= moved;
                }
            }
        }
    }
    if left > 0 {
        if let Some(&t) = targets
            .iter()
            .find(|&&t| profile.inventory.get(t).is_none())
        {
            let rest = match key {
                Some(key) => Stack::Material { key, count: left },
                None => stack.clone(),
            };
            profile.inventory.set_slot(t, Some(rest));
            left = 0;
        }
    }
    let total = match &stack {
        Stack::Material { count, .. } => *count,
        Stack::Gear(_) => 1,
    };
    if left == total {
        return false;
    }
    profile.inventory.set_slot(
        a,
        match key {
            Some(key) if left > 0 => Some(Stack::Material { key, count: left }),
            _ => None,
        },
    );
    true
}

/// Puts every crafting cell's stack back in the bag when the Pack closes. A cell the bag has no room for keeps its
/// stack. Returns true when every cell is empty afterwards.
pub fn return_grid(grid: &mut [Cell], profile: &mut Profile) -> bool {
    for cell in grid.iter_mut() {
        if let Some((key, count)) = *cell {
            if profile.inventory.add_material(key, count).is_ok() {
                *cell = None;
            }
        }
    }
    grid.iter().all(Option::is_none)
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
    fn a_crafting_cell_takes_a_whole_material_stack_and_never_gear() {
        let (mut grid, mut profile) = setup();
        profile.inventory.set_slot(0, Some(log(9)));
        profile
            .inventory
            .set_slot(1, Some(Stack::Gear(Gear::new("orvale:oak_axe"))));
        assert!(apply(&mut grid, &mut profile, Slot::Bag(0), Slot::Craft(2)));
        assert_eq!(
            grid[2],
            Some(("orvale:oak_log", 9)),
            "the whole stack moves into the cell"
        );
        assert!(!apply(
            &mut grid,
            &mut profile,
            Slot::Bag(1),
            Slot::Craft(3)
        ));
        assert_eq!(grid[3], None);
        // The logs left the bag: the cell holds them for real.
        assert_eq!(profile.inventory.get(0), None);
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

#[cfg(test)]
mod hand_tests {
    use super::*;
    use crate::gameplay::inventory::Stack;

    fn log(count: u32) -> Stack {
        Stack::Material {
            key: "orvale:oak_log",
            count,
        }
    }

    fn sap(count: u32) -> Stack {
        Stack::Material {
            key: "orvale:sap",
            count,
        }
    }

    fn setup() -> ([Option<(&'static str, u32)>; 4], Profile) {
        ([None; 4], Profile::default())
    }

    #[test]
    fn a_whole_pickup_empties_the_slot() {
        let (mut grid, mut profile) = setup();
        profile.inventory.set_slot(20, Some(log(12)));
        assert_eq!(
            pick(&mut grid, &mut profile, Slot::Bag(20), false),
            Some(log(12))
        );
        assert_eq!(profile.inventory.get(20), None);
    }

    #[test]
    fn a_one_pickup_leaves_the_rest_in_the_slot() {
        let (mut grid, mut profile) = setup();
        profile.inventory.set_slot(20, Some(log(12)));
        assert_eq!(
            pick(&mut grid, &mut profile, Slot::Bag(20), true),
            Some(log(1))
        );
        assert_eq!(profile.inventory.get(20), Some(&log(11)));
        // A single item leaves the slot empty.
        profile.inventory.set_slot(21, Some(log(1)));
        assert_eq!(
            pick(&mut grid, &mut profile, Slot::Bag(21), true),
            Some(log(1))
        );
        assert_eq!(profile.inventory.get(21), None);
    }

    #[test]
    fn nothing_is_picked_from_an_empty_slot_or_an_empty_cell() {
        let (mut grid, mut profile) = setup();
        assert_eq!(pick(&mut grid, &mut profile, Slot::Bag(3), false), None);
        assert_eq!(pick(&mut grid, &mut profile, Slot::Craft(0), true), None);
        assert_eq!(pick(&mut grid, &mut profile, Slot::Craft(0), false), None);
    }

    #[test]
    fn one_placed_into_an_empty_slot_keeps_the_rest_in_hand() {
        let (mut grid, mut profile) = setup();
        let mut hand = Some(log(5));
        assert!(place_held(
            &mut grid,
            &mut profile,
            &mut hand,
            Slot::Bag(20),
            true
        ));
        assert_eq!(profile.inventory.get(20), Some(&log(1)));
        assert_eq!(hand, Some(log(4)));
    }

    #[test]
    fn one_placed_onto_the_same_material_merges_one_and_the_hand_drops_by_one() {
        let (mut grid, mut profile) = setup();
        profile.inventory.set_slot(20, Some(log(3)));
        let mut hand = Some(log(2));
        assert!(place_held(
            &mut grid,
            &mut profile,
            &mut hand,
            Slot::Bag(20),
            true
        ));
        assert_eq!(profile.inventory.get(20), Some(&log(4)));
        assert_eq!(hand, Some(log(1)));
        assert!(place_held(
            &mut grid,
            &mut profile,
            &mut hand,
            Slot::Bag(20),
            true
        ));
        assert_eq!(profile.inventory.get(20), Some(&log(5)));
        assert_eq!(hand, None);
    }

    #[test]
    fn one_onto_a_different_item_is_refused_and_the_hand_is_unchanged() {
        let (mut grid, mut profile) = setup();
        profile.inventory.set_slot(20, Some(sap(2)));
        let mut hand = Some(log(3));
        assert!(!place_held(
            &mut grid,
            &mut profile,
            &mut hand,
            Slot::Bag(20),
            true
        ));
        assert_eq!(profile.inventory.get(20), Some(&sap(2)));
        assert_eq!(hand, Some(log(3)));
    }

    #[test]
    fn a_whole_stack_swaps_with_a_different_item() {
        let (mut grid, mut profile) = setup();
        profile.inventory.set_slot(20, Some(sap(2)));
        let mut hand = Some(log(3));
        assert!(place_held(
            &mut grid,
            &mut profile,
            &mut hand,
            Slot::Bag(20),
            false
        ));
        assert_eq!(profile.inventory.get(20), Some(&log(3)));
        assert_eq!(hand, Some(sap(2)));
    }

    #[test]
    fn a_whole_stack_merges_up_to_the_cap_and_keeps_the_rest_in_hand() {
        let (mut grid, mut profile) = setup();
        profile.inventory.set_slot(20, Some(log(90)));
        let mut hand = Some(log(40));
        assert!(place_held(
            &mut grid,
            &mut profile,
            &mut hand,
            Slot::Bag(20),
            false
        ));
        assert_eq!(profile.inventory.get(20), Some(&log(STACK_LIMIT)));
        assert_eq!(hand, Some(log(31)));
    }

    #[test]
    fn one_onto_a_full_stack_is_refused() {
        let (mut grid, mut profile) = setup();
        profile.inventory.set_slot(20, Some(log(STACK_LIMIT)));
        let mut hand = Some(log(4));
        assert!(!place_held(
            &mut grid,
            &mut profile,
            &mut hand,
            Slot::Bag(20),
            true
        ));
        assert_eq!(hand, Some(log(4)));
    }

    #[test]
    fn gear_in_hand_goes_only_into_the_slot_it_fits_and_swaps_its_piece_back() {
        let (mut grid, mut profile) = setup();
        let cloak = Gear::new("orvale:hearth_cloak");
        profile.equipment.accessories[1] = Some(Gear::new("orvale:hearth_cloak"));
        let mut hand = Some(Stack::Gear(cloak.clone()));
        // A cloak does not fit the first armour slot: refused.
        assert!(!place_held(
            &mut grid,
            &mut profile,
            &mut hand,
            Slot::Gear(0),
            false
        ));
        assert_eq!(hand, Some(Stack::Gear(cloak.clone())));
        // Into its own slot it goes, and the piece already worn comes into the hand.
        assert!(place_held(
            &mut grid,
            &mut profile,
            &mut hand,
            Slot::Gear(5),
            false
        ));
        assert_eq!(profile.equipment.accessories[1], Some(cloak));
        assert_eq!(hand, Some(Stack::Gear(Gear::new("orvale:hearth_cloak"))));
    }

    #[test]
    fn a_right_click_puts_one_item_in_a_crafting_cell() {
        let (mut grid, mut profile) = setup();
        let mut hand = Some(log(9));
        assert!(place_held(
            &mut grid,
            &mut profile,
            &mut hand,
            Slot::Craft(2),
            true
        ));
        assert_eq!(grid[2], Some(("orvale:oak_log", 1)));
        assert_eq!(
            hand,
            Some(log(8)),
            "a right click puts one in and the hand keeps the rest"
        );
        let mut gear_hand = Some(Stack::Gear(Gear::new("orvale:oak_axe")));
        assert!(!place_held(
            &mut grid,
            &mut profile,
            &mut gear_hand,
            Slot::Craft(3),
            true
        ));
        assert_eq!(grid[3], None);
    }

    #[test]
    fn an_empty_hand_places_nothing() {
        let (mut grid, mut profile) = setup();
        let mut hand = None;
        assert!(!place_held(
            &mut grid,
            &mut profile,
            &mut hand,
            Slot::Bag(4),
            false
        ));
    }

    #[test]
    fn stowing_puts_the_held_stack_back_or_gives_it_back_when_the_bag_is_full() {
        let (_, mut profile) = setup();
        assert!(stow(&mut profile, log(6)).is_ok());
        assert_eq!(profile.inventory.count("orvale:oak_log"), 6);
        for i in 0..profile.inventory.slots().len() {
            profile.inventory.set_slot(i, Some(sap(1)));
        }
        assert_eq!(stow(&mut profile, log(2)), Err(log(2)));
    }

    /// Picks and places never create or lose an item: the bag plus the hand keep the same count of logs.
    #[test]
    fn items_are_conserved_across_picks_and_places() {
        let (mut grid, mut profile) = setup();
        profile.inventory.set_slot(0, Some(log(7)));
        profile.inventory.set_slot(10, Some(log(3)));
        profile.inventory.set_slot(11, Some(sap(4)));
        let logs = |p: &Profile, hand: &Option<Stack>| {
            let held = match hand {
                Some(Stack::Material { key, count }) if *key == "orvale:oak_log" => *count,
                _ => 0,
            };
            p.inventory.count("orvale:oak_log") + held
        };
        assert_eq!(logs(&profile, &None), 10);
        // Right-click style: one log comes off bag 0 and is placed on the log stack at 10.
        let mut hand = pick(&mut grid, &mut profile, Slot::Bag(0), true);
        assert_eq!(logs(&profile, &hand), 10);
        assert!(place_held(
            &mut grid,
            &mut profile,
            &mut hand,
            Slot::Bag(10),
            true
        ));
        assert_eq!(profile.inventory.get(10), Some(&log(4)));
        assert_eq!(logs(&profile, &hand), 10);
        // Left-click style: the rest of bag 0 is picked whole, then placed on the sap: a swap, nothing lost.
        let mut more = pick(&mut grid, &mut profile, Slot::Bag(0), false);
        assert_eq!(more, Some(log(6)));
        assert!(place_held(
            &mut grid,
            &mut profile,
            &mut more,
            Slot::Bag(11),
            false
        ));
        assert_eq!(more, Some(sap(4)));
        assert_eq!(profile.inventory.get(11), Some(&log(6)));
        assert_eq!(logs(&profile, &more), 10);
    }
}

#[cfg(test)]
mod grid_tests {
    use super::*;
    use crate::gameplay::inventory::HOTBAR_SIZE;

    const LOG: &str = "orvale:oak_log";
    const SAP: &str = "orvale:sap";

    fn mat(key: &'static str, count: u32) -> Stack {
        Stack::Material { key, count }
    }

    fn setup() -> (Grid, Profile) {
        let mut profile = Profile::new();
        for key in 0..HOTBAR_SIZE {
            profile.hotbar.bind(key, key);
        }
        ([None; 4], profile)
    }

    /// Every item of `key` anywhere: bag, grid and hand.
    fn total(grid: &[Cell], profile: &Profile, hand: &Option<Stack>, key: &str) -> u32 {
        let cells: u32 = grid
            .iter()
            .flatten()
            .filter(|(k, _)| *k == key)
            .map(|(_, n)| *n)
            .sum();
        let held = match hand {
            Some(Stack::Material { key: k, count }) if *k == key => *count,
            _ => 0,
        };
        profile.inventory.count(key) + cells + held
    }

    #[test]
    fn a_held_stack_dropped_in_a_cell_stays_there() {
        let (mut grid, mut profile) = setup();
        profile.inventory.set_slot(20, Some(mat(LOG, 6)));
        let mut hand = pick(&mut grid, &mut profile, Slot::Bag(20), false);
        assert!(place_held(
            &mut grid,
            &mut profile,
            &mut hand,
            Slot::Craft(1),
            false
        ));
        assert_eq!(hand, None, "the hand is empty once the cell takes it");
        assert_eq!(grid[1], Some((LOG, 6)));
        // Nothing came back to a random bag slot.
        assert_eq!(profile.inventory.count(LOG), 0);
        assert!(profile.inventory.slots().iter().all(Option::is_none));
    }

    #[test]
    fn a_drag_into_a_cell_moves_the_stack_out_of_the_bag() {
        let (mut grid, mut profile) = setup();
        profile.inventory.set_slot(12, Some(mat(LOG, 4)));
        assert!(apply(
            &mut grid,
            &mut profile,
            Slot::Bag(12),
            Slot::Craft(0)
        ));
        assert_eq!(grid[0], Some((LOG, 4)));
        assert_eq!(profile.inventory.get(12), None);
    }

    #[test]
    fn a_drag_from_the_hotbar_into_a_cell_empties_the_bound_bag_slot() {
        let (mut grid, mut profile) = setup();
        profile.inventory.set_slot(3, Some(mat(SAP, 2)));
        assert!(apply(
            &mut grid,
            &mut profile,
            Slot::Hotbar(3),
            Slot::Craft(3)
        ));
        assert_eq!(grid[3], Some((SAP, 2)));
        assert_eq!(profile.inventory.get(3), None);
    }

    #[test]
    fn dropping_more_of_the_same_kind_merges_and_keeps_the_overflow() {
        let (mut grid, mut profile) = setup();
        grid[0] = Some((LOG, 95));
        profile.inventory.set_slot(12, Some(mat(LOG, 10)));
        assert!(apply(
            &mut grid,
            &mut profile,
            Slot::Bag(12),
            Slot::Craft(0)
        ));
        assert_eq!(grid[0], Some((LOG, STACK_LIMIT)));
        assert_eq!(profile.inventory.get(12), Some(&mat(LOG, 6)));
    }

    #[test]
    fn a_full_cell_refuses_more_and_nothing_moves() {
        let (mut grid, mut profile) = setup();
        grid[0] = Some((LOG, STACK_LIMIT));
        profile.inventory.set_slot(12, Some(mat(LOG, 3)));
        assert!(!apply(
            &mut grid,
            &mut profile,
            Slot::Bag(12),
            Slot::Craft(0)
        ));
        assert_eq!(grid[0], Some((LOG, STACK_LIMIT)));
        assert_eq!(profile.inventory.get(12), Some(&mat(LOG, 3)));
    }

    #[test]
    fn a_different_kind_swaps_with_the_cell_and_loses_nothing() {
        let (mut grid, mut profile) = setup();
        grid[2] = Some((SAP, 5));
        profile.inventory.set_slot(12, Some(mat(LOG, 4)));
        assert!(apply(
            &mut grid,
            &mut profile,
            Slot::Bag(12),
            Slot::Craft(2)
        ));
        assert_eq!(grid[2], Some((LOG, 4)));
        assert_eq!(profile.inventory.get(12), Some(&mat(SAP, 5)));
    }

    #[test]
    fn a_cell_dragged_to_an_empty_bag_slot_moves_back() {
        let (mut grid, mut profile) = setup();
        grid[1] = Some((LOG, 7));
        assert!(apply(
            &mut grid,
            &mut profile,
            Slot::Craft(1),
            Slot::Bag(30)
        ));
        assert_eq!(grid[1], None);
        assert_eq!(profile.inventory.get(30), Some(&mat(LOG, 7)));
    }

    #[test]
    fn a_cell_dragged_onto_gear_in_the_bag_is_refused() {
        let (mut grid, mut profile) = setup();
        grid[1] = Some((LOG, 7));
        profile
            .inventory
            .set_slot(30, Some(Stack::Gear(Gear::new("orvale:oak_axe"))));
        assert!(!apply(
            &mut grid,
            &mut profile,
            Slot::Craft(1),
            Slot::Bag(30)
        ));
        assert_eq!(grid[1], Some((LOG, 7)));
    }

    #[test]
    fn two_cells_merge_and_swap() {
        let (mut grid, mut profile) = setup();
        grid[0] = Some((LOG, 3));
        grid[1] = Some((LOG, 4));
        grid[2] = Some((SAP, 1));
        assert!(apply(
            &mut grid,
            &mut profile,
            Slot::Craft(0),
            Slot::Craft(1)
        ));
        assert_eq!((grid[0], grid[1]), (None, Some((LOG, 7))));
        assert!(apply(
            &mut grid,
            &mut profile,
            Slot::Craft(1),
            Slot::Craft(2)
        ));
        assert_eq!((grid[1], grid[2]), (Some((SAP, 1)), Some((LOG, 7))));
    }

    #[test]
    fn a_click_pickup_from_a_cell_takes_all_or_one() {
        let (mut grid, mut profile) = setup();
        grid[0] = Some((LOG, 5));
        assert_eq!(
            pick(&mut grid, &mut profile, Slot::Craft(0), true),
            Some(mat(LOG, 1))
        );
        assert_eq!(grid[0], Some((LOG, 4)));
        assert_eq!(
            pick(&mut grid, &mut profile, Slot::Craft(0), false),
            Some(mat(LOG, 4))
        );
        assert_eq!(grid[0], None);
    }

    #[test]
    fn right_clicks_add_one_at_a_time_and_a_different_kind_is_refused() {
        let (mut grid, mut profile) = setup();
        let mut hand = Some(mat(LOG, 3));
        for expect in [1, 2, 3] {
            assert!(place_held(
                &mut grid,
                &mut profile,
                &mut hand,
                Slot::Craft(0),
                true
            ));
            assert_eq!(grid[0], Some((LOG, expect)));
        }
        assert_eq!(hand, None);
        let mut sap = Some(mat(SAP, 4));
        assert!(!place_held(
            &mut grid,
            &mut profile,
            &mut sap,
            Slot::Craft(0),
            true
        ));
        assert_eq!(grid[0], Some((LOG, 3)));
        assert_eq!(sap, Some(mat(SAP, 4)));
    }

    #[test]
    fn a_whole_stack_onto_a_different_cell_swaps_into_the_hand() {
        let (mut grid, mut profile) = setup();
        grid[0] = Some((LOG, 3));
        let mut hand = Some(mat(SAP, 4));
        assert!(place_held(
            &mut grid,
            &mut profile,
            &mut hand,
            Slot::Craft(0),
            false
        ));
        assert_eq!(grid[0], Some((SAP, 4)));
        assert_eq!(hand, Some(mat(LOG, 3)));
    }

    #[test]
    fn a_bag_stack_never_changes_the_total_through_any_grid_move() {
        let (mut grid, mut profile) = setup();
        profile.inventory.set_slot(12, Some(mat(LOG, 60)));
        profile.inventory.set_slot(13, Some(mat(LOG, 50)));
        profile.inventory.set_slot(14, Some(mat(SAP, 9)));
        let none: Option<Stack> = None;
        let start = total(&grid, &profile, &none, LOG);
        let moves = [
            (Slot::Bag(12), Slot::Craft(0)),
            (Slot::Bag(13), Slot::Craft(0)),
            (Slot::Bag(14), Slot::Craft(0)),
            (Slot::Craft(0), Slot::Craft(3)),
            (Slot::Craft(3), Slot::Bag(12)),
            (Slot::Craft(0), Slot::Hotbar(2)),
        ];
        for (from, to) in moves {
            apply(&mut grid, &mut profile, from, to);
            assert_eq!(
                total(&grid, &profile, &none, LOG),
                start,
                "{from:?} to {to:?}"
            );
            assert_eq!(total(&grid, &profile, &none, SAP), 9);
        }
    }

    #[test]
    fn shift_click_sends_a_storage_stack_to_the_hotbar_and_back() {
        let (mut grid, mut profile) = setup();
        profile.inventory.set_slot(20, Some(mat(LOG, 5)));
        assert!(shift_move(&mut grid, &mut profile, Slot::Bag(20)));
        assert_eq!(profile.inventory.get(20), None);
        assert_eq!(
            profile.inventory.get(0),
            Some(&mat(LOG, 5)),
            "the first free hotbar key"
        );
        assert!(shift_move(&mut grid, &mut profile, Slot::Hotbar(0)));
        assert_eq!(profile.inventory.get(0), None);
        assert_eq!(
            profile.inventory.get(9),
            Some(&mat(LOG, 5)),
            "the first free storage slot"
        );
        assert!(
            grid.iter().all(Option::is_none),
            "shift-click never fills the crafting grid"
        );
    }

    #[test]
    fn shift_click_merges_into_a_matching_stack_first() {
        let (mut grid, mut profile) = setup();
        profile.inventory.set_slot(4, Some(mat(LOG, 97)));
        profile.inventory.set_slot(20, Some(mat(LOG, 5)));
        assert!(shift_move(&mut grid, &mut profile, Slot::Bag(20)));
        assert_eq!(profile.inventory.get(4), Some(&mat(LOG, STACK_LIMIT)));
        assert_eq!(
            profile.inventory.get(0),
            Some(&mat(LOG, 3)),
            "the overflow takes a free slot"
        );
        assert_eq!(profile.inventory.count(LOG), 102);
    }

    #[test]
    fn shift_click_with_no_room_moves_nothing() {
        let (mut grid, mut profile) = setup();
        for i in 0..HOTBAR_SIZE {
            profile.inventory.set_slot(i, Some(mat(SAP, 1)));
        }
        profile.inventory.set_slot(20, Some(mat(LOG, 5)));
        assert!(!shift_move(&mut grid, &mut profile, Slot::Bag(20)));
        assert_eq!(profile.inventory.get(20), Some(&mat(LOG, 5)));
    }

    #[test]
    fn shift_click_on_a_cell_returns_it_to_the_bag() {
        let (mut grid, mut profile) = setup();
        grid[2] = Some((LOG, 8));
        assert!(shift_move(&mut grid, &mut profile, Slot::Craft(2)));
        assert_eq!(grid[2], None);
        assert_eq!(profile.inventory.count(LOG), 8);
    }

    #[test]
    fn shift_click_on_an_empty_slot_does_nothing() {
        let (mut grid, mut profile) = setup();
        assert!(!shift_move(&mut grid, &mut profile, Slot::Bag(20)));
        assert!(!shift_move(&mut grid, &mut profile, Slot::Craft(0)));
    }

    #[test]
    fn closing_the_pack_returns_the_grid_to_the_bag() {
        let (mut grid, mut profile) = setup();
        grid[0] = Some((LOG, 8));
        grid[3] = Some((SAP, 2));
        assert!(return_grid(&mut grid, &mut profile));
        assert!(grid.iter().all(Option::is_none));
        assert_eq!(profile.inventory.count(LOG), 8);
        assert_eq!(profile.inventory.count(SAP), 2);
    }

    #[test]
    fn a_full_bag_keeps_the_grid_stack_in_its_cell() {
        let (mut grid, mut profile) = setup();
        for i in 0..profile.inventory.slots().len() {
            profile
                .inventory
                .set_slot(i, Some(mat("orvale:coal", STACK_LIMIT)));
        }
        grid[0] = Some((LOG, 8));
        assert!(!return_grid(&mut grid, &mut profile));
        assert_eq!(grid[0], Some((LOG, 8)));
    }

    fn charm(key: &'static str) -> Stack {
        Stack::Gear(crate::gameplay::item::Gear::new(key))
    }

    #[test]
    fn a_talisman_shift_clicks_or_drops_into_the_pouch_in_its_sorted_place() {
        let (mut grid, mut profile) = setup();
        profile
            .inventory
            .set_slot(3, Some(charm("orvale:ember_shard")));
        profile
            .inventory
            .set_slot(12, Some(charm("orvale:undying_hearth")));
        assert_eq!(to_pouch(&mut profile, Slot::Hotbar(3)), Some(0));
        assert_eq!(profile.inventory.get(3), None);
        // A higher rarity lands ahead of it, dropped anywhere on the pouch.
        assert!(apply(
            &mut grid,
            &mut profile,
            Slot::Bag(12),
            Slot::PouchItem(1)
        ));
        assert_eq!(profile.talismans.items()[0].item, "orvale:undying_hearth");
        assert_eq!(profile.talismans.len(), 2);
    }

    #[test]
    fn the_pouch_refuses_other_items_and_a_full_pouch() {
        let (mut grid, mut profile) = setup();
        profile
            .inventory
            .set_slot(10, Some(Stack::Material { key: LOG, count: 4 }));
        assert!(!apply(&mut grid, &mut profile, Slot::Bag(10), Slot::Pouch));
        assert_eq!(
            profile.inventory.get(10),
            Some(&Stack::Material { key: LOG, count: 4 })
        );
        // Fill the bag; the Enchanting level gives it no more room.
        while profile
            .talismans
            .insert(Gear::new("orvale:lucky_die"))
            .is_ok()
        {}
        profile
            .inventory
            .set_slot(11, Some(charm("orvale:lucky_die")));
        assert_eq!(to_pouch(&mut profile, Slot::Bag(11)), None);
        assert_eq!(profile.inventory.get(11), Some(&charm("orvale:lucky_die")));
    }

    #[test]
    fn a_talisman_leaves_the_pouch_to_a_free_slot_or_swaps_with_one() {
        let (mut grid, mut profile) = setup();
        profile
            .talismans
            .insert(crate::gameplay::item::Gear::new("orvale:ember_shard"))
            .unwrap();
        assert!(shift_move(&mut grid, &mut profile, Slot::PouchItem(0)));
        assert!(profile.talismans.is_empty());
        let b = (0..36)
            .find(|&i| profile.inventory.get(i).is_some())
            .unwrap();
        assert_eq!(profile.inventory.get(b), Some(&charm("orvale:ember_shard")));
        // Drag it back in, then drag it out onto a slot holding another talisman: they swap.
        assert!(apply(&mut grid, &mut profile, Slot::Bag(b), Slot::Pouch));
        profile
            .inventory
            .set_slot(20, Some(charm("orvale:lucky_die")));
        assert!(apply(
            &mut grid,
            &mut profile,
            Slot::PouchItem(0),
            Slot::Bag(20)
        ));
        assert_eq!(
            profile.inventory.get(20),
            Some(&charm("orvale:ember_shard"))
        );
        assert_eq!(profile.talismans.items()[0].item, "orvale:lucky_die");
    }
}
