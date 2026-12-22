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

/// Side of the cell that may hold one summit.
const SUMMIT_CELL: f32 = 430.0;

/// The mountains' broad height at a point, in blocks over the land round them: foothills, a ridge along the range's
/// line that dips to saddles, and summits standing on it, each with a few arms running out as spurs.
fn massif(seed: u64, wx: f32, wz: f32, inland: f32) -> f32 {
    let coast = smoothstep(150.0, 700.0, inland);
    if coast <= 0.0 {
        return 0.0;
    }
    let line = (fbm(seed ^ salt::CONT_RANGE, wx * 0.00048, wz * 0.00048, 2) - 0.5).abs();
    if line >= 0.2 {
        return 0.0;
    }
    let belt = (1.0 - line / 0.11).max(0.0);
    let saddle = value(seed ^ salt::CONT_MASSIF, wx * 0.0028, wz * 0.0028);
    // The ridge: hollow flanks up to a narrow crest.
    let ridge = belt.powf(1.8) * (42.0 + 52.0 * saddle);
    // Foothills: rounded rises in a wider band round the range.
    let foot = 1.0 - smoothstep(0.07, 0.2, line);
    let low =
        (value(seed ^ salt::CONT_RANGE, wx * 0.0085, wz * 0.0085) - 0.35).max(0.0) * 30.0 * foot;

    let (gx, gz) = (
        (wx / SUMMIT_CELL).floor() as i32,
        (wz / SUMMIT_CELL).floor() as i32,
    );
    let mut summit = 0.0f32;
    let near = 1.0 - smoothstep(0.05, 0.11, line);
    if near > 0.0 {
        for iz in gz - 1..=gz + 1 {
            for ix in gx - 1..=gx + 1 {
                let roll = rand(seed ^ salt::CONT_BRIDGE, ix, iz);
                if roll > 0.7 {
                    continue;
                }
                let px = (ix as f32 + 0.2 + 0.6 * rand(seed ^ salt::CONT_X, iz, ix)) * SUMMIT_CELL;
                let pz = (iz as f32 + 0.2 + 0.6 * rand(seed ^ salt::CONT_Z, iz, ix)) * SUMMIT_CELL;
                let (dx, dz) = (wx - px, wz - pz);
                let d = (dx * dx + dz * dz).sqrt();
                let radius = 230.0 + 110.0 * rand(seed ^ salt::CONT_SIZE, iz, ix);
                if d >= radius * 1.4 {
                    continue;
                }
                // Three or four arms: the summit reaches further along them than between them.
                let arms = 3.0 + (rand(seed ^ salt::CONT_AXIS, iz, ix) * 2.0).floor();
                let turn = rand(seed ^ salt::CONT_STRETCH, iz, ix) * std::f32::consts::TAU;
                let lobe = ((dz.atan2(dx) * arms + turn).cos() * 0.5 + 0.5).powi(2);
                let reach = radius * (0.48 + 0.85 * lobe);
                let t = (1.0 - d / reach).max(0.0);
                summit = summit.max(t.powf(1.55) * (70.0 + 90.0 * roll));
            }
        }
    }
    (ridge + summit * near + low) * coast
}

/// Ridged stripes running down the slope (`ux`, `uz` points uphill), -1..=1, about `size` blocks apart: each
/// cell of a jittered grid lays its own stripes and near cells blend, so gullies bend with the hillside.
fn gullies(seed: u64, x: f32, z: f32, ux: f32, uz: f32, size: f32) -> f32 {
    let (px, pz) = (x / size, z / size);
    let (cx, cz) = (px.floor() as i32, pz.floor() as i32);
    let (mut sum, mut total) = (0.0f32, 0.0f32);
    for iz in cz - 1..=cz + 1 {
        for ix in cx - 1..=cx + 1 {
            let dx = px - ix as f32 - rand(seed, ix, iz);
            let dz = pz - iz as f32 - rand(seed, iz, ix);
            let fade = 1.0 - (dx * dx + dz * dz) / 2.0;
            if fade <= 0.0 {
                continue;
            }
            let w = fade * fade * fade;
            sum += w * ((dz * ux - dx * uz) * std::f32::consts::TAU).cos();
            total += w;
        }
    }
    // Sharpened: narrow cut gullies between broad spurs.
    let v = if total > 0.0 { sum / total } else { 0.0 };
    1.0 - 2.0 * (0.5 - 0.5 * v).max(0.0).sqrt()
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
    /// How far past the foot of the wall the point is, in the line noise's own units (0 inside the gorge).
    past: f32,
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
    if line >= 0.058 {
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
        cut: 1.0 - smoothstep(0.024, 0.030, line),
        past: (line - 0.030).max(0.0),
        bridge: value(seed ^ salt::CONT_BRIDGE, x * 0.026, z * 0.026) > 0.60,
    })
}

/// Cuts a gorge into ground of height `h`: a narrow walkable floor between sheer walls. Where a bridge of rock is
/// left standing the ground keeps its height, and `underpass` hollows the way through beneath it. `clear` (0..=1)
/// is how far the point is from any river, so water never pours into a gorge.
pub(crate) fn cut_gorge(seed: u64, x: f32, z: f32, h: f32, clear: f32) -> f32 {
    match gorge(seed, x, z) {
        Some(g) if g.cut > 0.0 && h > g.floor && !(g.bridge && h > g.floor + BRIDGE_OVER) => {
            h + (g.floor - h) * g.cut * clear
        }
        _ => h,
    }
}

/// How far the rock beds at a column are lifted or dropped from level, in blocks.
pub(crate) fn bed_tilt(seed: u64, x: f32, z: f32) -> i32 {
    (fbm(seed ^ salt::CONT_ARETE, x * 0.012, z * 0.012, 2) * 22.0) as i32
}

/// The rock of the face at (x, z) and tilted height `y`: mostly stone, with beds of dark seams and of the column's
/// own rock. Beds are uneven in thickness, fade out along the face, step up or down at upright joints a few blocks
/// apart, and leave large calm patches, so a tall cliff does not read as ruled stripes.
pub(crate) fn bed(
    seed: u64,
    (x, y, z): (i32, i32, i32),
    own: crate::block::BlockId,
) -> crate::block::BlockId {
    let stone = crate::block::Block::Stone as crate::block::BlockId;
    let joint = rand(
        seed ^ salt::CONT_GORGE,
        (x + y.div_euclid(11) * 3).div_euclid(7),
        (z - y.div_euclid(13) * 3).div_euclid(9),
    );
    let y = y + (joint * 4.0) as i32 - 1;
    // Beds thicken and thin with height: a wandering offset, one roll to every eight blocks.
    let (step, part) = (y.div_euclid(8), y.rem_euclid(8) as f32 / 8.0);
    let (low, high) = (
        rand(seed ^ salt::CONT_ARETE, step, 0),
        rand(seed ^ salt::CONT_ARETE, step + 1, 0),
    );
    let y = y + ((low + (high - low) * part) * 9.0) as i32;
    let layer = y.rem_euclid(19);
    if !matches!(layer, 3..=4 | 6..=9 | 13) {
        return stone;
    }
    let (xf, yf, zf) = (x as f32, y as f32, z as f32);
    if value(
        seed ^ salt::CONT_PLATEAU,
        (xf + yf * 0.6) * 0.028,
        (zf - yf * 0.4) * 0.028,
    ) > 0.56
    {
        return stone;
    }
    let band = seed ^ salt::CONT_CLIFF.wrapping_add((y.div_euclid(19) as u64) << 8);
    let strength = value(band, xf * 0.045, zf * 0.045);
    match layer {
        3..=4 if strength > 0.45 => crate::block::Block::DarkStone as crate::block::BlockId,
        13 if strength > 0.62 => crate::block::Block::DarkStone as crate::block::BlockId,
        6..=9 if strength < 0.5 => own,
        _ => stone,
    }
}

/// Whether a column is on or beside a gorge's floor: stony ground that grows no trees, so the way through stays
/// open and the walls and arches can be seen.
pub(crate) fn gorge_floor(seed: u64, x: f32, z: f32) -> bool {
    gorge(seed, x, z).is_some_and(|g| g.cut > 0.0 || g.past < 0.006)
}

/// Rock is left across a gorge only where the ground stands this far over its floor.
const BRIDGE_OVER: f32 = 14.0;

/// The hollow in a column beside or across a gorge, if any: the lowest and highest block of air. Under a bridge of
/// rock it is the way through, with a broken roof that differs from arch to arch, hanging rock and fallen blocks. In
/// the walls it is an undercut of uneven depth and height, so cliffs overhang in jagged lips. The caller hollows it
/// only where enough rock stands above.
pub(crate) fn underpass(seed: u64, x: f32, z: f32) -> Option<(i32, i32)> {
    let g = gorge(seed, x, z)?;
    let (xi, zi) = (x.floor() as i32, z.floor() as i32);
    let broken = fbm(seed ^ salt::CONT_ARETE, x * 0.09, z * 0.09, 3) - 0.5;
    let spur = landform::ridged(seed ^ salt::CONT_GORGE, x * 0.035, z * 0.035, 3);
    let base = g.floor.floor() as i32 + 1;
    // Fallen blocks: a heap here and there on the floor.
    let heap = rand(seed ^ salt::CONT_BRIDGE, xi.div_euclid(2), zi.div_euclid(2));
    let rubble = if heap > 0.93 {
        1 + (heap > 0.975) as i32
    } else {
        0
    };
    if g.cut > 0.0 {
        if !g.bridge {
            return None;
        }
        // Each arch has its own height, from a low crawl to a tall vault.
        let own = value(seed ^ salt::CONT_MASSIF, x * 0.012, z * 0.012);
        let roof = 4.0 + 9.0 * own + 3.0 * g.cut.sqrt() + broken * 14.0 + (spur - 0.5) * 6.0;
        let hanging = rand(seed ^ salt::CONT_X, xi, zi);
        let drop = if hanging > 0.94 {
            2 + (hanging * 97.0) as i32 % 3
        } else {
            0
        };
        let lo = base + rubble;
        let hi = base + (roof as i32).max(3) - drop;
        return (hi > lo).then_some((lo, hi));
    }
    // The undercut: how far into the wall it reaches and how high both wander along the gorge.
    let reach = (value(seed ^ salt::CONT_VALLEY, x * 0.045, z * 0.045) - 0.38).max(0.0) * 0.040
        + broken.max(0.0) * 0.008;
    if g.past >= reach {
        return None;
    }
    let deep = 1.0 - g.past / reach;
    let lift = (spur * 5.0) as i32;
    let lo = base + rubble + if deep < 0.5 { lift } else { 0 };
    let hi = base + 3 + (deep * (8.0 + broken * 18.0)) as i32 + lift;
    (hi > lo).then_some((lo, hi))
}

/// The plateau noise at a point and how far the tables lift the ground there, in blocks: two tiers close together
/// (a cliff with a ledge in it) and a higher one further in.
fn tables(seed: u64, x: f32, z: f32, wx: f32, wz: f32, inland: f32) -> (f32, f32) {
    let table = fbm(seed ^ salt::CONT_PLATEAU, wx * 0.0013, wz * 0.0013, 3)
        + (fbm(seed ^ salt::CONT_CLIFF, x * 0.014, z * 0.014, 3) - 0.5) * 0.05
        // Buttresses and clefts a few blocks wide, so a face is never one flat curtain.
        + (value(seed ^ salt::CONT_EDGE_X, x * 0.065, z * 0.065) - 0.5) * 0.011;
    let inner = smoothstep(200.0, 600.0, inland) * smoothstep(420.0, 800.0, (x * x + z * z).sqrt());
    let step = |at: f32| smoothstep(at, at + 0.006, table);
    let lift = step(TIERS[0]) * 17.0 + step(TIERS[1]) * 13.0 + step(TIERS[2]) * 24.0;
    (table, lift * inner)
}

/// Where the plateau noise starts each tier's face.
const TIERS: [f32; 3] = [0.584, 0.600, 0.668];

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
    let shore = smoothstep(0.0, 90.0, inland);
    // Coastal plain, then a slow rise to the interior. The flat ground stays calm, so the forms on it read.
    let base = -1.0 + 6.0 * shore + 13.0 * smoothstep(80.0, 900.0, inland);
    let amp = (5.0 + 8.0 * st.woods + 9.0 * st.cold + 6.0 * st.arid) * (0.25 + 0.75 * shore);
    let swell = (fbm(seed ^ salt::SWELL, x * 0.0032, z * 0.0032, 2) - 0.5) * 14.0 * shore;
    let mut h = sea + base + swell + (hills - 0.5) * amp;

    // Plateaus: raised tables. The outline is ragged (bays and buttresses), and the face steps once at a ledge.
    h += tables(seed, x, z, wx, wz, inland).1;

    // Ranges: a few strong summits on a continuous ridge, spurs running down from it and gullies between them.
    let mut extra = 0.0;
    let mut mountains = 0.0;
    let spawn_clear = smoothstep(420.0, 800.0, (x * x + z * z).sqrt());
    let mass = massif(seed, wx, wz, inland) * spawn_clear;
    if mass > 0.5 {
        let dx = massif(seed, wx + 6.0, wz, inland) * spawn_clear - mass;
        let dz = massif(seed, wx, wz + 6.0, inland) * spawn_clear - mass;
        let (gx, gz) = (dx / 6.0, dz / 6.0);
        let steep = (gx * gx + gz * gz).sqrt();
        mountains = smoothstep(4.0, 60.0, mass);
        h += mass;
        // Gullies run downhill; crests and valley floors (no slope) are left clean.
        let cut = smoothstep(0.08, 0.45, steep) * mountains;
        if cut > 0.0 {
            let (ux, uz) = (gx / steep, gz / steep);
            let big = gullies(seed ^ salt::CONT_ARETE, x, z, ux, uz, 64.0);
            let small = gullies(seed ^ salt::MOUNTAIN_CRAG, x, z, ux, uz, 26.0);
            extra += (big * 17.0 + small * 5.0) * cut;
        }
        // Cliff faces: in some stretches of the flanks the slope breaks into a sheer face over a bench.
        let band = smoothstep(
            0.40,
            0.50,
            value(seed ^ salt::CONT_CLIFF, x * 0.0035, z * 0.0035),
        ) * smoothstep(18.0, 40.0, mass);
        if band > 0.0 {
            let ragged = (fbm(seed ^ salt::CONT_MASSIF, x * 0.05, z * 0.05, 3) - 0.5) * 16.0;
            let a = h + extra - sea + ragged;
            let t = a / 27.0;
            let stepped = (t.floor() + smoothstep(0.68, 0.80, t - t.floor())) * 27.0;
            extra += (stepped - a) * band;
        }
    }

    // Valleys: broad flat-floored troughs across the high country, the passes through it.
    let high = h - (sea + 20.0);
    if high > 0.0 {
        // Bent at a finer scale too, so the walls have buttresses and side hollows instead of one smooth face,
        // and higher country opens a wider valley.
        let bend = (fbm(seed ^ salt::CONT_VALLEY, x * 0.011, z * 0.011, 3) - 0.5) * 0.04;
        let line = (fbm(seed ^ salt::CONT_VALLEY, wx * 0.0016, wz * 0.0016, 2) - 0.5 + bend).abs();
        let valley = 1.0 - smoothstep(0.008, 0.055 + high * 0.0005, line);
        h -= high * valley * 0.82;
        extra *= 1.0 - 0.7 * valley;
        // The walls break into ledges and short faces.
        if valley > 0.02 && valley < 0.98 {
            let ragged = (fbm(seed ^ salt::CONT_CLIFF, x * 0.06, z * 0.06, 3) - 0.5) * 22.0;
            let t = (h - sea + ragged) / 16.0;
            let stepped = (t.floor() + smoothstep(0.55, 0.80, t - t.floor())) * 16.0;
            h += (stepped - (h - sea + ragged)) * (4.0 * valley * (1.0 - valley)).min(1.0) * 0.8;
        }
        mountains *= 1.0 - 0.7 * valley;
    }

    if let Some(c) = caldera(seed, x, z) {
        let floor = sea + c.floor + (hills - 0.5) * 9.0;
        let crest = (value(seed ^ salt::CALDERA_EDGE, x * 0.012, z * 0.012) - 0.45) * 44.0
            + gullies(seed ^ salt::CALDERA, x, z, 1.0, 0.0, 40.0) * 7.0;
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
    let mut temp = 0.52 + 0.19 * phase.sin() + (temp_noise - 0.5) * 0.36 + edge;
    let mut moist =
        0.56 - 0.13 * smoothstep(150.0, 1800.0, inland) + (moist_noise - 0.5) * 0.62 - edge;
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
