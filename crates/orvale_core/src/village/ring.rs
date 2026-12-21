//! The meadow ring round the village (21 Dec 2026): the flat ground between the last houses and the forest, 41 to 54
//! blocks out, was bare. Four meadow parcels, one in each quarter between the roads: flower drifts inside, a low
//! boundary (a hedge in the north-west and south-east, a dry-stone wall in the other two) with openings, hay bales, and
//! a thinner scatter of long grass past the boundary. Lone trees (`tree_spots`) stand among them.
//!
//! The plants, hedges and walls are state blocks, so they show at full detail only; the hay bales are plain blocks.
//! Every piece keeps off the roads that leave the village, whatever bearing a world trail arrives on.
use super::*;

const INNER: f32 = 41.0;
/// The boundary's mean radius; it wanders by up to `WANDER`.
const EDGE: f32 = 48.0;
const WANDER: f32 = 1.5;
pub(super) const OUTER: f32 = 54.0;
/// Half width kept clear along each road out.
const ROAD_CLEAR: f32 = 4.0;

/// Whether (`x`, `z`) lies within `clear` blocks of a road leaving the village.
pub(super) fn on_a_road(x: i32, z: i32, seed: u64, clear: f32) -> bool {
    let (x, z) = (x as f32, z as f32);
    let mut near = false;
    for_exits(seed, |a| {
        let (c, s) = (a.cos(), a.sin());
        near |= x * c + z * s > 0.0 && (x * s - z * c).abs() <= clear;
    });
    near
}

/// Whether the biome grows meadow flowers: not on sand or snow.
fn flowers_grow(seed: u64) -> bool {
    verge_for(terrane_core::terrain::spawn_biome(seed)).is_none()
}

fn edge_at(x: i32, z: i32, seed: u64) -> f32 {
    EDGE + (fbm(
        seed ^ salt::VILLAGE_WOBBLE,
        x as f32 * 0.11,
        z as f32 * 0.11,
        2,
    ) - 0.5)
        * 2.0
        * WANDER
}

/// Whether the boundary stands on (`x`, `z`): the cells just inside its radius that touch the outside, by a side or a
/// corner, so the line joins side to side (walls do not connect diagonally). Broken in long openings by the noise.
fn boundary(x: i32, z: i32, seed: u64) -> bool {
    let outside = |x: i32, z: i32| ((x * x + z * z) as f32).sqrt() > edge_at(x, z, seed);
    !outside(x, z)
        && (-1..=1).any(|a| (-1..=1).any(|b| outside(x + a, z + b)))
        && fbm(
            seed ^ salt::VILLAGE_ROCK,
            x as f32 * 0.07 + 31.0,
            z as f32 * 0.07,
            2,
        ) > 0.36
}

/// Hay bales: a small stack in each quarter, inside the boundary.
const BALES: [(i32, i32); 4] = [(-31, -30), (33, -27), (-28, 33), (31, 31)];

pub(super) fn block(dx: i32, dy: i32, dz: i32, seed: u64) -> Option<B> {
    if !(1..=2).contains(&dy) || !flowers_grow(seed) {
        return None;
    }
    BALES
        .iter()
        .any(|&(bx, bz)| {
            let (x, z) = (dx - bx, dz - bz);
            let base = dy == 1 && (0..=1).contains(&x) && z == 0;
            let top = dy == 2 && x == 0 && z == 0;
            (base || top) && !on_a_road(dx, dz, seed, ROAD_CLEAR)
        })
        .then_some(B::Thatch)
}

pub(super) fn state(dx: i32, dy: i32, dz: i32, seed: u64) -> Option<BlockId> {
    if dy != 1 {
        return None;
    }
    let r = ((dx * dx + dz * dz) as f32).sqrt();
    if !(INNER..=OUTER).contains(&r) || on_a_road(dx, dz, seed, ROAD_CLEAR) {
        return None;
    }
    if block(dx, dy, dz, seed).is_some() {
        return None;
    }
    if boundary(dx, dz, seed) {
        // North-west and south-east are hedged, the other two quarters walled.
        return Some(if (dx < 0) == (dz < 0) {
            leaf_of(seed, dx, dz, 0.4) as BlockId
        } else {
            plaza::wall_block(rand(seed ^ salt::VILLAGE_STONE_EDGE, dx, dz) < 0.4)
        });
    }
    if !flowers_grow(seed) {
        return None;
    }
    // Drifts: thick inside the boundary, thin past it.
    let drift = fbm(
        seed ^ salt::VILLAGE_CAIRN,
        dx as f32 * 0.14,
        dz as f32 * 0.14,
        2,
    );
    let roll = rand(seed ^ salt::VILLAGE_ROCK, dx * 5 + 1, dz * 11 + 7);
    let inside = r < edge_at(dx, dz, seed);
    let planted = if inside {
        drift > 0.45 && roll < 0.55
    } else {
        drift > 0.52 && roll < 0.3
    };
    if !planted {
        return None;
    }
    plaza::planting(seed, dx, dz, false)
}
