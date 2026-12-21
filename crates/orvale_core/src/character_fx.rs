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

/// `n` small chips of `rgb` hopping off a work surface at `at` (shavings, scraps, splashes): a lighter shade among them.
pub fn chips(pool: &mut Pool, at: V3, rgb: [u8; 3], n: usize) {
    let light = shade(rgb, 5);
    for (i, d) in pool.ring(n).into_iter().enumerate() {
        let k = 0.6 + 0.4 * ((i * 7 % 5) as f32 / 4.0);
        pool.add(
            Particle::new(
                [at[0] + d[0] * 0.15, at[1], at[2] + d[2] * 0.15],
                [d[0] * 1.4 * k, 1.6 + 0.8 * k, d[2] * 1.4 * k],
                0.5 + 0.2 * k,
                [0.05, 0.07][i % 2],
                if i % 3 == 0 { light } else { rgb },
            )
            .gravity(12.0)
            .drag(1.5),
        );
    }
}

/// A slow curl of `n` smoke puffs rising from `at`: soft blue-grey, growing as it climbs (a smoker, a furnace's flue).
pub fn smoke(pool: &mut Pool, at: V3, n: usize) {
    for (i, d) in pool.ring(n).into_iter().enumerate() {
        let rgb = if i % 2 == 0 {
            [0x9A, 0x96, 0xA8]
        } else {
            [0xB8, 0xB2, 0xC2]
        };
        pool.add(
            Particle::new(
                [
                    at[0] + d[0] * 0.12,
                    at[1] + 0.1 * (i % 3) as f32,
                    at[2] + d[2] * 0.12,
                ],
                [d[0] * 0.15, 0.7 + 0.15 * (i % 3) as f32, d[2] * 0.15],
                1.6,
                0.16,
                rgb,
            )
            .gravity(-0.2)
            .drag(0.8),
        );
    }
}

/// Crumbs when food is shoved at the face: flecks flung down and out from the mouth and falling short, each in one of
/// the food's own colours (`palette`, from its model's pieces) with a darker and a lighter shade among them. `n` is how
/// many (a last bite throws more).
pub fn crumbs(pool: &mut Pool, at: V3, palette: &[[u8; 3]], n: usize) {
    if palette.is_empty() {
        return;
    }
    for (i, d) in pool.ring(n).into_iter().enumerate() {
        let rgb = palette[i % palette.len()];
        let tone = match (i / palette.len()) % 3 {
            0 => rgb,
            1 => shade(rgb, 3),
            _ => shade(rgb, 5),
        };
        let k = 0.5 + 0.5 * ((i * 5 % 4) as f32 / 3.0);
        pool.add(
            Particle::new(
                [at[0] + d[0] * 0.07, at[1], at[2] + d[2] * 0.07],
                [d[0] * 0.9 * k, 0.5 + 0.5 * k, d[2] * 0.9 * k],
                1.1 + 0.4 * k,
                [0.006, 0.008, 0.012][i % 3],
                tone,
            )
            .gravity(3.5)
            .drag(1.2)
            .view()
            .curve(terrane_core::particles::Curve::Hold),
        );
    }
}

/// A shade of `rgb` scaled by `num / 4` (3 darker, 5 lighter), kept off black and clear of overflow.
fn shade(rgb: [u8; 3], num: u16) -> [u8; 3] {
    rgb.map(|c| (c as u16 * num / 4).clamp(24, 255) as u8)
}

/// Debris when a block breaks: chunks in the block's own colour, a darker and a lighter shade among them, in three
/// sizes, thrown up and out from the cell and bouncing down with gravity; then a soft puff of the block's dust that
/// hangs a moment. It is the cue the break sound alone did not give.
pub fn debris(pool: &mut Pool, centre: V3, rgb: [u8; 3]) {
    let (dark, light, bright) = (shade(rgb, 3), shade(rgb, 5), shade(rgb, 6));
    for (i, d) in pool.ring(18).into_iter().enumerate() {
        let k = 0.6 + 0.4 * ((i * 7 % 5) as f32 / 4.0);
        let size = [0.11, 0.15, 0.19][i % 3];
        let tone = match i % 6 {
            0 => dark,
            2 => light,
            4 => bright,
            _ => rgb,
        };
        pool.add(
            Particle::new(
                [
                    centre[0] + d[0] * 0.32,
                    centre[1] + d[1] * 0.2,
                    centre[2] + d[2] * 0.32,
                ],
                [d[0] * 2.6 * k, 2.2 + 1.4 * k, d[2] * 2.6 * k],
                0.55 + 0.35 * k,
                size,
                tone,
            )
            .gravity(16.0)
            .drag(1.8)
            .curve(terrane_core::particles::Curve::Hold),
        );
    }
    for (i, d) in pool.ring(8).into_iter().enumerate() {
        pool.add(
            Particle::new(
                [centre[0] + d[0] * 0.2, centre[1], centre[2] + d[2] * 0.2],
                [d[0] * 0.9, 0.35 + (i % 3) as f32 * 0.15, d[2] * 0.9],
                0.7,
                0.2,
                light,
            )
            .gravity(-0.2)
            .drag(3.0)
            .opacity(0.55)
            .curve(terrane_core::particles::Curve::Puff),
        );
    }
}

/// A hard landing after a big fall: a wide ring of dust in the ground's own colour that rolls out low, and a few
/// chunks of the ground kicked up. `speed` is the landing speed in blocks per second; harder falls throw more.
pub fn impact(pool: &mut Pool, feet: V3, ground: [u8; 3], speed: f32) {
    let k = ((speed - 10.0) / 20.0).clamp(0.0, 1.0);
    let light = shade(ground, 5);
    for (i, d) in pool.ring(20 + (k * 16.0) as usize).into_iter().enumerate() {
        let j = 0.75 + 0.25 * ((i * 5 % 4) as f32 / 3.0);
        pool.add(
            Particle::new(
                [feet[0] + d[0] * 0.35, feet[1] + 0.06, feet[2] + d[2] * 0.35],
                [
                    d[0] * (4.0 + 3.0 * k) * j,
                    0.25 * j,
                    d[2] * (4.0 + 3.0 * k) * j,
                ],
                0.6 + 0.3 * k,
                0.18 + 0.06 * k,
                if i % 2 == 0 { light } else { DUST },
            )
            .gravity(-0.4)
            .drag(3.6)
            .opacity(0.8)
            .curve(terrane_core::particles::Curve::Puff),
        );
    }
    let dark = shade(ground, 3);
    for (i, d) in pool.ring(6 + (k * 6.0) as usize).into_iter().enumerate() {
        pool.add(
            Particle::new(
                [feet[0] + d[0] * 0.3, feet[1] + 0.1, feet[2] + d[2] * 0.3],
                [d[0] * 1.8, 2.8 + (i % 3) as f32 * 0.6, d[2] * 1.8],
                0.55,
                0.09,
                if i % 2 == 0 { ground } else { dark },
            )
            .gravity(16.0)
            .drag(1.5)
            .curve(terrane_core::particles::Curve::Hold),
        );
    }
}

/// A critical hit: a star of bright streaks out from `at`, a gold ring that opens flat around it, and embers that
/// drift up. Bigger and brighter than a plain hit's chips, so a crit reads at a glance.
pub fn crit_burst(pool: &mut Pool, at: V3) {
    for (i, d) in pool.ring(14).into_iter().enumerate() {
        let up = (i % 4) as f32 * 0.9 - 0.9;
        pool.add(
            Particle::new(
                at,
                [d[0] * 6.5, up * 2.0, d[2] * 6.5],
                0.3,
                0.06,
                theme::GLOW,
            )
            .fade_to(theme::EMBER)
            .gravity(2.0)
            .drag(4.0)
            .glow()
            .streak(0.05),
        );
    }
    for d in pool.ring(16) {
        pool.add(
            Particle::new(at, [d[0] * 3.2, 0.0, d[2] * 3.2], 0.35, 0.07, theme::EMBER)
                .drag(5.0)
                .glow(),
        );
    }
    for (i, d) in pool.ring(6).into_iter().enumerate() {
        pool.add(
            Particle::new(
                at,
                [d[0] * 0.6, 1.2 + (i % 3) as f32 * 0.4, d[2] * 0.6],
                0.9,
                0.06,
                theme::EMBER,
            )
            .fade_to(theme::GLOW)
            .gravity(-0.6)
            .drag(1.2)
            .glow(),
        );
    }
}

/// A skill level up: motes in the skill's colour that climb in a spiral around the body from the feet to above the
/// head, with gold glints among them. `t` turns the spiral so two level ups differ.
pub fn level_up(pool: &mut Pool, feet: V3, rgb: [u8; 3], t: f32) {
    for k in 0..56 {
        let a = k as f32 * 0.45 + t * 2.0;
        let r = 0.7 - k as f32 * 0.006;
        pool.add(
            Particle::new(
                [feet[0] + a.cos() * r, feet[1] + 0.1, feet[2] + a.sin() * r],
                [-a.sin() * 1.4, 2.6, a.cos() * 1.4],
                1.0,
                if k % 4 == 0 { 0.08 } else { 0.11 },
                if k % 4 == 0 { theme::GLOW } else { rgb },
            )
            .gravity(0.6)
            .drag(0.8)
            .glow()
            .delay(k as f32 * 0.009),
        );
    }
}

/// One footprint pressed into soft ground (sand, snow): two small patches in a darker shade of the ground, sunk so only a sliver shows above it,, set beside
/// the step on `side` (+1 right foot, -1 left) across `facing`, that sit still and fade away over a few seconds.
pub fn footprint(pool: &mut Pool, feet: V3, facing: V3, ground: [u8; 3], side: f32) {
    let l = (facing[0] * facing[0] + facing[2] * facing[2])
        .sqrt()
        .max(1e-4);
    let (fx, fz) = (facing[0] / l, facing[2] / l);
    let (rx, rz) = (-fz * side * 0.14, fx * side * 0.14);
    let dent = shade(ground, 3);
    for (along, size) in [(0.07, 0.13), (-0.08, 0.11)] {
        pool.add(
            Particle::new(
                [
                    feet[0] + rx + fx * along,
                    feet[1] - size * 0.5 + 0.006,
                    feet[2] + rz + fz * along,
                ],
                [0.0; 3],
                FOOTPRINT_LIFE,
                size,
                dent,
            )
            .opacity(0.7)
            .curve(terrane_core::particles::Curve::Hold),
        );
    }
}

/// Seconds a footprint lasts before it has faded out.
pub const FOOTPRINT_LIFE: f32 = 6.0;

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
