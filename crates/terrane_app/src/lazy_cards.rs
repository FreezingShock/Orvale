//! Lazy leaf cards (`TERRANE_LAZY_CARDS=1`, default off). The leaf cards and inner planes are 3.2 of the 4.8 million
//! quads of the bench view (`leaf_budget.rs`, 11 Dec 2026), and the GPU culler draws them only for a chunk whose centre
//! is within `CARD_RANGE` (49 blocks) of the eye, `INNER_RANGE` (29) for the inner planes (gpu_cull.wgsl). A chunk
//! far from the eye carries them for nothing: memory, upload, and the CPU time of `push_cards`.
//!
//! With the toggle on, a finest chunk is built with cards only when its box is within `ADD` blocks of the eye, and
//! meshed again (the same path as an edit or a wall change) when it crosses `ADD` inward or `DROP` outward. `ADD` is
//! far past `CARD_RANGE`, so a card is built long before the culler draws it; the gap between `ADD` and `DROP` stops a
//! chunk on the line from remeshing back and forth. At rest every picture is the same as with the toggle off.

use std::collections::HashSet;
use std::sync::OnceLock;
use terrane_core::ChunkPos;

/// Build cards for a chunk whose box is closer than this (blocks).
pub const ADD: f32 = 88.0;
/// Drop them once its box is farther than this (blocks).
pub const DROP: f32 = 112.0;

/// True when `TERRANE_LAZY_CARDS=1`.
pub fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_LAZY_CARDS").as_deref() == Ok("1"))
}

/// Squared distance from the eye to the chunk's box: what the culler measures (gpu_cull.wgsl, `pool::leaf_count`).
pub fn box_dist2(p: &terrane_core::ChunkPos, eye: [f32; 3]) -> f32 {
    let (ox, oy, oz) = p.origin();
    let size = (terrane_core::CS * p.cell() as usize) as f32;
    let mut d2 = 0.0;
    for (o, c) in [(ox, eye[0]), (oy, eye[1]), (oz, eye[2])] {
        let g = (o as f32 - c).max(c - (o as f32 + size)).max(0.0);
        d2 += g * g;
    }
    d2
}

/// Whether a chunk at squared box distance `d2` should carry cards, given whether it has them now.
pub fn wants(has: bool, d2: f32) -> bool {
    wants_with(enabled(), has, d2)
}

fn wants_with(on: bool, has: bool, d2: f32) -> bool {
    if !on {
        return true;
    }
    let r = if has { DROP } else { ADD };
    d2 < r * r
}

/// The finest chunks last built with cards (`has`), and those with no leaf cell at all (`plain`): a plain chunk's
/// mesh is the same with or without cards, so crossing the range never remeshes it.
#[derive(Default)]
pub struct Carded {
    has: HashSet<ChunkPos>,
    plain: HashSet<ChunkPos>,
}

impl Carded {
    pub fn contains(&self, p: &ChunkPos) -> bool {
        self.has.contains(p)
    }
    pub fn is_plain(&self, p: &ChunkPos) -> bool {
        self.plain.contains(p)
    }
    pub fn remove(&mut self, p: &ChunkPos) {
        self.has.remove(p);
        self.plain.remove(p);
    }
    /// Records how a chunk was just built: with cards (`near`), and whether it has any leaf cell (`leafy`).
    pub fn set(&mut self, p: ChunkPos, near: bool, leafy: bool) {
        if near {
            self.has.insert(p);
        } else {
            self.has.remove(&p);
        }
        if leafy {
            self.plain.remove(&p);
        } else {
            self.plain.insert(p);
        }
    }
}

/// Whether a chunk should be meshed again for the cards: it crossed the range, it has leaves, and, for a chunk
/// that would lose its cards, the world is not busy (dropping only gives memory back, so it waits for a quiet
/// moment instead of competing with chunks the eye is flying towards).
pub fn flips(carded: &Carded, p: &ChunkPos, d2: f32, busy: bool) -> bool {
    flips_with(enabled(), carded, p, d2, busy)
}

fn flips_with(on: bool, carded: &Carded, p: &ChunkPos, d2: f32, busy: bool) -> bool {
    if !on || p.lod != 0 || carded.is_plain(p) {
        return false;
    }
    let has = carded.contains(p);
    let want = wants_with(on, has, d2);
    want != has && !(has && busy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chunk_without_leaves_never_flips_and_a_drop_waits_while_busy() {
        let p = ChunkPos::new(0, 0, 0, 0);
        let mut c = Carded::default();
        c.set(p, true, true);
        let far = (DROP + 10.0) * (DROP + 10.0);
        assert!(flips_with(true, &c, &p, far, false));
        assert!(!flips_with(true, &c, &p, far, true));
        c.set(p, false, true);
        assert!(
            flips_with(true, &c, &p, 0.0, true),
            "an add is never held back"
        );
        c.set(p, false, false);
        assert!(!flips_with(true, &c, &p, 0.0, false));
    }

    #[test]
    fn the_range_the_culler_draws_is_inside_the_range_cards_are_built() {
        assert!(
            ADD > crate::gpu_cull::CARD_RANGE + 32.0,
            "a chunk's cards are built well before they can be drawn"
        );
        assert!(DROP > ADD, "hysteresis");
    }
}
