//! The Garden's animal paddocks (21 Dec 2026): a fenced yard beside the west farm barn where the farm animals live, with a
//! gate on the front, hay, a feed trough, a drinking pool and a lean-to shade. Pure functions of the offset from the
//! site centre, `dx` and `dz` in the paddock's own frame (the gate is on the south side, +z, turned by `rotate`) and
//! `dy` above the levelled floor.
//!
//! Who lives in each paddock is data: `PADDOCKS` lists, per site, the animals as `(kind, count)`. A new kind of farm
//! animal needs a row in `creatures::livestock::LIVESTOCK` and an entry here; nothing in this file names a kind's looks
//! or produce.
use super::buildings::{Kind, BUILDINGS};
use super::*;
use crate::creatures::{Kind as Beast, PenSpec};

/// Radius of a paddock's levelled site.
pub(super) const R: f64 = 6.0;
/// The fence stands where either offset is this far from the middle; the inside is one block less.
const HALF: i32 = 4;

fn b(n: &'static str) -> Option<Cell> {
    Some(Cell::Block(n))
}

/// One paddock: who lives in it. The site itself is in `BUILDINGS` as a `Kind::Paddock`, in the same order.
pub struct Paddock {
    pub animals: &'static [(Beast, u8)],
}

/// Every paddock, in the order of the `Kind::Paddock` sites in `BUILDINGS`. Add a kind of animal by naming it here.
pub const PADDOCKS: &[Paddock] = &[Paddock {
    animals: &[(Beast::Sheep, 3), (Beast::Chicken, 3), (Beast::Pig, 2)],
}];

/// The floor: grass inside the fence, a drinking pool in the north-east corner, packed earth round the fence.
pub(super) fn ground(dx: i32, dz: i32) -> Cell {
    let (ax, az) = (dx.abs(), dz.abs());
    if ax < HALF && az < HALF {
        if (1..=2).contains(&dx) && dz == -2 {
            return Cell::Block("water");
        }
        if (0..=3).contains(&dx) && (-3..=-1).contains(&dz) {
            return Cell::Block("cobble");
        }
        if (dx == 0 && dz >= 1) || ((-2..=-1).contains(&dx) && dz == 2) {
            return Cell::Block("dirt");
        }
        return Cell::Block("grass");
    }
    // Bare earth under the fence and a worn way from the gate to the door path (not `path`: that counts as a
    // walkway and would cut the fence's feet).
    if (ax <= HALF && az <= HALF) || (dx == 0 && dz > HALF) {
        return Cell::Block("dirt");
    }
    Cell::Block("grass")
}

/// The blocks above the floor in the paddock's own frame. `None` is open air.
pub(super) fn cell(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    let (ax, az) = (dx.abs(), dz.abs());
    if ax > HALF || az > HALF || dy > 5 {
        return None;
    }
    if ax == HALF || az == HALF {
        if dz == HALF && dx == 0 {
            return (dy == 1).then_some(Cell::Block("oak_fence_gate"));
        }
        if dy == 1 || (dy == 2 && ax == HALF && az == HALF) {
            return b("plank_fence");
        }
        return None;
    }
    match dy {
        1 => {
            // A feed trough of slabs along the east fence, hay beside it, and bales along the west.
            if dx == 3 && (0..=1).contains(&dz) {
                return b("plank_slab");
            }
            if dx == 2 && dz == 0 {
                return b("hay_bale");
            }
            if dx == -3 && (-1..=0).contains(&dz) {
                return b("hay_bale");
            }
            // A lantern on the pool's rim.
            if (dx, dz) == (0, -3) {
                return b("lantern");
            }
            // Lean-to shade in the north-west corner: two posts.
            if (dx, dz) == (-3, -3) || (dx, dz) == (-1, -3) {
                return b("plank_fence");
            }
            None
        }
        2 if (dx, dz) == (-3, -3) || (dx, dz) == (-1, -3) => b("plank_fence"),
        3 if (-3..=-1).contains(&dx) && (-3..=-2).contains(&dz) => b("thatch_slab"),
        _ => None,
    }
}

/// The farm pens of the Garden, for the creatures: where each paddock's middle is, the floor, and who lives there.
pub fn pens() -> Vec<PenSpec> {
    BUILDINGS
        .iter()
        .filter(|s| s.kind == Kind::Paddock)
        .zip(PADDOCKS)
        .map(|(s, p)| PenSpec {
            at: [s.x as f32 + 0.5, s.z as f32 + 0.5],
            top: ground_natural(s.x, s.z),
            radius: (HALF - 1) as f32 + 0.5,
            animals: p.animals.to_vec(),
        })
        .collect()
}
