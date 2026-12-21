//! Paths for villagers: A* over standing cells. A cell is standable when the feet and head cells are open, the block
//! under the feet is solid and the feet are not in water. Steps go eight ways (a diagonal only when both sides are
//! open), up one block (with head room over the start), or down one or two.
//!
//! Bounded: a search gives up after `MAX_NODES` cells, so a target across a lake costs a few hundred microseconds at
//! most and returns `None`.
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use terrane_core::entity::Ground;

pub type Cell = [i32; 3];

/// Cells looked at before a search gives up.
pub const MAX_NODES: usize = 2500;

/// Whether a body can stand with its feet in `c`.
pub fn standable(w: &mut impl Ground, c: Cell) -> bool {
    let [x, y, z] = c;
    !w.solid(x, y, z) && !w.solid(x, y + 1, z) && w.solid(x, y - 1, z) && !w.water(x, y, z)
}

/// The standing cell at or just under/over `c` (within two blocks), if any.
pub fn settle(w: &mut impl Ground, c: Cell) -> Option<Cell> {
    for dy in [0, -1, 1, -2, 2] {
        let s = [c[0], c[1] + dy, c[2]];
        if standable(w, s) {
            return Some(s);
        }
    }
    None
}

fn h(a: Cell, b: Cell) -> u32 {
    let dx = (a[0] - b[0]).unsigned_abs();
    let dz = (a[2] - b[2]).unsigned_abs();
    let dy = (a[1] - b[1]).unsigned_abs();
    // Octile distance in tenths, plus climbing.
    let (lo, hi) = (dx.min(dz), dx.max(dz));
    lo * 14 + (hi - lo) * 10 + dy * 10
}

/// The path from `from` to `to` (both standing cells), start excluded, or None when there is none within the budget.
/// With `near` > 0, any cell within that many blocks of `to` (flat distance, same height band) ends the search.
pub fn find(w: &mut impl Ground, from: Cell, to: Cell, near: i32) -> Option<Vec<Cell>> {
    find_with(w, from, to, near, MAX_NODES)
}

/// `find` with its own cell budget.
pub fn find_with(
    w: &mut impl Ground,
    from: Cell,
    to: Cell,
    near: i32,
    budget: usize,
) -> Option<Vec<Cell>> {
    if from == to {
        return Some(Vec::new());
    }
    let mut open = BinaryHeap::new();
    let mut came: HashMap<Cell, Cell> = HashMap::new();
    let mut cost: HashMap<Cell, u32> = HashMap::new();
    cost.insert(from, 0);
    open.push(Reverse((h(from, to), 0u32, from)));
    let mut seen = 0usize;
    let mut best = (h(from, to), from);
    while let Some(Reverse((_, g, c))) = open.pop() {
        if cost.get(&c).is_some_and(|&k| k < g) {
            continue;
        }
        let done = c == to
            || (near > 0
                && (c[0] - to[0]).abs().max((c[2] - to[2]).abs()) <= near
                && (c[1] - to[1]).abs() <= 2);
        if done {
            return Some(unwind(&came, from, c));
        }
        seen += 1;
        if seen > budget {
            break;
        }
        let hc = h(c, to);
        if hc < best.0 {
            best = (hc, c);
        }
        for (dx, dz) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ] {
            let diag = dx != 0 && dz != 0;
            if diag {
                // Both side cells must be open at the feet and head (no corner cutting through a wall).
                let (y, ax, az) = (c[1], c[0] + dx, c[2] + dz);
                if w.solid(ax, y, c[2])
                    || w.solid(ax, y + 1, c[2])
                    || w.solid(c[0], y, az)
                    || w.solid(c[0], y + 1, az)
                {
                    continue;
                }
            }
            for dy in [0, 1, -1, -2] {
                let n = [c[0] + dx, c[1] + dy, c[2] + dz];
                if dy == 1 && w.solid(c[0], c[1] + 2, c[2]) {
                    continue; // no head room to climb
                }
                if dy < 0 && (w.solid(n[0], c[1], n[2]) || w.solid(n[0], c[1] + 1, n[2])) {
                    continue; // the way over the edge is blocked
                }
                if !standable(w, n) {
                    continue;
                }
                let step = if diag { 14 } else { 10 } + if dy != 0 { 6 } else { 0 };
                let ng = g + step;
                if cost.get(&n).is_none_or(|&k| ng < k) {
                    cost.insert(n, ng);
                    came.insert(n, c);
                    open.push(Reverse((ng + h(n, to), ng, n)));
                }
                break; // one height per direction: the first that stands
            }
        }
    }
    let _ = best;
    None
}

fn unwind(came: &HashMap<Cell, Cell>, from: Cell, mut c: Cell) -> Vec<Cell> {
    let mut out = vec![c];
    while let Some(&p) = came.get(&c) {
        if p == from {
            break;
        }
        out.push(p);
        c = p;
    }
    out.reverse();
    out
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::collections::HashSet;

    /// A flat floor at y = 0 (feet stand at y = 1) with walls where asked.
    pub struct Flat {
        pub walls: HashSet<Cell>,
    }

    impl Ground for Flat {
        fn solid(&mut self, x: i32, y: i32, z: i32) -> bool {
            y <= 0 || self.walls.contains(&[x, y, z])
        }
        fn water(&mut self, _: i32, _: i32, _: i32) -> bool {
            false
        }
    }

    #[test]
    fn goes_round_a_wall() {
        let mut walls = HashSet::new();
        for z in -5..=5 {
            walls.insert([3, 1, z]);
            walls.insert([3, 2, z]);
        }
        let mut w = Flat { walls };
        let p = find(&mut w, [0, 1, 0], [6, 1, 0], 0).expect("a way round");
        assert_eq!(*p.last().unwrap(), [6, 1, 0]);
        assert!(p.iter().all(|c| c[0] != 3 || c[2].abs() > 5));
    }

    #[test]
    fn climbs_one_block() {
        let mut walls = HashSet::new();
        for x in 3..10 {
            for z in -20..20 {
                walls.insert([x, 1, z]);
            }
        }
        let mut w = Flat { walls };
        let p = find(&mut w, [0, 1, 0], [5, 2, 0], 0).expect("up the step");
        assert_eq!(*p.last().unwrap(), [5, 2, 0]);
    }

    #[test]
    fn gives_up_when_walled_in() {
        let mut walls = HashSet::new();
        for x in -2i32..=2 {
            for z in -2i32..=2 {
                if x.abs() == 2 || z.abs() == 2 {
                    for y in 1..=3 {
                        walls.insert([x, y, z]);
                    }
                }
            }
        }
        let mut w = Flat { walls };
        assert!(find(&mut w, [0, 1, 0], [9, 1, 0], 0).is_none());
    }
}
