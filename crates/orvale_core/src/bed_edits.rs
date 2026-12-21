//! Bed edits for the world thread: placing a two-cell bed, taking the other half with a break, and reading what a
//! rest on a bed means. The rules are `orvale_core::beds` and `terrane_core::bed`; this only reads and writes the
//! world.
use crate::beds;
use std::cell::RefCell;
use terrane_core::block::{BlockId, AIR};
use terrane_core::world::World;

/// Called with each cell that changed, so the caller can re-mesh its chunk.
pub type Remesh<'a> = &'a mut dyn FnMut([i32; 3]);

/// Places the bed item `block` with its foot in `cell`, its head one cell further along the look `dir`. `blocked`
/// says whether a cell would hold the player's own body. Returns the foot's cell, or `None` when it does not fit.
pub fn place(
    world: &mut World,
    remesh: Remesh,
    cell: [i32; 3],
    block: BlockId,
    dir: [f32; 3],
    blocked: &dyn Fn([i32; 3]) -> bool,
) -> Option<[i32; 3]> {
    let (c, _) = beds::bed_of(block)?;
    if cell[1] < terrane_core::BUILD_MIN_Y + 1 {
        return None;
    }
    let cells = {
        let w = RefCell::new(&mut *world);
        beds::placement(c, cell, dir, &|p| {
            w.borrow_mut().get_block(p[0], p[1], p[2])
        })?
    };
    if cells.iter().any(|&(at, _)| blocked(at)) {
        return None;
    }
    for (at, id) in cells {
        world.set_block(at[0], at[1], at[2], id);
        remesh(at);
    }
    Some(cell)
}

/// The other half of the bed at `cell`, if any, read before `cell` is cleared.
pub fn partner_of(world: &mut World, cell: [i32; 3]) -> Option<[i32; 3]> {
    let w = RefCell::new(world);
    beds::other_half(cell, &|p| w.borrow_mut().get_block(p[0], p[1], p[2]))
}

/// Clears `other` (the other half of a bed that was just broken).
pub fn clear(world: &mut World, remesh: Remesh, other: [i32; 3]) {
    world.set_block(other[0], other[1], other[2], AIR);
    remesh(other);
}

/// What a rest on the bed at `cell` means (see `beds::Rest`), or `None` when `cell` holds no bed.
pub fn rest_at(world: &mut World, cell: [i32; 3]) -> Option<beds::Rest> {
    let w = RefCell::new(world);
    beds::rest(cell, &|p| w.borrow_mut().get_block(p[0], p[1], p[2]))
}
