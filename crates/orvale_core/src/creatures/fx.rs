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

/// Chips knocked off a creature by a hit at `at` (its middle), in `rgb` (fleece, tunic or bone): a spray that
/// flies off to the sides and falls. A crit adds bright sparks; a kill throws more, and higher.
pub fn hit_chips(pool: &mut Pool, at: V3, rgb: [u8; 3], crit: bool, killed: bool) {
    let n = if killed { 9 } else { 5 };
    for (i, d) in pool.ring(n).into_iter().enumerate() {
        let up = 1.6 + (i % 3) as f32 * 0.5 + if killed { 1.2 } else { 0.0 };
        pool.add(
            Particle::new(
                at,
                [d[0] * 2.2, up, d[2] * 2.2],
                0.45,
                0.07 + (i % 2) as f32 * 0.03,
                rgb,
            )
            .gravity(9.0)
            .drag(1.5),
        );
    }
    if crit {
        for d in pool.ring(6) {
            pool.add(
                Particle::new(at, [d[0] * 3.4, 1.4, d[2] * 3.4], 0.28, 0.05, theme::GLOW)
                    .gravity(3.0)
                    .drag(2.5)
                    .glow()
                    .streak(0.04),
            );
        }
    }
}

/// The glint at a skeleton's bow just before it looses: the warning to dodge.
pub fn nock_glint(pool: &mut Pool, at: V3) {
    for d in pool.ring(3) {
        pool.add(
            Particle::new(at, [d[0] * 0.5, 0.3, d[2] * 0.5], 0.3, 0.07, theme::GLOW)
                .drag(3.0)
                .glow(),
        );
    }
}

/// A trail of motes between where an arrow was a tick ago and where it is, so its path reads against the sky even
/// at full draw speed, when a tick carries it over a block. The motes are in `rgb`, each fading as the arrow leaves.
pub fn arrow_trail(pool: &mut Pool, at: V3, prev: V3, rgb: [u8; 3]) {
    // The arrow is drawn between its last two ticks, so the motes fill the tick before, never ahead of its head.
    let (at, prev) = (
        prev,
        [
            prev[0] * 2.0 - at[0],
            prev[1] * 2.0 - at[1],
            prev[2] * 2.0 - at[2],
        ],
    );
    let len =
        ((at[0] - prev[0]).powi(2) + (at[1] - prev[1]).powi(2) + (at[2] - prev[2]).powi(2)).sqrt();
    let n = ((len / 0.35).ceil() as usize).clamp(1, 5);
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let p = [
            prev[0] + (at[0] - prev[0]) * t,
            prev[1] + (at[1] - prev[1]) * t,
            prev[2] + (at[2] - prev[2]) * t,
        ];
        pool.add(
            Particle::new(p, [0.0, 0.0, 0.0], 0.28, 0.03, rgb)
                .drag(2.0)
                .glow(),
        );
    }
}
