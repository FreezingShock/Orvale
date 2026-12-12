//! Lazy leaf cards (`TERRANE_LAZY_CARDS=1`, default off). The leaf cards and inner planes are 3.2 of the 4.8 million
//! quads of the bench view (`leaf_budget.rs`, 11 Dec 2026), and the GPU culler draws them only for a chunk whose centre
//! is within `CARD_RANGE` (49 blocks) of the eye, `INNER_RANGE` (29) for the inner planes (gpu_cull.wgsl). A chunk
//! far from the eye carries them for nothing: memory, upload, and the CPU time of `push_cards`.
//!
//! With the toggle on, a finest chunk is built with cards only when its box is within `ADD` blocks of the eye, and
//! meshed again (the same path as an edit or a wall change) when it crosses `ADD` inward or `DROP` outward. `ADD` is
//! far past `CARD_RANGE`, so a card is built long before the culler draws it; the gap between `ADD` and `DROP` stops a
//! chunk on the line from remeshing back and forth. At rest every picture is the same as with the toggle off.

use std::sync::OnceLock;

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
    if !enabled() {
        return true;
    }
    let r = if has { DROP } else { ADD };
    d2 < r * r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_range_the_culler_draws_is_inside_the_range_cards_are_built() {
        assert!(
            ADD > crate::gpu_cull::CARD_RANGE + 32.0,
            "a chunk's cards are built well before they can be drawn"
        );
        assert!(DROP > ADD, "hysteresis");
    }
}
