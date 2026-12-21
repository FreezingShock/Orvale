//! What breaking a crop shows and sounds like, and the tell that a crop is ripe. A small burst of the plant's leaf and
//! seed bits, and a faint gold sparkle that rises off ripe crops near the player. (The "+37" count is the pickup
//! streak, `hud/streak.rs` in the app.)
//!
//! Everything is on the one particle system (`terrane_core::particles`) and kept small: a field is cut thousands of
//! times, so the burst is a dozen specks, never a shower. `sample` is pure: it asks the world through a closure.
//! Toggle: `TERRANE_CROP_FX=off` (read by the app).
use terrane_core::block::BlockId;
use terrane_core::particles::{hash, Curve, Particle, Pool};

/// A world position in blocks.
pub type V3 = [f32; 3];

/// Hand freeze on the stroke that cuts a ripe crop, in seconds (about two frames at 60 Hz).
pub const RIPE_STOP: f32 = 0.032;
/// Pale gold of a ripe seed head and of the ripe sparkle.
pub const SEED_GOLD: [u8; 3] = [0xF0, 0xD0, 0x78];
/// The ripe sparkle's colour: lighter than the seed gold, so it reads against golden wheat.
pub const GLINT: [u8; 3] = [0xFF, 0xF0, 0xB0];
/// Cooler seed tone of a young plant.
pub const SEED_GREEN: [u8; 3] = [0xB8, 0xE0, 0x7C];

/// Whether crop feel is on: the burst, hit-stop, sparkle, cut sound and the drop stream. Read once from
/// `TERRANE_CROP_FX` (`off` turns all of it off, for an A/B against the plain game).
pub fn enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_CROP_FX").map_or(true, |v| v != "off"))
}

/// Whether `id` is a ripe crop or a ripe cherry bush.
pub fn is_ripe(id: BlockId) -> bool {
    crate::farming::crop_of(id).is_some_and(|(_, s)| s >= crate::crops::RIPE)
        || crate::cherry_bush::stage_of(id).is_some_and(|s| s >= crate::cherry_bush::RIPE)
}

/// Whether `id` is a plant this module dresses (any crop stage, or a cherry bush).
pub fn is_crop(id: BlockId) -> bool {
    crate::farming::crop_of(id).is_some() || crate::cherry_bush::stage_of(id).is_some()
}

fn shade(rgb: [u8; 3], num: u16) -> [u8; 3] {
    rgb.map(|c| (c as u16 * num / 4).clamp(24, 255) as u8)
}

/// The burst of a cut crop at `centre`: leaf bits in `leaf` (the block's colour) and seed specks, thrown up and out
/// and falling quickly. A ripe crop adds a few bright seeds and a faint pop ring. Fourteen particles at most.
pub fn burst(pool: &mut Pool, centre: V3, leaf: [u8; 3], ripe: bool) {
    let seed = if ripe { SEED_GOLD } else { SEED_GREEN };
    let n = if ripe { 8 } else { 5 };
    for (i, d) in pool.ring(n).into_iter().enumerate() {
        let k = 0.6 + 0.4 * ((i * 7 % 5) as f32 / 4.0);
        let tone = if i % 2 == 0 { leaf } else { shade(leaf, 5) };
        pool.add(
            Particle::new(
                [
                    centre[0] + d[0] * 0.15,
                    centre[1] - 0.1,
                    centre[2] + d[2] * 0.15,
                ],
                [d[0] * 1.5 * k, 1.8 + 0.9 * k, d[2] * 1.5 * k],
                0.5 + 0.25 * k,
                [0.07, 0.1][i % 2],
                tone,
            )
            .gravity(11.0)
            .drag(2.2)
            .curve(Curve::Hold),
        );
    }
    for (i, d) in pool.ring(if ripe { 6 } else { 3 }).into_iter().enumerate() {
        let k = 0.55 + 0.45 * ((i * 5 % 4) as f32 / 3.0);
        pool.add(
            Particle::new(
                [centre[0], centre[1] + 0.05, centre[2]],
                [d[0] * 1.1 * k, 2.4 + 0.8 * k, d[2] * 1.1 * k],
                0.45 + 0.2 * k,
                0.05,
                seed,
            )
            .gravity(9.0)
            .drag(1.6)
            .glow()
            .curve(Curve::Shrink),
        );
    }
}

/// One sparkle that lifts off a ripe crop at `at` and fades: pale gold-white, glowing, slow (1.3 s, 0.1 block; the first
/// version, 0.06 block and 0.9 s, was hard to spot on a PC run).
pub fn ripe_glint(pool: &mut Pool, at: V3, spin: u32) {
    let a = hash(spin, 0, 1) * std::f32::consts::TAU;
    pool.add(
        Particle::new(
            [at[0] + a.cos() * 0.18, at[1], at[2] + a.sin() * 0.18],
            [0.0, 0.45, 0.0],
            1.3,
            0.1,
            GLINT,
        )
        .gravity(-0.05)
        .drag(1.0)
        .glow()
        .curve(Curve::Puff),
    );
}

/// Candidate cells tried per `sample` call, and the most sparkles one call returns.
pub const TRIES: u32 = 72;
pub const MAX_FOUND: usize = 4;
/// The ring round the player a candidate is picked in, in blocks, and its height band round the eye.
const NEAR: f32 = 1.5;
const FAR: f32 = 11.0;
/// Looks for ripe crops round `eye`. `get(x, y, z)` is the world's block. Pushes up to `MAX_FOUND` sparkle spots
/// (the crop's cell centre, a little over its top) into `out` (cleared first). Cells are drawn in front of the
/// player (about 50 degrees either side of `yaw`) from just below the eye to two blocks under it, where crops stand.
pub fn sample(
    mut get: impl FnMut(i32, i32, i32) -> BlockId,
    eye: V3,
    yaw: f32,
    tick: u32,
    out: &mut Vec<V3>,
) {
    out.clear();
    for i in 0..TRIES {
        if out.len() >= MAX_FOUND {
            break;
        }
        let r = |k: u32| hash(tick, i, k);
        let a = yaw + (r(1) * 2.0 - 1.0) * 0.9;
        let d = NEAR + (FAR - NEAR) * r(2).powf(1.3);
        let x = (eye[0] + a.cos() * d).floor() as i32;
        let z = (eye[2] + a.sin() * d).floor() as i32;
        let y = (eye[1] - 2.6 + r(3) * 3.0).floor() as i32;
        if is_ripe(get(x, y, z)) {
            out.push([x as f32 + 0.5, y as f32 + 0.75, z as f32 + 0.5]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_burst_is_small() {
        let mut p = Pool::with_cap(900);
        burst(&mut p, [0.0; 3], [90, 160, 60], true);
        assert!(p.len() <= 16, "{}", p.len());
        let mut q = Pool::with_cap(900);
        burst(&mut q, [0.0; 3], [90, 160, 60], false);
        assert!(q.len() < p.len());
    }

    #[test]
    fn sample_finds_nothing_in_empty_air() {
        let mut out = vec![[0.0; 3]];
        sample(|_, _, _| 0, [0.0, 70.0, 0.0], 0.0, 1, &mut out);
        assert!(out.is_empty());
    }

    #[test]
    fn sample_finds_ripe_crops_in_a_field() {
        let ripe = crate::farming::crop_block(crate::crops::Crop::Wheat, crate::crops::RIPE)
            .expect("ripe wheat block");
        let mut found = 0;
        for tick in 0..40 {
            let mut out = Vec::new();
            sample(
                |_, y, _| if y == 68 { ripe } else { 0 },
                [0.0, 70.0, 0.0],
                0.0,
                tick,
                &mut out,
            );
            assert!(out.len() <= MAX_FOUND);
            found += out.len();
        }
        assert!(found > 0);
    }
}
