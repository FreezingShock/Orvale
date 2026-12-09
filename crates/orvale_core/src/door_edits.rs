//! Door edits for the world thread: placing a two-cell door, taking the other half with a break, dropping a door whose
//! floor went, and toggling it (with its double-door partner). The rules are `orvale_core::doors` and
//! `terrane_core::door`; this only reads and writes the world.
use crate::doors;
use std::cell::RefCell;
use terrane_core::block::{BlockId, AIR};
use terrane_core::door::Door;
use terrane_core::model::Dir;
use terrane_core::world::World;

/// Called with each cell that changed, so the caller can re-mesh its chunk.
pub type Remesh<'a> = &'a mut dyn FnMut([i32; 3]);

/// Places the door item `block` with its bottom half in `cell`. `eye` and `dir` are the aim; `hit_at` is where the
/// aim met the face. Returns the cell, or `None` when it does not fit.
pub fn place(
    world: &mut World,
    remesh: Remesh,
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
    let frac = if dir[0].abs() > dir[2].abs() {
        along(hit_at[2])
    } else {
        along(hit_at[0])
    };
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
    remesh(cell);
    remesh([cell[0], cell[1] + 1, cell[2]]);
    Some(cell)
}

/// The other half of the door at `cell`, if any, read before `cell` is cleared.
pub fn partner_of(world: &mut World, cell: [i32; 3]) -> Option<[i32; 3]> {
    let w = RefCell::new(world);
    doors::other_half(cell, &|p| w.borrow_mut().get_block(p[0], p[1], p[2]))
}

/// Clears `other` (the other half of a door that was just broken).
pub fn clear(world: &mut World, remesh: Remesh, other: [i32; 3]) {
    world.set_block(other[0], other[1], other[2], AIR);
    remesh(other);
}

/// After the block at `cell` went: a door standing on it (bottom half) falls with both halves. Returns its base id
/// and cell for the drop.
pub fn fall(world: &mut World, remesh: Remesh, cell: [i32; 3]) -> Option<(BlockId, [i32; 3])> {
    let up = [cell[0], cell[1] + 1, cell[2]];
    let b = world.get_block(up[0], up[1], up[2]);
    let (wood, _) = doors::door_of(b)?;
    // It is a bottom half when the cell it stands on is not a door; `cell` has just been cleared, so it is.
    if doors::is_top(wood, world.get_block(cell[0], cell[1], cell[2])) {
        return None;
    }
    if crate::models::supports(
        world.get_block(cell[0], cell[1], cell[2]),
        terrane_core::model::Attach::Floor,
    ) {
        return None;
    }
    let top = partner_of(world, up);
    clear(world, remesh, up);
    if let Some(t) = top {
        clear(world, remesh, t);
    }
    Some((doors::base_of(wood), up))
}

/// Swings the door at `cell` (both halves, and the pair when there is one). Returns the cell, or `None`. Each door
/// that turns leaves a `Swing` for the picture of it (take them with `take_swings`), and its cells are held back from
/// the mesh until `release` so the picture can turn in their place.
pub fn toggle(world: &mut World, remesh: Remesh, cell: [i32; 3]) -> Option<[i32; 3]> {
    let changes = {
        let w = RefCell::new(&mut *world);
        doors::toggle(cell, &|p| w.borrow_mut().get_block(p[0], p[1], p[2]))
    };
    if changes.is_empty() {
        return None;
    }
    for &(at, id) in &changes {
        let old = world.get_block(at[0], at[1], at[2]);
        // The bottom half carries the whole door's picture.
        let below = world.get_block(at[0], at[1] - 1, at[2]);
        if let Some((wood, _)) = doors::door_of(old) {
            if !doors::is_top(wood, below) {
                if let Some(s) = doors::swing(at, old) {
                    SWINGS.with(|q| q.borrow_mut().push(s));
                }
            }
        }
        terrane_core::block::hold_prop(at);
        HELD.with(|q| q.borrow_mut().push(at));
        world.set_block(at[0], at[1], at[2], id);
        remesh(at);
    }
    Some(cell)
}

thread_local! {
    static SWINGS: RefCell<Vec<terrane_core::swing::Swing>> = const { RefCell::new(Vec::new()) };
}

thread_local! {
    static HELD: RefCell<Vec<[i32; 3]>> = const { RefCell::new(Vec::new()) };
}

/// The cells a toggle on this thread has held back from the mesh since the last call; give them to `release` once the
/// swing is over.
pub fn take_held() -> Vec<[i32; 3]> {
    HELD.with(|q| std::mem::take(&mut *q.borrow_mut()))
}

/// The swings left by toggles on this thread since the last call.
pub fn take_swings() -> Vec<terrane_core::swing::Swing> {
    SWINGS.with(|q| std::mem::take(&mut *q.borrow_mut()))
}

/// Lets the mesh show the door cells again once its picture has turned, and re-meshes them.
pub fn release(remesh: Remesh, cells: &[[i32; 3]]) {
    for &c in cells {
        terrane_core::block::release_prop(c);
        remesh(c);
    }
}
