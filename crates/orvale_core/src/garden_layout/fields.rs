//! Fields: warped Voronoi cells in three sizes, their kinds and contents, and the winding avenue.
use super::*;

/// What a plot is planted with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Plot {
    Ready(Crop),
    Orchard,
    /// A cherry bush field (18 Dec 2026): rows of bushes at every growth stage, mostly ripe.
    Cherry,
    Wild,
    Rare,
    Sunflower,
    Stubble,
    Meadow,
}

pub(super) const FIELD: f64 = 38.0;

/// The field (a warped Voronoi cell about 38 blocks across) a point is in: its id, the distance to its seed point and
/// the distances to the nearest two seeds, which give the distance to the field's edge.
pub(super) struct FieldAt {
    /// Width of the field's cell: 24, 38 or 54.
    pub(super) scale: f64,
    pub(super) id: (i32, i32),
    pub(super) seed: (f64, f64),
    pub(super) edge: f64,
}

pub(super) fn field_at(x: i32, z: i32) -> FieldAt {
    let (fx, fz) = (x as f64, z as f64);
    let wx = fx + 32.0 * (vnoise(fx / 48.0, fz / 48.0, 20) - 0.5);
    let wz = fz + 32.0 * (vnoise(fx / 48.0, fz / 48.0, 21) - 0.5);
    // Three field sizes in broad patches of land: small plots, ordinary fields and big open fields. Where the patches
    // meet there is a hedgerow path.
    let m = vnoise(fx / 110.0, fz / 110.0, 40);
    let (field, tag) = if m > 0.58 {
        (24.0, 1)
    } else if m < 0.36 {
        (54.0, 2)
    } else {
        (FIELD, 0)
    };
    let seam = (m - 0.58).abs().min((m - 0.36).abs()) < 0.012;
    let (ci, cj) = ((wx / field).floor() as i32, (wz / field).floor() as i32);
    let (mut f1, mut f2) = (f64::MAX, f64::MAX);
    let (mut id, mut seed) = ((0, 0), (0.0, 0.0));
    for di in -1..=1 {
        for dj in -1..=1 {
            let (i, j) = (ci + di, cj + dj);
            let sx = (i as f64 + 0.15 + 0.7 * lattice(i, j, 23 + tag * 100)) * field;
            let sz = (j as f64 + 0.15 + 0.7 * lattice(i, j, 24 + tag * 100)) * field;
            let d = ((wx - sx) * (wx - sx) + (wz - sz) * (wz - sz)).sqrt();
            if d < f1 {
                f2 = f1;
                f1 = d;
                id = (i + tag as i32 * 1000, j);
                seed = (sx, sz);
            } else if d < f2 {
                f2 = d;
            }
        }
    }
    FieldAt {
        scale: field,
        id,
        seed,
        edge: if seam { 0.0 } else { (f2 - f1) * 0.5 },
    }
}

/// What a field is planted with, from its distance to the centre of the island (with some noise, so the tiers have
/// ragged borders).
pub(super) fn field_kind(id: (i32, i32), seed: (f64, f64)) -> Plot {
    let r = (seed.0 * seed.0 + seed.1 * seed.1).sqrt() + 30.0 * (lattice(id.0, id.1, 25) - 0.5);
    let v = hash(id.0, id.1, 29) % 100;
    let crop = Crop::ALL[(hash(id.0, id.1, 26) % Crop::ALL.len() as u64) as usize];
    if r <= 58.0 {
        match v {
            0..=63 => Plot::Ready(crop),
            64..=79 => Plot::Sunflower,
            _ => Plot::Ready(crop),
        }
    } else if r <= 98.0 {
        match v {
            0..=27 => Plot::Orchard,
            28..=51 => Plot::Cherry,
            52..=75 => Plot::Meadow,
            76..=89 => Plot::Ready(crop),
            _ => Plot::Sunflower,
        }
    } else if r <= 138.0 {
        if v < 70 {
            Plot::Wild
        } else {
            Plot::Meadow
        }
    } else if v < 82 {
        Plot::Rare
    } else {
        Plot::Ready(crop)
    }
}

pub(super) fn plot_zone(p: Plot) -> Zone {
    match p {
        Plot::Ready(_) => Zone::HearthRows,
        Plot::Orchard | Plot::Cherry | Plot::Meadow => Zone::OrchardTerrace,
        Plot::Sunflower | Plot::Stubble => Zone::Fallow,
        Plot::Wild => Zone::Wildmeadow,
        Plot::Rare => Zone::RareBeds,
    }
}

/// Whether (`px`, `pz`) is on a channel row of field `f` and clear of the island's edge, the avenue, buildings and
/// the field's margin (two blocks wider than the crops need, so a channel never ends against a path).
fn on_row(f: &FieldAt, along_x: bool, shift: i32, px: i32, pz: i32) -> bool {
    let u = if along_x { pz } else { px };
    if (u + shift).rem_euclid(9) != 4 {
        return false;
    }
    let g = field_at(px, pz);
    // In the same field's rows, past its path and verge.
    // (Not under the wild coast band, which replaces field cells.)
    R_ISLAND - edge_r(px, pz) >= 38.5
        && lift(px, pz) < 0.2
        && !(pz < ENTRY[1] && pz > -140 && (px as f64 - avenue_x(pz)).abs() <= 1.6)
        && !BUILDINGS
            .iter()
            .any(|b| dist(px - b.x, pz - b.z) < b.r + 5.0)
        && g.id == f.id
        && g.edge >= (3.6 * (g.scale / 38.0).clamp(0.6, 1.4)).max(2.3) + 1.5
}

/// Fewest channel cells in a row: a shorter stub would be a stray bit of ditch, so it is not dug at all.
const MIN_RUN: i32 = 8;

/// Whether (`px`, `pz`) holds a channel: on a row, and part of a run of at least `MIN_RUN` cells along it.
pub(super) fn channel_at(f: &FieldAt, along_x: bool, shift: i32, px: i32, pz: i32) -> bool {
    if !on_row(f, along_x, shift, px, pz) {
        return false;
    }
    let step = |k: i32| if along_x { (px + k, pz) } else { (px, pz + k) };
    let reach = |dir: i32| {
        (1..MIN_RUN)
            .take_while(|&k| {
                let (qx, qz) = step(dir * k);
                on_row(f, along_x, shift, qx, qz)
            })
            .count() as i32
    };
    1 + reach(1) + reach(-1) >= MIN_RUN
}

/// Whether a channel row of this same field lies within 4 blocks of (`x`, `z`) across the rows (the hydration reach).
fn watered(f: &FieldAt, along_x: bool, shift: i32, x: i32, z: i32) -> bool {
    (-4..=4).any(|d| {
        let (px, pz) = if along_x { (x, z + d) } else { (x + d, z) };
        channel_at(f, along_x, shift, px, pz)
    })
}

/// Ground out of reach of the field's channels: not tilled, but grassed over with flowers and tall grass, so no
/// plot has bare soil.
fn bare_edge(x: i32, z: i32, h: u64) -> (Cell, Cell) {
    (Cell::Hook(&GARDEN_TURF), palette::verge_plant(x, z, h, 55))
}

/// The ground block and the thing above it inside a field. Crop fields have a water channel every 9th row, so every
/// row is within the hydration radius, and the rows run along x or z depending on the field.
pub(super) fn field_cells(p: Plot, f: &FieldAt, x: i32, z: i32) -> (Cell, Cell) {
    let h = hash(x, z, 2);
    let along_x = hash(f.id.0, f.id.1, 27) & 1 == 0;
    let shift = (hash(f.id.0, f.id.1, 28) % 9) as i32;
    let u = if along_x { z } else { x };
    let channel = channel_at(f, along_x, shift, x, z);
    match p {
        Plot::Ready(_) | Plot::Rare if channel => {
            let hook = if along_x {
                &IRRIGATION_CHANNEL
            } else {
                &IRRIGATION_CHANNEL_Z
            };
            (Cell::Hook(hook), Cell::Air)
        }
        Plot::Ready(_) if !watered(f, along_x, shift, x, z) => bare_edge(x, z, h),
        Plot::Ready(c) => {
            let above = Cell::Crop(c, crops::RIPE);
            (Cell::Block("wet_tilled_dirt"), above)
        }
        Plot::Rare if !watered(f, along_x, shift, x, z) => bare_edge(x, z, h),
        Plot::Rare => {
            let crop = if (x + z) % 2 == 0 {
                &GILDED_MAIZE
            } else {
                &FROSTBLOOM
            };
            (Cell::Block("wet_tilled_dirt"), Cell::Hook(crop))
        }
        Plot::Orchard => {
            let above = match h % 90 {
                2..=7 => Cell::Hook(&BERRY_BUSH),
                8..=15 => Cell::Block("sunflower"),
                16..=30 => palette::flower(x, z, h),
                31..=34 => Cell::Block("fern"),
                35..=60 => palette::drift(x, z, h),
                _ => Cell::Air,
            };
            (Cell::Hook(&GARDEN_TURF), above)
        }
        Plot::Cherry => {
            // Rows of bushes one block apart (a single-block aisle between rows), a bush every other block along a row, on turf;
            // clear aisles, with a wild verge at the edge. Most bushes are ripe; every stage shows (stage XP and picking).
            let v = if along_x { x } else { z };
            let row = (u + shift).rem_euclid(2) == 0 && v.rem_euclid(2) == 0;
            let above = if row {
                let r = hash(x, z, 31) % 100;
                let stage = match r {
                    0..=7 => 0,
                    8..=19 => 1,
                    20..=39 => 2,
                    _ => 3,
                };
                Cell::Block(crate::cherry_bush::STAGES[stage])
            } else if f.edge < 3.0 {
                // The wild verge round the field's edge keeps its grass and flowers; the aisles inside stay clear.
                match h % 40 {
                    0..=2 => Cell::Block("sunflower"),
                    3..=8 => Cell::Block("tall_grass"),
                    9..=14 => palette::flower(x, z, h),
                    _ => Cell::Air,
                }
            } else {
                palette::drift(x, z, h)
            };
            (Cell::Hook(&GARDEN_TURF), above)
        }
        Plot::Sunflower => {
            let above = if h % 8 != 0 {
                Cell::Block("sunflower")
            } else {
                Cell::Air
            };
            (Cell::Hook(&GARDEN_SOIL), above)
        }
        Plot::Stubble => {
            let above = match h % 41 {
                0 => Cell::Hook(&SCARECROW),
                1..=3 => Cell::Block("hay_bale"),
                _ => Cell::Air,
            };
            let soil = if h % 5 == 0 {
                palette::bare_soil(x, z, h)
            } else {
                Cell::Block("tilled_dirt")
            };
            (soil, above)
        }
        Plot::Meadow => {
            let above = match h % 100 {
                0..=5 => Cell::Block("sunflower"),
                6..=11 => Cell::Block("bush"),
                12..=36 => Cell::Block("tall_grass"),
                37..=44 => Cell::Hook(&WILD_WEEDS),
                45..=58 => palette::flower(x, z, h),
                59..=62 => Cell::Block("fern"),
                _ => Cell::Air,
            };
            (Cell::Hook(&GARDEN_TURF), above)
        }
        Plot::Wild => {
            let above = match h % 100 {
                0..=2 => Cell::Hook(&WILD_STUMP),
                3..=5 => Cell::Hook(&WILD_BOULDER),
                6..=7 => Cell::Hook(&WILD_BRAMBLE),
                8..=9 => Cell::Block("sunflower"),
                10..=15 => Cell::Block("bush"),
                16..=45 => Cell::Hook(&WILD_WEEDS),
                _ => Cell::Air,
            };
            (palette::bare_soil(x, z, h), above)
        }
    }
}

/// The x of the winding main avenue at a given z: it leaves the entry straight, then meanders north.
pub(super) fn avenue_x(z: i32) -> f64 {
    let run = (ENTRY[1] - z) as f64;
    36.0 * (vnoise(z as f64 / 70.0, 0.5, 22) - 0.5) * sstep(10.0, 60.0, run)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nate, 18 Dec: cherry bushes grow in fields of their own. Somewhere on the island a cherry plot stands, and over the
    /// whole island its bushes are seen at every growth stage, most of them ripe.
    #[test]
    fn cherry_fields_stand_in_the_orchard_ring_with_bushes_at_every_stage() {
        let mut stages = [0u32; 4];
        let mut plots = std::collections::BTreeSet::new();
        for x in (-130..=130).step_by(2) {
            for z in (-130..=130).step_by(2) {
                let f = field_at(x, z);
                if field_kind(f.id, f.seed) != Plot::Cherry {
                    continue;
                }
                plots.insert(f.id);
                if let (_, Cell::Block(n)) = field_cells(Plot::Cherry, &f, x, z) {
                    if let Some(s) = crate::cherry_bush::STAGES.iter().position(|&b| b == n) {
                        stages[s] += 1;
                    }
                }
            }
        }
        assert!(plots.len() >= 3, "cherry fields: {plots:?}");
        assert!(stages.iter().all(|&n| n > 0), "{stages:?}");
        assert!(stages[3] > stages[0], "mostly ripe: {stages:?}");
    }
}
