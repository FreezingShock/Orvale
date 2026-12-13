//! The fishing line's effects as recipes for the engine's one particle system (`terrane_core::particles`): the
//! droplets of a splash, the flat ring of bubbles that spreads from a bobber, and the bubbles that rise at a bite. Each
//! function throws into the pool it is given. No graphics here. Positions and speeds are in blocks.
use terrane_core::particles::{Curve, Particle, Pool, V3};

/// Foam and spray colours (the water's own pale and foam, as the splash art uses them).
const FOAM: [u8; 3] = [0xEA, 0xF4, 0xFA];
const SPRAY: [u8; 3] = [0xB8, 0xDC, 0xF0];

/// Droplets thrown up where something hit the water: `force` 0 to 1 sets how many and how high.
pub fn splash(pool: &mut Pool, at: V3, force: f32) {
    let n = 6 + (force.clamp(0.0, 1.0) * 10.0) as usize;
    for (i, d) in pool.ring(n).into_iter().enumerate() {
        let j = 0.6 + 0.4 * ((i * 5 % 4) as f32 / 3.0);
        pool.add(
            Particle::new(
                [at[0] + d[0] * 0.08, at[1] + 0.02, at[2] + d[2] * 0.08],
                [
                    d[0] * (0.6 + 1.2 * force) * j,
                    (2.0 + 2.6 * force) * j,
                    d[2] * (0.6 + 1.2 * force) * j,
                ],
                0.55,
                0.07,
                if i % 2 == 0 { FOAM } else { SPRAY },
            )
            .gravity(15.0)
            .curve(Curve::Hold),
        );
    }
}

/// A ring of bubbles that opens flat on the surface around `at` and fades: the bobber's ripple. `size` 0 to 1.
pub fn ring(pool: &mut Pool, at: V3, size: f32) {
    let n = 14 + (size.clamp(0.0, 1.0) * 8.0) as usize;
    for (i, d) in pool.ring(n).into_iter().enumerate() {
        let speed = 0.9 + 0.9 * size;
        pool.add(
            Particle::new(
                [at[0] + d[0] * 0.12, at[1] + 0.03, at[2] + d[2] * 0.12],
                [d[0] * speed, 0.0, d[2] * speed],
                0.85,
                0.06,
                if i % 2 == 0 { FOAM } else { SPRAY },
            )
            .drag(2.2)
            .opacity(0.75)
            .curve(Curve::Puff),
        );
    }
}

/// A few bubbles rising under `at`, as a fish takes the bait.
pub fn bubbles(pool: &mut Pool, at: V3) {
    for (i, d) in pool.ring(5).into_iter().enumerate() {
        pool.add(
            Particle::new(
                [
                    at[0] + d[0] * 0.14,
                    at[1] - 0.25 - 0.05 * i as f32,
                    at[2] + d[2] * 0.14,
                ],
                [d[0] * 0.1, 0.7 + 0.15 * i as f32, d[2] * 0.1],
                0.7,
                0.05,
                FOAM,
            )
            .opacity(0.8)
            .curve(Curve::Puff),
        );
    }
}
