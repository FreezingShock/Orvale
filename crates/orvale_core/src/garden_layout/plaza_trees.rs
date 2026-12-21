//! Four cherry trees, one in each walled planter of the entry plaza (Nate, 21 Dec): a small weeping tree and a small round
//! blossom tree on the north side (they frame the view from the spawn), a tall slender one and a twin-limbed layered one. Each is a pure function of its offset from the planter
//! centre (`palette::PLANTERS`), standing on the planter's turf bed at the pad's floor height.
use super::*;

const LEAF: &str = "cherry_leaf";
const LOG: &str = "cherry_log";

/// Which tree stands in planter `i` (the order of `palette::PLANTERS`).
const KINDS: [u8; 4] = [0, 1, 2, 3];

/// A tree block at (`dx`, `dy`, `dz`) from the planter centre; `dy` 1 is the first block above the turf.
fn tree(kind: u8, dx: i32, dy: i32, dz: i32, gap: u64) -> Option<Cell> {
    let d2 = dx * dx + dz * dz;
    let leaf = |ok: bool| ok.then_some(Cell::Block(LEAF)).filter(|_| gap >= 10);
    let log = Some(Cell::Block(LOG));
    match kind {
        // Weeping: a single trunk, a flat crown, and curtains of blossom hanging from its rim.
        0 => {
            if d2 == 0 && (1..=3).contains(&dy) {
                return log;
            }
            match dy {
                3 | 4 => leaf(d2 <= if dy == 3 { 4 } else { 2 }),
                2 => leaf((3..=5).contains(&d2) && gap % 3 != 0),
                _ => None,
            }
        }
        // Round: a short trunk under a full ball of blossom.
        1 => {
            if d2 == 0 && (1..=2).contains(&dy) {
                return log;
            }
            leaf(d2 + (dy - 3) * (dy - 3) <= 4 && (2..=5).contains(&dy))
        }
        // Tall: a long trunk, a narrow upright crown.
        2 => {
            if d2 == 0 && (1..=5).contains(&dy) {
                return log;
            }
            let (a, b) = (d2 * 100 / 24, (dy - 5) * (dy - 5) * 100 / 70);
            leaf(a + b <= 100 && (3..=7).contains(&dy))
        }
        // Twin: the trunk forks into two limbs, each carrying a pad of blossom, with a cap between.
        _ => {
            if d2 == 0 && (1..=3).contains(&dy) {
                return log;
            }
            if dz == 0 && ((dx.abs() == 1 && dy == 4) || (dx.abs() == 2 && dy == 5)) {
                return log;
            }
            let pad = |cx: i32, y: i32| (dx - cx) * (dx - cx) + dz * dz <= 3 && dy == y;
            leaf(
                pad(-2, 6)
                    || pad(2, 6)
                    || pad(-2, 7) && d2 <= 8
                    || pad(2, 7) && d2 <= 8
                    || (d2 <= 3 && dy == 5),
            )
        }
    }
}

/// The cherry trees' blocks at world (`x`, `y`, `z`), or `None`.
pub(super) fn cell(x: i32, y: i32, z: i32) -> Option<Cell> {
    let dy = y - ENTRY_Y;
    if dy < 1 || dy > 11 {
        return None;
    }
    for (i, &(px, pz)) in palette::PLANTERS.iter().enumerate() {
        let (dx, dz) = (x - ENTRY[0] - px, z - ENTRY[1] - pz);
        if dx.abs() <= 4 && dz.abs() <= 4 {
            let gap = hash(x, y * 131 + z, 55) % 100;
            return tree(KINDS[i], dx, dy, dz, gap);
        }
    }
    None
}
