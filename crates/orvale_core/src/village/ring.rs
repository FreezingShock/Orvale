//! The meadow ring round the village (21 Dec 2026): the flat ground between the last houses and the forest, 41 to 54
//! blocks out, was bare. Four meadow parcels, one in each quarter between the roads: low turf mounds, worn paths, a low
//! boundary (a hedge in the north-west and south-east, a dry-stone wall in the other two) with openings, and hay bales.
//! Grass and flowers come from `placement` (the village meadow), lone trees from `tree_spots`.
//!
//! The hedges, walls and mound flowers are state blocks, so they show at full detail only; mounds and hay bales are
//! plain blocks. Walls, hedges and mounds keep off the roads that leave the village.
use super::*;
use terrane_core::terrain::grass_for;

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

/// Whether a low mound of turf swells out of the meadow at (`x`, `z`): soft blobs, one block high, off the roads, the
/// paths and the boundary.
fn mound(x: i32, z: i32, seed: u64) -> bool {
    let r = ((x * x + z * z) as f32).sqrt();
    (INNER + 1.0..=OUTER).contains(&r)
        && !on_a_road(x, z, seed, ROAD_CLEAR)
        && !path(x, z, seed)
        && (r - edge_at(x, z, seed)).abs() > 2.0
        && fbm(
            seed ^ salt::VILLAGE_CAIRN,
            x as f32 * 0.13,
            z as f32 * 0.13 + 57.0,
            2,
        ) > 0.62
}

/// The meadow's worn paths, as ground: each road out carries on as a winding track past the gate, and a footpath
/// loops through the meadow inside the boundary.
pub(super) fn path(x: i32, z: i32, seed: u64) -> bool {
    let (fx, fz) = (x as f32, z as f32);
    let r = (fx * fx + fz * fz).sqrt();
    if !(INNER - 2.0..=OUTER + 2.0).contains(&r) || !flowers_grow(seed) {
        return false;
    }
    let wob = |k: f32| (fbm(seed ^ salt::VILLAGE_WOBBLE, fx * 0.09 + k, fz * 0.09, 2) - 0.5) * 7.0;
    let mut on = (r - 44.0 - wob(19.0)).abs() <= 0.8;
    for_exits(seed, |a| {
        let (c, s) = (a.cos(), a.sin());
        on |= fx * c + fz * s > 0.0 && (fx * s - fz * c - wob(3.0)).abs() <= 1.2;
    });
    on
}

pub(super) fn block(dx: i32, dy: i32, dz: i32, seed: u64) -> Option<B> {
    if !(1..=2).contains(&dy) || !flowers_grow(seed) {
        return None;
    }
    let bale = BALES.iter().any(|&(bx, bz)| {
        let (x, z) = (dx - bx, dz - bz);
        let base = dy == 1 && (0..=1).contains(&x) && z == 0;
        let top = dy == 2 && x == 0 && z == 0;
        (base || top) && !on_a_road(dx, dz, seed, ROAD_CLEAR)
    });
    if bale {
        return Some(B::Thatch);
    }
    (dy == 1 && mound(dx, dz, seed)).then(|| grass_for(terrane_core::terrain::spawn_biome(seed)))
}

pub(super) fn state(dx: i32, dy: i32, dz: i32, seed: u64) -> Option<BlockId> {
    if !(1..=2).contains(&dy) {
        return None;
    }
    let r = ((dx * dx + dz * dz) as f32).sqrt();
    if !(INNER..=OUTER).contains(&r) || on_a_road(dx, dz, seed, ROAD_CLEAR) {
        return None;
    }
    if block(dx, dy, dz, seed).is_some() {
        return None;
    }
    if dy == 1 && boundary(dx, dz, seed) {
        // North-west and south-east are hedged, the other two quarters walled.
        return Some(if (dx < 0) == (dz < 0) {
            leaf_of(seed, dx, dz, 0.4) as BlockId
        } else {
            plaza::wall_block(rand(seed ^ salt::VILLAGE_STONE_EDGE, dx, dz) < 0.4)
        });
    }
    // The ground plants of the meadow come from `placement`; only the mounds' tops are planted here.
    (dy == 2
        && mound(dx, dz, seed)
        && rand(seed ^ salt::VILLAGE_ROCK, dx * 5 + 1, dz * 11 + 7) < 0.6)
        .then(|| plaza::planting(seed, dx, dz, false))
        .flatten()
}
