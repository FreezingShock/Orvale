//! What the world shows when an item is picked up: a small pop of sparks where it reaches the player, bigger and
//! warmer the longer the chain of pickups, and the slow glint that crosses a resting item now and then. Recipes on the
//! one particle system (`terrane_core::particles`), tinted in the item's own colour. Look-wise only.
use terrane_core::particles::{Burst, Curve, Place, Pool, Shape, BURST};

/// The pop: a few sparks thrown out from where the item arrives.
pub const POP: Burst = Burst {
    count: 9,
    shape: Shape::Point,
    speed: [0.8, 1.9],
    push: [0.0, 0.5, 0.0],
    jitter: 0.3,
    life: [0.22, 0.38],
    size: [0.05, 0.08],
    gravity: 3.0,
    drag: 3.0,
    glow: true,
    streak: 0.02,
    ..BURST
};

/// A ring that opens round the pop, drawn only from the second pickup of a chain on.
pub const RING: Burst = Burst {
    count: 14,
    shape: Shape::Ring { radius: 0.1 },
    speed: [1.2, 1.8],
    life: [0.2, 0.3],
    size: [0.05, 0.07],
    drag: 3.5,
    glow: true,
    ..BURST
};

/// The glint: one small bright point that swells and fades in place.
pub const GLINT: Burst = Burst {
    count: 1,
    shape: Shape::Point,
    speed: [0.0, 0.0],
    push: [0.0, 0.25, 0.0],
    life: [0.4, 0.5],
    size: [0.1, 0.12],
    colors: &[[0xFF, 0xF4, 0xD0]],
    glow: true,
    curve: Curve::Puff,
    ..BURST
};

/// How many pickups in a row count (the chime climbs to the third step; sparks keep growing to this).
pub const CHAIN_MAX: u8 = 6;

/// The pop at `at` (the player's centre), tinted in `rgb`. `step` is how far along the chain this pickup is (0 for
/// the first): each step adds sparks, and from step 1 the ring joins.
pub fn pop(pool: &mut Pool, at: [f32; 3], rgb: [u8; 3], step: u8) {
    let step = step.min(CHAIN_MAX);
    let place = Place::yaw(at, 0.0);
    POP.emit_count(pool, &place, POP.count + 3 * u16::from(step), Some(rgb));
    if step >= 1 {
        RING.emit_tinted(pool, &place, rgb);
    }
}

/// One glint at `at`.
pub fn glint(pool: &mut Pool, at: [f32; 3]) {
    GLINT.emit(pool, &Place::yaw(at, 0.0));
}

/// A pickup within this many seconds of the last one continues the chain.
pub const CHAIN_WINDOW: f32 = 0.9;

/// The run of pickups: how many in a row, and when the last one was.
#[derive(Clone, Copy, Debug)]
pub struct Chain {
    last: f32,
    step: u8,
}

impl Default for Chain {
    fn default() -> Chain {
        Chain {
            last: f32::NEG_INFINITY,
            step: 0,
        }
    }
}

impl Chain {
    /// Registers a pickup at `now` and returns its step: 0 for the first of a run, then 1, 2, ... while each comes
    /// within `CHAIN_WINDOW` of the one before.
    pub fn next(&mut self, now: f32) -> u8 {
        if now - self.last <= CHAIN_WINDOW {
            self.step = self.step.saturating_add(1).min(CHAIN_MAX);
        } else {
            self.step = 0;
        }
        self.last = now;
        self.step
    }
}

/// The sound for a pickup at chain `step`: the base chime, then up to three steps higher.
pub fn cue(step: u8) -> crate::sound::Event {
    match step {
        0 => crate::sound::Event::ItemPickup,
        s => crate::sound::Event::ItemPickupRise(s.min(3)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_quick_run_climbs_and_a_pause_starts_over() {
        let mut c = Chain::default();
        assert_eq!(c.next(10.0), 0);
        assert_eq!(c.next(10.4), 1);
        assert_eq!(c.next(10.9), 2);
        assert_eq!(c.next(12.5), 0);
    }

    #[test]
    fn the_chime_stops_climbing_at_the_third_step() {
        use crate::sound::Event::*;
        assert_eq!(cue(0), ItemPickup);
        assert_eq!(cue(2), ItemPickupRise(2));
        assert_eq!(cue(6), ItemPickupRise(3));
    }

    fn size(step: u8) -> usize {
        let mut pool = Pool::default();
        pop(&mut pool, [0.0; 3], [200, 160, 80], step);
        pool.len()
    }

    #[test]
    fn a_longer_chain_throws_more_and_stays_small() {
        assert!(size(1) > size(0));
        assert!(size(CHAIN_MAX) > size(1));
        assert!(size(CHAIN_MAX) * 20 < 900);
    }

    #[test]
    fn a_glint_is_one_particle() {
        let mut pool = Pool::default();
        glint(&mut pool, [0.0; 3]);
        assert_eq!(pool.len(), 1);
    }
}
