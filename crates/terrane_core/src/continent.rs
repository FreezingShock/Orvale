//! The continent layout: a second way to shape the world, on with `TERRANE_CONTINENTS=on` (off by default while it is
//! being judged; docs/engine/WORLDGEN.md, "Continents").
//!
//! Continents sit one per big grid cell with open ocean between them. On the land: a coastal plain rising inland, long
//! mountain ranges with jagged ridged crests, raised plateaus with cliff edges, broad valleys cut through the high
//! ground, and calderas (a ring of high rim round a flat floor, opened by two gaps). Climate reads latitude (north is
//! cold), distance from the coast and the rain shadow of a range to the west. Every value is a pure function of
//! (seed, x, z), so chunk load order cannot change it.
use crate::{
    landform::{self, Climate},
    noise::*,
    salt, SEA,
};

/// Whether the continent layout is on. Read once; it changes the world, so it is part of the gen cache key.
pub fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("TERRANE_CONTINENTS").is_some_and(|v| v == "on"))
}

/// Side of the cell that holds one continent, in blocks.
const CELL: f32 = 7000.0;
/// Share of cells away from the origin that hold a continent.
const PRESENT: f32 = 0.85;
/// Latitude cycle: north to south from one cold belt to the next, in blocks.
const LATITUDE_PERIOD: f32 = 14000.0;
/// Side of the cell that may hold one caldera.
const CALDERA_CELL: f32 = 1700.0;
const CALDERA_CHANCE: f32 = 0.45;
/// Largest distance from its centre, in radii, at which a caldera shapes the ground.
const CALDERA_REACH: f32 = 1.8;

/// Coordinates bent twice: broad bays and capes, then a ragged coastline.
fn warped(seed: u64, x: f32, z: f32) -> (f32, f32) {
    let broad = |s: u64| (fbm(seed ^ s, x * 0.0007, z * 0.0007, 2) - 0.5) * 1700.0;
    let fine = |s: u64| (fbm(seed ^ s, x * 0.004, z * 0.004, 3) - 0.5) * 260.0;
    (
        x + broad(salt::CONT_WARP_X) + fine(salt::CONT_EDGE_X),
        z + broad(salt::CONT_WARP_Z) + fine(salt::CONT_EDGE_Z),
    )
}

/// How far inland (wx, wz) lies, in blocks: positive on land, negative in the ocean.
fn inland_of(seed: u64, wx: f32, wz: f32) -> f32 {
    let (cx, cz) = ((wx / CELL).round() as i32, (wz / CELL).round() as i32);
    let mut best = -3000.0f32;
    for iz in cz - 1..=cz + 1 {
        for ix in cx - 1..=cx + 1 {
            let home = ix == 0 && iz == 0;
            if !home && rand(seed ^ salt::CONT_PRESENT, ix, iz) > PRESENT {
                continue;
            }
            // The home continent holds the origin well inland; the others wander further in their cells.
            let jitter = if home { 0.10 } else { 0.44 };
            let px = (ix as f32 + (rand(seed ^ salt::CONT_X, ix, iz) - 0.5) * jitter) * CELL;
            let pz = (iz as f32 + (rand(seed ^ salt::CONT_Z, ix, iz) - 0.5) * jitter) * CELL;
            let size = rand(seed ^ salt::CONT_SIZE, ix, iz);
            let r = if home {
                2600.0 + 600.0 * size
            } else {
                1200.0 + 1900.0 * size
            };
            // Each continent is stretched along its own axis, so none reads as a disc.
            let turn = rand(seed ^ salt::CONT_AXIS, ix, iz) * std::f32::consts::PI;
            let long = 1.0 + 0.55 * rand(seed ^ salt::CONT_STRETCH, ix, iz);
            let (dx, dz) = (wx - px, wz - pz);
            let (sin, cos) = turn.sin_cos();
            let along = (dx * cos + dz * sin) / long;
            let across = (dz * cos - dx * sin) * long.sqrt();
            best = best.max(r - (along * along + across * across).sqrt());
        }
    }
    // Gulfs, capes and straits: the coast is pushed in and out far more than any one outline. The origin keeps
    // solid land whatever the noise does there.
    let shape = (fbm(seed ^ salt::CONT_SHAPE, wx * 0.00055, wz * 0.00055, 4) - 0.5) * 3600.0;
    let home = 1100.0 - (wx * wx + wz * wz).sqrt();
    (best + shape).max(home)
}

/// The mountain ranges' mask, 0..=1: long winding belts, broken into massifs, kept back from the coast.
fn range_mask(seed: u64, wx: f32, wz: f32, inland: f32) -> f32 {
    let coast = smoothstep(150.0, 700.0, inland);
    if coast <= 0.0 {
        return 0.0;
    }
    let line = (fbm(seed ^ salt::CONT_RANGE, wx * 0.00048, wz * 0.00048, 2) - 0.5).abs();
    let belt = 1.0 - smoothstep(0.012, 0.085, line);
    if belt <= 0.0 {
        return 0.0;
    }
    let massif = smoothstep(
        0.30,
        0.55,
        value(seed ^ salt::CONT_MASSIF, wx * 0.0011, wz * 0.0011),
    );
    belt * massif * coast
}

/// One caldera near a point: the distance from its centre in radii and what shapes it.
#[derive(Clone, Copy)]
struct Caldera {
    /// Warped distance over radius: below 0.7 is floor, about 1.0 the rim.
    t: f32,
    /// Height of the floor above the sea and of the rim above the floor.
    floor: f32,
    rim: f32,
    /// 1 in the middle of a gap through the rim, 0 away from them.
    gap: f32,
}

/// The caldera that shapes (x, z), if any. A centre is only used well inland, so no ring stands in the sea.
fn caldera(seed: u64, x: f32, z: f32) -> Option<Caldera> {
    let (gx, gz) = (
        (x / CALDERA_CELL).floor() as i32,
        (z / CALDERA_CELL).floor() as i32,
    );
    // Centres stand at least 0.72 of a cell (1224 blocks) apart and a caldera reaches at most (1.8 + 0.23) * 300 = 609,
    // so no two ever overlap and the first one found is the only one.
    for iz in gz - 1..=gz + 1 {
        for ix in gx - 1..=gx + 1 {
            if rand(seed ^ salt::CALDERA, ix, iz) > CALDERA_CHANCE {
                continue;
            }
            let cx =
                (ix as f32 + 0.36 + 0.28 * rand(seed ^ salt::CALDERA_X, ix, iz)) * CALDERA_CELL;
            let cz =
                (iz as f32 + 0.36 + 0.28 * rand(seed ^ salt::CALDERA_Z, ix, iz)) * CALDERA_CELL;
            let r = 170.0 + 130.0 * rand(seed ^ salt::CALDERA_SIZE, ix, iz);
            let (dx, dz) = (x - cx, z - cz);
            if dx * dx + dz * dz > (r * (CALDERA_REACH + 0.23)).powi(2) {
                continue;
            }
            // The spawn country stays open, and the ring stands on the continent.
            if cx * cx + cz * cz < (r * CALDERA_REACH + 700.0).powi(2) {
                continue;
            }
            let (wx, wz) = warped(seed, cx, cz);
            if inland_of(seed, wx, wz) < r * CALDERA_REACH + 100.0 {
                continue;
            }
            let wobble = (fbm(seed ^ salt::CALDERA_EDGE, x * 0.011, z * 0.011, 3) - 0.5) * 0.45;
            let t = (dx * dx + dz * dz).sqrt() / r + wobble;
            if t >= CALDERA_REACH {
                continue;
            }
            // Two gaps, roughly opposite, so the floor can be walked into and its rivers have a way out.
            let first = rand(seed ^ salt::CALDERA_GAP, ix, iz) * std::f32::consts::TAU;
            let second = first + 2.4 + 1.4 * rand(seed ^ salt::CALDERA_GAP, iz, ix);
            let a = dz.atan2(dx) + wobble * 0.5;
            let across = |g: f32| {
                let d = (a - g).rem_euclid(std::f32::consts::TAU);
                // Blocks from the gap's middle line, measured along the rim.
                d.min(std::f32::consts::TAU - d) * r
            };
            // Ragged shoulders, so a gap is a broken pass and not two flat curtains of rock.
            let ragged = (fbm(seed ^ salt::CALDERA_GAP, x * 0.03, z * 0.03, 3) - 0.5) * 70.0;
            let gap = 1.0 - smoothstep(12.0, 115.0, across(first).min(across(second)) + ragged);
            return Some(Caldera {
                t,
                floor: 14.0 + 6.0 * rand(seed ^ salt::CALDERA_FLOOR, ix, iz),
                rim: 75.0 + 55.0 * rand(seed ^ salt::CALDERA_RIM, ix, iz),
                gap,
            });
        }
    }
    None
}

/// A gorge's line near a point.
struct Gorge {
    /// The walkable floor's height.
    floor: f32,
    /// 1 on the floor, falling to 0 in the wall.
    cut: f32,
    /// A span of rock is left across the gorge here.
    bridge: bool,
}

fn gorge(seed: u64, x: f32, z: f32) -> Option<Gorge> {
    let sea = SEA as f32;
    if x * x + z * z < 600.0 * 600.0 {
        return None;
    }
    if value(seed ^ salt::CONT_GORGE_AT, x * 0.0011, z * 0.0011) < 0.42 {
        return None;
    }
    let line = (fbm(seed ^ salt::CONT_GORGE, x * 0.0026, z * 0.0026, 2) - 0.5).abs();
    if line >= 0.022 {
        return None;
    }
    let (wx, wz) = warped(seed, x, z);
    let inland = inland_of(seed, wx, wz);
    if inland < 200.0 {
        return None;
    }
    let swell = (fbm(seed ^ salt::SWELL, x * 0.0032, z * 0.0032, 2) - 0.5) * 16.0;
    Some(Gorge {
        floor: (sea + 5.0 + 13.0 * smoothstep(80.0, 900.0, inland) + swell).max(sea + 3.0),
        cut: 1.0 - smoothstep(0.014, 0.022, line),
        bridge: value(seed ^ salt::CONT_BRIDGE, x * 0.026, z * 0.026) > 0.60,
    })
}

/// Cuts a gorge into ground of height `h`: a narrow walkable floor between sheer walls. Where a bridge of rock is
/// left standing the ground keeps its height, and `underpass` hollows the way through beneath it. `clear` (0..=1)
/// is how far the point is from any river, so water never pours into a gorge.
pub(crate) fn cut_gorge(seed: u64, x: f32, z: f32, h: f32, clear: f32) -> f32 {
    match gorge(seed, x, z) {
        Some(g) if h > g.floor && !(g.bridge && h > g.floor + BRIDGE_OVER) => {
            h + (g.floor - h) * g.cut * clear
        }
        _ => h,
    }
}

/// Rock is left across a gorge only where the ground stands this far over its floor.
const BRIDGE_OVER: f32 = 14.0;

/// The hollow under a rock bridge at a column: the lowest and highest block of air, if any. The caller hollows it
/// only where enough rock stands above.
pub(crate) fn underpass(seed: u64, x: f32, z: f32) -> Option<(i32, i32)> {
    let g = gorge(seed, x, z)?;
    if !g.bridge || g.cut <= 0.05 {
        return None;
    }
    let lo = g.floor.floor() as i32 + 1;
    // An arched roof: tallest over the middle of the way.
    Some((lo, lo + 3 + (6.0 * g.cut.sqrt()) as i32))
}

/// What the height needs: the same fields as `terrain::BaseParts`.
pub(crate) fn parts(seed: u64, x: f32, z: f32) -> crate::terrain::BaseParts {
    let sea = SEA as f32;
    let (wx, wz) = warped(seed, x, z);
    let inland = inland_of(seed, wx, wz);
    let hills = fbm(seed ^ salt::HILLS, x * 0.008, z * 0.008, 4);
    if inland < 0.0 {
        // The ocean floor: a shelf, then down.
        let h = sea - 2.0 - 34.0 * smoothstep(0.0, 700.0, -inland) + (hills - 0.5) * 6.0;
        return crate::terrain::BaseParts {
            h,
            hills,
            amp: 6.0,
            mountains: 0.0,
            extra: 0.0,
        };
    }
    let st = landform::styles(landform::climate(seed, x, z));
    let mut mountains = range_mask(seed, wx, wz, inland);
    let shore = smoothstep(0.0, 90.0, inland);
    // Coastal plain, then a slow rise to the interior.
    let base = -1.0 + 6.0 * shore + 13.0 * smoothstep(80.0, 900.0, inland);
    let amp = (10.0 + 16.0 * st.woods + 16.0 * st.cold + 14.0 * st.arid) * (0.25 + 0.75 * shore);
    let swell = (fbm(seed ^ salt::SWELL, x * 0.0032, z * 0.0032, 2) - 0.5) * 16.0 * shore;
    let mut h = sea
        + base
        + swell
        + (hills - 0.5) * amp
        + (fbm(seed ^ salt::PLAIN_ROUGH, x * 0.02, z * 0.02, 2) - 0.5) * 5.0 * shore;

    // Plateaus: raised tables whose edges are cliffs.
    let table = fbm(seed ^ salt::CONT_PLATEAU, wx * 0.0013, wz * 0.0013, 3);
    let inner = smoothstep(200.0, 600.0, inland);
    let spawn_clear = smoothstep(420.0, 800.0, (x * x + z * z).sqrt());
    let plateau = smoothstep(0.584, 0.592, table) * inner * spawn_clear;
    let upper = smoothstep(0.668, 0.676, table) * inner * spawn_clear;
    h += plateau * 30.0 + upper * 26.0;
    mountains *= spawn_clear;

    // Ranges: a broad swell of foothills under sharp ridged crests.
    let mut extra = 0.0;
    if mountains > 0.0 {
        let ridge = landform::ridged(seed ^ salt::RIDGE, wx * 0.0036, wz * 0.0036, 4);
        h += mountains * 34.0 + mountains * mountains * ridge * ridge.sqrt() * 230.0;
        // Jagged crags and knife edges, more the higher the ground. With the landforms, so trails route round them.
        let height = smoothstep(sea + 30.0, sea + 90.0, h);
        let crag = landform::ridged(seed ^ salt::MOUNTAIN_CRAG, x * 0.028, z * 0.028, 4) - 0.40;
        let edge = landform::ridged(seed ^ salt::CONT_ARETE, x * 0.011, z * 0.011, 3);
        extra += (crag * 46.0 + edge * edge * 52.0 - 12.0) * mountains * height;
    }
    // Cliffs: much of the raised country stands in high steps, a sheer face and a broken ledge.
    let raised = smoothstep(sea + 30.0, sea + 46.0, h) * spawn_clear;
    if raised > 0.0 {
        let bands = smoothstep(
            0.40,
            0.52,
            value(seed ^ salt::CONT_CLIFF, x * 0.006, z * 0.006),
        ) * raised;
        if bands > 0.0 {
            let ragged = (value(seed ^ salt::CONT_CLIFF, x * 0.035, z * 0.035) - 0.5) * 11.0;
            let a = h - sea + ragged;
            let t = a / 30.0;
            let stepped = (t.floor() + smoothstep(0.70, 0.84, t - t.floor())) * 30.0;
            extra += (stepped - a) * bands;
        }
    }

    // Valleys: broad flat-floored troughs across the high country, the passes through it.
    let high = h - (sea + 20.0);
    if high > 0.0 {
        let line = (fbm(seed ^ salt::CONT_VALLEY, wx * 0.0016, wz * 0.0016, 2) - 0.5).abs();
        let valley = 1.0 - smoothstep(0.008, 0.055, line);
        h -= high * valley * 0.82;
        extra *= 1.0 - valley;
        mountains *= 1.0 - 0.7 * valley;
    }

    if let Some(c) = caldera(seed, x, z) {
        let floor = sea + c.floor + (hills - 0.5) * 9.0;
        let crest =
            (landform::ridged(seed ^ salt::CALDERA_EDGE, x * 0.017, z * 0.017, 3) - 0.45) * 36.0;
        // The inner wall climbs steeply to the rim; the outer side falls back to the land round it.
        let wall = smoothstep(0.72, 1.0, c.t);
        let out = smoothstep(1.04, CALDERA_REACH, c.t);
        let rim = floor + (c.rim + crest) * (1.0 - c.gap);
        let ring = floor + (rim - floor) * wall;
        // The inside is flat whatever stood there; outside, the slope never digs under higher natural ground.
        let outer = ring + (h - ring) * out;
        h = if c.t < 1.0 {
            ring
        } else {
            outer.max(h.min(ring))
        };
        extra *= out;
        mountains = (mountains * out).max(wall * (1.0 - out) * (1.0 - c.gap));
    }
    // The shore keeps the coast where the continent puts it: land never dips to the sea's level far inland.
    h = h.max(sea - 1.0 + 3.0 * shore);
    crate::terrain::BaseParts {
        h,
        hills,
        amp,
        mountains,
        extra,
    }
}

/// Temperature and moisture: latitude (north, the -z side, is cold), the sea's damp fading inland, and dry ground in
/// the lee of a range (the wind comes from the west). A caldera floor is mild and damp: meadow and forest under snow.
pub(crate) fn climate(seed: u64, x: f32, z: f32) -> Climate {
    let (wx, wz) = warped(seed, x, z);
    let inland = inland_of(seed, wx, wz);
    let edge = (value(seed ^ salt::CLIMATE_EDGE, x * 0.045, z * 0.045) - 0.5) * 0.035;
    let phase = wz / LATITUDE_PERIOD * std::f32::consts::TAU;
    let temp_noise = fbm(seed ^ salt::TEMPERATURE, wx * 0.0009, wz * 0.0009, 2);
    let moist_noise = fbm(seed ^ salt::MOISTURE, wx * 0.0012, wz * 0.0012, 2);
    let mut temp = 0.52 + 0.19 * phase.sin() + (temp_noise - 0.5) * 0.45 + edge;
    let mut moist =
        0.56 - 0.13 * smoothstep(150.0, 1800.0, inland) + (moist_noise - 0.5) * 0.75 - edge;
    let mut lee = 0.0f32;
    for upwind in [260.0, 620.0] {
        lee = lee.max(range_mask(
            seed,
            wx - upwind,
            wz,
            inland_of(seed, wx - upwind, wz),
        ));
    }
    moist -= 0.17 * lee * (1.0 - range_mask(seed, wx, wz, inland));
    if let Some(c) = caldera(seed, x, z) {
        let w = 1.0 - smoothstep(0.75, 0.95, c.t);
        let mild_moist = 0.45 + (moist_noise - 0.5) * 0.9 - edge;
        temp += (0.54 + edge - temp) * w;
        moist += (mild_moist - moist) * w;
        // The rim stands cold enough to hold snow from about 70 blocks over the sea, whatever country it is in.
        let rim = smoothstep(0.80, 0.95, c.t) * (1.0 - smoothstep(1.15, 1.4, c.t));
        temp += (0.39 + edge - temp).min(0.0) * rim;
    }
    Climate { temp, moist }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_origin_is_on_land_and_oceans_part_the_continents() {
        for seed in [1u64, 7, 482, 2026] {
            let (wx, wz) = warped(seed, 0.0, 0.0);
            assert!(
                inland_of(seed, wx, wz) > 600.0,
                "seed {seed}: origin near the sea"
            );
            let (mut sea, mut n) = (0, 0);
            for j in -24..24 {
                for i in -24..24 {
                    let (x, z) = (i as f32 * 512.0, j as f32 * 512.0);
                    let (wx, wz) = warped(seed, x, z);
                    sea += i32::from(inland_of(seed, wx, wz) < 0.0);
                    n += 1;
                }
            }
            let share = sea as f32 / n as f32;
            assert!(
                (0.3..0.82).contains(&share),
                "seed {seed}: ocean share {share}"
            );
        }
    }
}
