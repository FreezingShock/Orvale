//! The creatures' effects, as recipes for the engine's one particle system (`terrane_core::particles`): the flames
//! on a hostile burning in daylight, and the puff a creature leaves when it goes. The app throws them into its pool.

use crate::theme;
use terrane_core::particles::{Particle, Pool, V3};

/// Flame colours, from the hot core out to the smoke.
const FLAME: [[u8; 3]; 3] = [[0xFF, 0xD2, 0x6A], [0xF4, 0x8A, 0x3C], [0xD8, 0x52, 0x3A]];
const SMOKE: [u8; 3] = [0x6A, 0x62, 0x78];

/// One puff of flames over a burning body whose middle is `at` (about 1.9 blocks tall): glowing tongues rising off
/// it, and a wisp of smoke. Called five times a second per burning body.
pub fn flames(pool: &mut Pool, at: V3) {
    for (i, d) in pool.ring(6).into_iter().enumerate() {
        let h = ((i * 5) % 7) as f32 / 7.0 - 0.5;
        pool.add(
            Particle::new(
                // Just outside the body (half width 0.3), so the tongues are not hidden inside it.
                [at[0] + d[0] * 0.42, at[1] + h * 1.4, at[2] + d[2] * 0.42],
                [d[0] * 0.3, 1.5 + (i % 3) as f32 * 0.4, d[2] * 0.3],
                0.5,
                0.11,
                FLAME[i % 3],
            )
            .gravity(-1.2)
            .drag(2.0)
            .glow()
            .streak(0.03),
        );
    }
    pool.add(
        Particle::new(
            [at[0], at[1] + 1.0, at[2]],
            [0.0, 0.9, 0.0],
            0.9,
            0.12,
            SMOKE,
        )
        .gravity(-0.4)
        .drag(1.0),
    );
}

/// A few sparks where an arrow struck a block.
pub fn arrow_thud(pool: &mut Pool, at: V3) {
    for d in pool.ring(4) {
        pool.add(
            Particle::new(at, [d[0] * 1.2, 0.8, d[2] * 1.2], 0.3, 0.05, theme::GLOW)
                .gravity(6.0)
                .drag(3.0),
        );
    }
}
