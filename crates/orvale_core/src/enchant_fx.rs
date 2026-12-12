//! The enchant burst: what the world shows when an enchant lands (at the table, or from a book at the anvil). It is
//! recipes on the one particle system (`terrane_core::particles`), tinted in the enchant's shimmer colour
//! (`gameplay::enchant::glint`: blue for Normal, light purple for Gilded, red for Pact). Three stages play at once,
//! staggered by each burst's own `delay`: a ring of motes that spirals up round the player, a star of sparks, and
//! a rising column. A surge (the enchant landing a level higher than paid for) adds a second, wider ring and a white
//! flash. Look-wise only: nothing here changes a rule.
use terrane_core::particles::{Burst, Curve, Place, Pool, Shape, BURST};

/// The motes round the player: a ring that climbs from the feet to above the head over a short moment.
pub const RISE: Burst = Burst {
    count: 52,
    shape: Shape::Ring { radius: 0.85 },
    speed: [0.2, 0.5],
    push: [0.0, 2.6, 0.0],
    jitter: 0.25,
    life: [0.9, 1.2],
    size: [0.08, 0.12],
    fade: Some([0xFF, 0xFF, 0xFF]),
    drag: 1.2,
    glow: true,
    streak: 0.02,
    delay: [0.0, 0.3],
    ..BURST
};

/// The star: sparks thrown out from the chest that arc and fall.
pub const STAR: Burst = Burst {
    count: 30,
    shape: Shape::Point,
    speed: [1.8, 3.6],
    push: [0.0, 0.8, 0.0],
    jitter: 0.5,
    life: [0.55, 0.8],
    size: [0.06, 0.09],
    gravity: 5.0,
    drag: 2.4,
    glow: true,
    streak: 0.03,
    ..BURST
};

/// The column: slow motes drifting up inside the ring.
pub const COLUMN: Burst = Burst {
    count: 28,
    shape: Shape::Disc { radius: 0.4 },
    speed: [0.1, 0.4],
    push: [0.0, 1.6, 0.0],
    life: [1.0, 1.3],
    size: [0.09, 0.13],
    fade: Some([0xFF, 0xFF, 0xFF]),
    drag: 0.8,
    glow: true,
    curve: Curve::Puff,
    delay: [0.05, 0.4],
    ..BURST
};

/// A surge adds a second, wider ring that flies outward fast.
pub const SURGE_RING: Burst = Burst {
    count: 48,
    shape: Shape::Ring { radius: 0.5 },
    speed: [4.0, 5.5],
    push: [0.0, 1.0, 0.0],
    life: [0.45, 0.6],
    size: [0.08, 0.12],
    gravity: 4.0,
    drag: 3.5,
    glow: true,
    streak: 0.03,
    delay: [0.12, 0.12],
    ..BURST
};

/// A surge's white flash at the chest.
pub const SURGE_FLASH: Burst = Burst {
    count: 10,
    shape: Shape::Point,
    speed: [0.2, 1.0],
    life: [0.18, 0.28],
    size: [0.2, 0.28],
    colors: &[[0xFF, 0xFF, 0xFF]],
    glow: true,
    curve: Curve::Puff,
    ..BURST
};

/// Plays the burst round `feet` (the player's feet), tinted in `rgb`. A surge adds the second ring and the flash.
pub fn play(pool: &mut Pool, feet: [f32; 3], rgb: [u8; 3], surged: bool) {
    let at = |y: f32| Place::yaw([feet[0], feet[1] + y, feet[2]], 0.0);
    RISE.emit_tinted(pool, &at(0.1), rgb);
    COLUMN.emit_tinted(pool, &at(0.2), rgb);
    STAR.emit_tinted(pool, &at(1.1), rgb);
    if surged {
        SURGE_RING.emit_tinted(pool, &at(0.9), rgb);
        SURGE_FLASH.emit(pool, &at(1.1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn size_after(surged: bool) -> usize {
        let mut pool = Pool::default();
        play(&mut pool, [0.0; 3], [110, 150, 255], surged);
        pool.len()
    }

    #[test]
    fn the_burst_throws_particles_and_a_surge_throws_more() {
        let plain = size_after(false);
        assert!(plain > 0);
        assert!(size_after(true) > plain);
    }

    #[test]
    fn the_whole_burst_fits_the_pool_many_times_over() {
        // A player who presses Enchant fast must not starve the other effects: one burst is under a quarter of the cap.
        assert!(size_after(true) * 4 < 900);
    }
}
