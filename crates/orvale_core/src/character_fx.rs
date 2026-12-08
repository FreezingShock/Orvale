//! The dwarf's dust and spark effects, as particle specs. The engine turns each spec into one of its own particles
//! (`terrane_app`'s `From<Spec> for Particle`), so this module needs no graphics. Positions and speeds are in blocks,
//! as the engine uses them. `spin` is the caller's counter: it spreads the particles without a random source, so a
//! capture repeats exactly.
use crate::theme;

/// Dust colours: the light and the shaded grain, alternated.
pub const DUST: [u8; 3] = [0xC9, 0xB8, 0x9A];
pub const DUST_DARK: [u8; 3] = [0xA8, 0x96, 0x7E];

/// One particle as the game wants it. The engine's `Particle` has the same fields.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spec {
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    /// Seconds left, and the seconds it started with.
    pub life: f32,
    pub max: f32,
    /// Edge length in blocks at birth.
    pub size: f32,
    pub rgb: [u8; 3],
    pub gravity: f32,
    pub drag: f32,
    pub glow: bool,
}

/// A spread of `n` unit directions around the up axis, turned a little each call.
pub fn ring(spin: &mut u32, n: usize) -> Vec<[f32; 3]> {
    *spin = spin.wrapping_add(1);
    let turn = *spin as f32 * 0.618;
    (0..n)
        .map(|i| {
            let a = turn + i as f32 / n as f32 * std::f32::consts::TAU;
            [a.cos(), 0.0, a.sin()]
        })
        .collect()
}

/// A puff of `n` dust grains around `at`, spreading out at `speed` and rising at `up` (both in blocks per second).
pub fn dust(spin: &mut u32, at: [f32; 3], n: usize, speed: f32, up: f32, size: f32) -> Vec<Spec> {
    ring(spin, n)
        .into_iter()
        .enumerate()
        .map(|(i, d)| {
            let jitter = 0.7 + 0.3 * ((i * 7 % 5) as f32 / 4.0);
            Spec {
                pos: [
                    at[0] + d[0] * 0.25,
                    at[1] + d[1] * 0.25 + 0.05,
                    at[2] + d[2] * 0.25,
                ],
                vel: [
                    d[0] * speed * jitter,
                    d[1] * speed * jitter + up * jitter,
                    d[2] * speed * jitter,
                ],
                life: 0.55 * jitter,
                max: 0.55 * jitter,
                size,
                rgb: if i % 2 == 0 { DUST } else { DUST_DARK },
                gravity: -0.6,
                drag: 4.0,
                glow: false,
            }
        })
        .collect()
}

/// `n` green motes that rise from `at`: a crop moved on by fertilizer. Two greens, alternated, and no glow.
pub fn sprout(spin: &mut u32, at: [f32; 3], n: usize) -> Vec<Spec> {
    ring(spin, n)
        .into_iter()
        .enumerate()
        .map(|(i, d)| Spec {
            pos: [at[0] + d[0] * 0.3, at[1] + 0.1, at[2] + d[2] * 0.3],
            vel: [d[0] * 0.5, 1.1 + (i % 3) as f32 * 0.35, d[2] * 0.5],
            life: 0.8,
            max: 0.8,
            size: 0.07,
            rgb: if i % 2 == 0 {
                [0x6F, 0xB4, 0x4C]
            } else {
                [0xC4, 0xEA, 0x82]
            },
            gravity: -0.3,
            drag: 1.5,
            glow: false,
        })
        .collect()
}

/// `n` glowing sparks thrown out from `at` (a landing, a hard stop).
pub fn sparks(spin: &mut u32, at: [f32; 3], n: usize) -> Vec<Spec> {
    ring(spin, n)
        .into_iter()
        .enumerate()
        .map(|(i, d)| Spec {
            pos: at,
            vel: [
                d[0] * 4.2,
                d[1] * 4.2 + (0.6 + (i % 3) as f32 * 0.5),
                d[2] * 4.2,
            ],
            life: 0.45,
            max: 0.45,
            size: 0.09,
            rgb: if i % 2 == 0 {
                theme::EMBER
            } else {
                theme::GLOW
            },
            gravity: 6.0,
            drag: 3.0,
            glow: true,
        })
        .collect()
}
