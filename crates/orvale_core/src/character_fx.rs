//! The dwarf's effects (dust, sparks, debris, motes) as recipes for the engine's one particle system
//! (`terrane_core::particles`). Each function throws into the pool it is given; the app steps and draws the pool. No
//! graphics here. Positions and speeds are in blocks. Spreads come from the pool's own counter, so a capture repeats
//! exactly. The swords' effects are in `sword_ability`.
use crate::theme;
use terrane_core::particles::{Particle, Pool, V3};

/// Dust colours: the light and the shaded grain, alternated.
pub const DUST: [u8; 3] = [0xC9, 0xB8, 0x9A];
pub const DUST_DARK: [u8; 3] = [0xA8, 0x96, 0x7E];

/// A puff of `n` dust grains around `at`, spreading out at `speed` and rising at `up` (both in blocks per second).
pub fn dust(pool: &mut Pool, at: V3, n: usize, speed: f32, up: f32, size: f32) {
    for (i, d) in pool.ring(n).into_iter().enumerate() {
        let jitter = 0.7 + 0.3 * ((i * 7 % 5) as f32 / 4.0);
        let pos = [at[0] + d[0] * 0.25, at[1] + 0.05, at[2] + d[2] * 0.25];
        let vel = [d[0] * speed * jitter, up * jitter, d[2] * speed * jitter];
        let rgb = if i % 2 == 0 { DUST } else { DUST_DARK };
        pool.add(
            Particle::new(pos, vel, 0.55 * jitter, size, rgb)
                .gravity(-0.6)
                .drag(4.0),
        );
    }
}

/// `n` green motes that rise from `at`: a crop moved on by fertilizer. Two greens, alternated, and no glow.
pub fn sprout(pool: &mut Pool, at: V3, n: usize) {
    for (i, d) in pool.ring(n).into_iter().enumerate() {
        let rgb = if i % 2 == 0 {
            [0x6F, 0xB4, 0x4C]
        } else {
            [0xC4, 0xEA, 0x82]
        };
        pool.add(
            Particle::new(
                [at[0] + d[0] * 0.3, at[1] + 0.1, at[2] + d[2] * 0.3],
                [d[0] * 0.5, 1.1 + (i % 3) as f32 * 0.35, d[2] * 0.5],
                0.8,
                0.07,
                rgb,
            )
            .gravity(-0.3)
            .drag(1.5),
        );
    }
}

/// `n` glowing sparks thrown out from `at` (an air jump, a hard stop). Short streaks, so they read as sparks.
pub fn sparks(pool: &mut Pool, at: V3, n: usize) {
    for (i, d) in pool.ring(n).into_iter().enumerate() {
        let rgb = if i % 2 == 0 {
            theme::EMBER
        } else {
            theme::GLOW
        };
        pool.add(
            Particle::new(
                at,
                [d[0] * 4.2, 0.6 + (i % 3) as f32 * 0.5, d[2] * 4.2],
                0.45,
                0.07,
                rgb,
            )
            .gravity(6.0)
            .drag(3.0)
            .glow()
            .streak(0.025),
        );
    }
}

/// Debris when a block breaks: a small burst in the block's own colour (and a darker shade every third), thrown out
/// from the cell's centre and falling back. It is the cue the break sound alone did not give.
pub fn debris(pool: &mut Pool, centre: V3, rgb: [u8; 3]) {
    let dark = rgb.map(|c| (c as u16 * 3 / 4) as u8);
    for (i, d) in pool.ring(12).into_iter().enumerate() {
        let k = 0.7 + 0.3 * ((i * 7 % 5) as f32 / 4.0);
        pool.add(
            Particle::new(
                [centre[0] + d[0] * 0.3, centre[1], centre[2] + d[2] * 0.3],
                [d[0] * 2.2 * k, 1.6, d[2] * 2.2 * k],
                0.6 * k,
                0.09,
                if i % 3 == 0 { dark } else { rgb },
            )
            .gravity(14.0)
            .drag(2.5),
        );
    }
}

/// Five cream puffs over the head when the sprint bar runs out.
pub fn winded(pool: &mut Pool, head: V3) {
    for (i, d) in pool.ring(5).into_iter().enumerate() {
        pool.add(
            Particle::new(
                [head[0] + d[0] * 0.2, head[1], head[2] + d[2] * 0.2],
                [d[0] * 0.5, 0.6, d[2] * 0.5],
                0.8,
                0.12 + 0.02 * i as f32,
                theme::CREAM,
            )
            .gravity(-0.4)
            .drag(2.0),
        );
    }
}

/// Two grains of dust behind a slide, thrown back against `vel` (the body's level velocity) and to one side.
pub fn slide_trail(pool: &mut Pool, feet: V3, vel: V3) {
    let l = (vel[0] * vel[0] + vel[2] * vel[2]).sqrt().max(1e-4);
    let back = [-vel[0] / l, 0.0, -vel[2] / l];
    for k in 0..2 {
        pool.spin = pool.spin.wrapping_add(1);
        let side = ((pool.spin % 7) as f32 / 3.0 - 1.0) * 0.6;
        let across = [-back[2] * side, 0.0, back[0] * side];
        let kf = 1.0 + k as f32;
        pool.add(
            Particle::new(
                [
                    feet[0] + across[0] * 0.3,
                    feet[1] + 0.05,
                    feet[2] + across[2] * 0.3,
                ],
                [back[0] * kf + across[0], 0.8, back[2] * kf + across[2]],
                0.5,
                0.13,
                if k == 0 { DUST } else { DUST_DARK },
            )
            .gravity(-0.3)
            .drag(3.5),
        );
    }
}

/// Ten glowing motes in `rgb` from a skill button model at `at`, turned by `t` (seconds) so presses differ.
pub fn skill_burst(pool: &mut Pool, at: V3, rgb: [u8; 3], t: f32) {
    for k in 0..10 {
        let a = k as f32 * 0.628 + t * 3.0;
        pool.add(
            Particle::new(
                at,
                [a.cos() * 1.6, 2.4 + (k % 3) as f32 * 0.6, a.sin() * 1.6],
                0.7,
                0.12,
                rgb,
            )
            .gravity(5.0)
            .drag(1.5)
            .glow(),
        );
    }
}
