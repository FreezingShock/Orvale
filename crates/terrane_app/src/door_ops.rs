//! Door edits for the worker: placing a two-cell door, taking the other half with a break, dropping a door whose
//! floor went, and toggling it (with its double-door partner). The rules are `orvale_core::doors` and
//! `terrane_core::door`; this only reads and writes the world.
use orvale_core::doors;
use std::cell::RefCell;
use std::collections::HashSet;
use terrane_core::block::{BlockId, AIR};
use terrane_core::door::Door;
use terrane_core::model::Dir;
use terrane_core::world::World;
use terrane_core::ChunkPos;

fn remesh(sent: &mut HashSet<ChunkPos>, cell: [i32; 3]) {
    super::worker::remesh(sent, cell);
}

/// Places the door item `block` with its bottom half in `cell`. `eye` and `dir` are the aim; `hit_at` is where the
/// aim met the face. Returns the cell, or `None` when it does not fit.
pub(crate) fn place(
    world: &mut World,
    sent: &mut HashSet<ChunkPos>,
    cell: [i32; 3],
    block: BlockId,
    dir: [f32; 3],
    hit_at: [f32; 3],
) -> Option<[i32; 3]> {
    let (wood, _) = doors::door_of(block)?;
    let w = RefCell::new(&mut *world);
    let at = |p: [i32; 3]| w.borrow_mut().get_block(p[0], p[1], p[2]);
    if cell[1] < 1 || !doors::can_place(cell, &at) {
        return None;
    }
    // Where along the cell's edge the aim fell (0 to 1), for which side it hangs on, and a neighbouring door whose
    // handle points here so the two meet as a pair.
    let along = |x: f32| (x - x.floor()).clamp(0.0, 1.0);
    let frac = if dir[0].abs() > dir[2].abs() { along(hit_at[2]) } else { along(hit_at[0]) };
    let neighbour = |e: Dir| {
        let [dx, dz] = e.opposite().step();
        // The neighbour on side `e.opposite()` is the one whose handle would point at `e`.
        doors::door_of(at([cell[0] + dx, cell[1], cell[2] + dz]))
            .is_some_and(|(wd, d)| wd == wood && d.toward == e)
    };
    let door = Door::placed(dir, frac, neighbour);
    let id = doors::door_id(wood, door.index());
    drop(w);
    world.set_block(cell[0], cell[1], cell[2], id);
    world.set_block(cell[0], cell[1] + 1, cell[2], id);
    remesh(sent, cell);
    remesh(sent, [cell[0], cell[1] + 1, cell[2]]);
    Some(cell)
}

/// The other half of the door at `cell`, if any, read before `cell` is cleared.
pub(crate) fn partner_of(world: &mut World, cell: [i32; 3]) -> Option<[i32; 3]> {
    let w = RefCell::new(world);
    doors::other_half(cell, &|p| w.borrow_mut().get_block(p[0], p[1], p[2]))
}

/// Clears `other` (the other half of a door that was just broken).
pub(crate) fn clear(world: &mut World, sent: &mut HashSet<ChunkPos>, other: [i32; 3]) {
    world.set_block(other[0], other[1], other[2], AIR);
    remesh(sent, other);
}

/// After the block at `cell` went: a door standing on it (bottom half) falls with both halves. Returns its base id
/// and cell for the drop.
pub(crate) fn fall(
    world: &mut World,
    sent: &mut HashSet<ChunkPos>,
    cell: [i32; 3],
) -> Option<(BlockId, [i32; 3])> {
    let up = [cell[0], cell[1] + 1, cell[2]];
    let b = world.get_block(up[0], up[1], up[2]);
    let (wood, _) = doors::door_of(b)?;
    // It is a bottom half when the cell it stands on is not a door; `cell` has just been cleared, so it is.
    if doors::is_top(wood, world.get_block(cell[0], cell[1], cell[2])) {
        return None;
    }
    if orvale_core::models::supports(world.get_block(cell[0], cell[1], cell[2]), terrane_core::model::Attach::Floor) {
        return None;
    }
    let top = partner_of(world, up);
    clear(world, sent, up);
    if let Some(t) = top {
        clear(world, sent, t);
    }
    Some((doors::base_of(wood), up))
}

/// Swings the door at `cell` (both halves, and the pair when there is one). Returns the cell, or `None`.
pub(crate) fn toggle(
    world: &mut World,
    sent: &mut HashSet<ChunkPos>,
    cell: [i32; 3],
) -> Option<[i32; 3]> {
    let changes = {
        let w = RefCell::new(&mut *world);
        doors::toggle(cell, &|p| w.borrow_mut().get_block(p[0], p[1], p[2]))
    };
    if changes.is_empty() {
        return None;
    }
    for (at, id) in changes {
        world.set_block(at[0], at[1], at[2], id);
        remesh(sent, at);
    }
    Some(cell)
}
