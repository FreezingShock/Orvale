//! Flowing water. A cell is re-checked from its six neighbours, so the water settles to one state that depends only
//! on the cells around it, never on the order edits were made in.
//!
//! The rules, for a cell that is air or flowing water (the source and solid blocks never change here):
//! - If the cell above is any water, the cell is flowing water of amount 8 (a falling column).
//! - Otherwise it takes the best amount one step down from a horizontal neighbour: a source gives 7, flow of amount
//!   `a` gives `a - 1`. Water that can still fall (air or flowing water below it) gives nothing sideways: it pours
//!   down first, as in Minecraft, so a waterfall stays a column. A falling cell (amount 8) also gives nothing sideways
//!   when it lands in water, so a fall merges into the pool below; it spreads only once it lands on something solid.
//!   A cell with no such neighbour is air.
//! - Nothing is written below y = 0, which is the world's floor (the player treats it as solid too).
//!
//! When a cell changes, its six neighbours are re-checked, so a removed supply drains the water it fed and nothing
//! keeps itself alive in a loop (every step down lowers the amount by one).
//!
//! The work is a sorted set of pending cells, so the same edits always give the same result. `tick` takes a budget
//! of cell checks per call, and a settle that is cut short resumes on the next tick with the same final state.
//!
//! The app runs it in waves instead (`step` and `advance`): a cell that changes queues its neighbours for the next
//! wave, and the app starts a wave every `STEP_SECS`, so water creeps out a block at a time as in Minecraft instead of
//! appearing in its settled shape. The rules are the same, so the settled state is too (tested). Nothing runs at load:
//! generated water is sources and never changes until an edit touches it.
use crate::block::BlockId;
use crate::block::{flow_block, is_flow, is_water, AIR, FLOW_LEVELS};
use std::collections::BTreeSet;

/// Where the fluid reads and writes blocks. `World` implements it; tests use a plain grid.
pub trait Cells {
    fn block(&mut self, p: [i32; 3]) -> BlockId;
    fn put(&mut self, p: [i32; 3], block: BlockId);
}

const SOURCE: BlockId = crate::block::Block::Water as BlockId;

/// The six face neighbours of a cell.
fn around(p: [i32; 3]) -> [[i32; 3]; 6] {
    [
        [p[0] + 1, p[1], p[2]],
        [p[0] - 1, p[1], p[2]],
        [p[0], p[1] + 1, p[2]],
        [p[0], p[1] - 1, p[2]],
        [p[0], p[1], p[2] + 1],
        [p[0], p[1], p[2] - 1],
    ]
}

/// How far, in cells along its own layer, water looks for a drop to run toward.
pub const REACH: usize = 4;

/// Seconds between waves of the app's flow (`Fluid::step`): a block of spread each, as Minecraft's water.
pub const STEP_SECS: f32 = 0.25;

const SIDES: [[i32; 2]; 4] = [[1, 0], [-1, 0], [0, 1], [0, -1]];

/// Air or flowing water: a cell water can move into.
#[inline]
fn open(b: BlockId) -> bool {
    b == AIR || is_flow(b)
}

/// Whether water in open cell `c` would pour down instead of spreading.
#[inline]
fn drops(w: &mut impl Cells, c: [i32; 3]) -> bool {
    c[1] > 0 && open(w.block([c[0], c[1] - 1, c[2]]))
}

/// The sides (a bit per `SIDES` entry) that water resting at `n` feeds: those with the shortest way to a drop within
/// `REACH`, or every open side when no drop is in reach. The way runs through open cells only. This reads solid
/// blocks and sources alone (air and flowing water are both open), so it never changes as the water moves.
fn runs(w: &mut impl Cells, n: [i32; 3]) -> u8 {
    // A frontier of (cell, the first sides that reach it at this distance), one ring at a time.
    let mut front: Vec<([i32; 3], u8)> = Vec::with_capacity(8);
    let mut seen: Vec<[i32; 3]> = Vec::with_capacity(48);
    seen.push(n);
    let mut all = 0u8;
    for (i, s) in SIDES.iter().enumerate() {
        let c = [n[0] + s[0], n[1], n[2] + s[1]];
        if open(w.block(c)) {
            all |= 1 << i;
            front.push((c, 1 << i));
            seen.push(c);
        }
    }
    for _ in 0..REACH {
        let mut hit = 0u8;
        for &(c, mask) in &front {
            if drops(w, c) {
                hit |= mask;
            }
        }
        if hit != 0 {
            return hit;
        }
        let mut next: Vec<([i32; 3], u8)> = Vec::with_capacity(front.len() * 2);
        for &(c, mask) in &front {
            for s in SIDES {
                let m = [c[0] + s[0], c[1], c[2] + s[1]];
                if let Some(e) = next.iter_mut().find(|e| e.0 == m) {
                    e.1 |= mask;
                    continue;
                }
                if seen.contains(&m) || !open(w.block(m)) {
                    continue;
                }
                seen.push(m);
                next.push((m, mask));
            }
        }
        if next.is_empty() {
            break;
        }
        front = next;
    }
    all
}

/// The block a cell should hold, given what it holds now and its neighbours. Only air and flowing water change.
fn wanted(w: &mut impl Cells, p: [i32; 3], now: BlockId) -> BlockId {
    if p[1] < 0 || (now != AIR && !is_flow(now)) {
        return now;
    }
    if is_water(w.block([p[0], p[1] + 1, p[2]])) {
        return flow_block(FLOW_LEVELS).unwrap_or(now);
    }
    let mut best = 0u8;
    for (i, s) in SIDES.iter().enumerate() {
        let n = [p[0] - s[0], p[1], p[2] - s[1]];
        let b = w.block(n);
        if !is_water(b) {
            continue;
        }
        // Water that can still fall (air or flowing water below it) pours down, not sideways. Falling water
        // (amount 8) also gives nothing sideways when it lands in water, so a fall merges into the pool below.
        let below = w.block([n[0], n[1] - 1, n[2]]);
        let falls = n[1] > 0 && (below == AIR || is_flow(below));
        let amount = if falls {
            0
        } else if b == SOURCE {
            FLOW_LEVELS - 1
        } else {
            match crate::block::flow_amount(b) {
                Some(a) if a == FLOW_LEVELS && is_water(below) => 0,
                Some(a) => a - 1,
                None => 0,
            }
        };
        // Only the sides it runs toward: `n` reaches `p` through side `i` (p = n + SIDES[i]).
        if amount > best && runs(w, n) & (1 << i) != 0 {
            best = amount;
        }
    }
    if best == 0 {
        AIR
    } else {
        flow_block(best).unwrap_or(AIR)
    }
}

/// The pending cells of the fluid. Cheap to keep; empty when the water is settled.
#[derive(Default, Debug)]
pub struct Fluid {
    pending: BTreeSet<[i32; 3]>,
    /// Cells for the next wave (`step`), queued by changes in this one.
    next: BTreeSet<[i32; 3]>,
    changed: Vec<[i32; 3]>,
}

impl Fluid {
    pub fn new() -> Self {
        Self::default()
    }

    /// A block at `p` changed: re-check it and its six neighbours on the next tick.
    pub fn touch(&mut self, p: [i32; 3]) {
        self.pending.insert(p);
        self.pending.extend(around(p));
    }

    /// Cells still waiting to be checked, in this wave and the next. Zero means the water has settled.
    pub fn pending(&self) -> usize {
        self.pending.len() + self.next.len()
    }

    /// Cells left in the wave under way. Zero with `pending` above zero: the next wave waits for `advance`.
    pub fn in_wave(&self) -> usize {
        self.pending.len()
    }

    /// Start the next wave: the cells the last one queued become due. False when none were queued.
    pub fn advance(&mut self) -> bool {
        if self.next.is_empty() {
            return false;
        }
        let next = std::mem::take(&mut self.next);
        self.pending.extend(next);
        true
    }

    /// Check up to `budget` cells of the wave under way. A cell that changes queues itself and its neighbours for the
    /// next wave, so the water moves one cell per wave. Returns how many were checked.
    pub fn step(&mut self, w: &mut impl Cells, budget: usize) -> usize {
        let mut done = 0;
        while done < budget {
            let Some(p) = self.pending.pop_first() else {
                break;
            };
            done += 1;
            let now = w.block(p);
            if now != AIR && !is_flow(now) {
                continue;
            }
            let want = wanted(w, p, now);
            if want != now {
                w.put(p, want);
                self.changed.push(p);
                self.next.insert(p);
                self.next.extend(around(p));
            }
        }
        done
    }

    /// The cells that changed since the last call, in the order they changed. The app remeshes their chunks.
    pub fn take_changed(&mut self) -> Vec<[i32; 3]> {
        std::mem::take(&mut self.changed)
    }

    /// Check up to `budget` pending cells, in order. Returns how many were checked.
    pub fn tick(&mut self, w: &mut impl Cells, budget: usize) -> usize {
        self.advance();
        let mut done = 0;
        while done < budget {
            let Some(p) = self.pending.pop_first() else {
                break;
            };
            done += 1;
            let now = w.block(p);
            if now != AIR && !is_flow(now) {
                continue;
            }
            let want = wanted(w, p, now);
            if want != now {
                w.put(p, want);
                self.changed.push(p);
                self.touch(p);
            }
        }
        done
    }

    /// Check until nothing is pending, for tests and tools. The app never calls this: it spends a budget per frame.
    pub fn settle(&mut self, w: &mut impl Cells) -> usize {
        let mut total = 0;
        while self.pending() > 0 {
            total += self.tick(w, 4096);
        }
        total
    }
}
