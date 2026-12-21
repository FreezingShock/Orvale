//! The Garden's mountains: seven massifs ringed round the island (a tall main range in the north, shoulders on both
//! flanks, low hills in the south-east and south-west) that fall away on every side into foothills, scree and the rim.
//! Each massif is a warped bump broken up by ridged noise, so it has a spine, spurs and gullies and is not a wall with a
//! front. Snow sits above a ragged snow line, on gentle slopes first. Child of `garden_layout` (shares its noise).
use super::*;

/// (centre x, centre z, radius, peak height above the ground base, ridge angle).
const MASSIFS: [(f64, f64, f64, f64, f64); 13] = [
    (0.0, -150.0, 72.0, 64.0, 0.3),
    (-112.0, -118.0, 56.0, 56.0, 1.1),
    (108.0, -124.0, 58.0, 58.0, 2.0),
    (-168.0, -28.0, 46.0, 42.0, 0.6),
    (170.0, -18.0, 44.0, 40.0, 1.4),
    (-150.0, 96.0, 38.0, 26.0, 2.4),
    (148.0, 100.0, 36.0, 24.0, 0.9),
    // Saddles and spurs that tie the massifs into one range that wraps the island.
    (-62.0, -140.0, 52.0, 44.0, 0.2),
    (64.0, -146.0, 52.0, 46.0, 2.8),
    (-150.0, -78.0, 46.0, 36.0, 0.9),
    (152.0, -74.0, 46.0, 36.0, 2.2),
    (-168.0, 44.0, 42.0, 24.0, 0.4),
    (166.0, 48.0, 42.0, 22.0, 1.9),
];

/// The foot of the mountains: the rim ground, higher in the north.
pub(super) fn base(z: i32) -> f64 {
    GROUND_Y as f64 + 3.0 + 11.0 * north(z)
}

fn fbm(x: f64, z: f64, salt: u64) -> f64 {
    0.55 * vnoise(x / 26.0, z / 26.0, salt)
        + 0.30 * vnoise(x / 12.0, z / 12.0, salt + 1)
        + 0.15 * vnoise(x / 6.0, z / 6.0, salt + 2)
}

/// Ridged noise in 0..1: bright along creases, which become the spines and spurs.
fn ridged(x: f64, z: f64, salt: u64) -> f64 {
    let a = 1.0 - (2.0 * fbm(x, z, salt) - 1.0).abs();
    a * a
}

/// Height above the base at a cell (0 outside every massif).
pub(super) fn lift(x: i32, z: i32) -> f64 {
    let (xf, zf) = (x as f64, z as f64);
    let wx = xf + 22.0 * (vnoise(xf / 45.0, zf / 45.0, 21) - 0.5);
    let wz = zf + 22.0 * (vnoise(xf / 45.0, zf / 45.0, 22) - 0.5);
    let mut sum = 0.0;
    for (i, &(cx, cz, r, peak, ang)) in MASSIFS.iter().enumerate() {
        let (dx, dz) = (wx - cx, wz - cz);
        if dx * dx + dz * dz > r * r * 1.9 {
            continue;
        }
        // Stretch along the ridge angle so each massif is a ridge with spurs, not a cone.
        let (s, c) = ang.sin_cos();
        let (u, v) = (dx * c + dz * s, -dx * s + dz * c);
        let d = ((u / 1.35).powi(2) + (v * 1.25).powi(2)).sqrt() / r;
        let bump = (1.0 - d * d).max(0.0).powf(1.25);
        if bump <= 0.0 {
            continue;
        }
        let rid = ridged(xf, zf, 30 + i as u64 * 4);
        let crag = fbm(xf, zf, 60 + i as u64 * 4);
        let h = peak * bump * (0.38 + 0.62 * rid) + 7.0 * (crag - 0.5) * bump;
        sum += h.max(0.0).powi(3);
    }
    let h = sum.cbrt();
    // Round off toward the coast so the peaks end in shoulders above the rim, not in a cut.
    let r = edge_r(x, z);
    h * (0.45 + 0.55 * sstep(R_ISLAND - 2.0, R_ISLAND - 40.0, r))
}

/// The top of the mountain at a cell, if it is mountain (foothills start at 2 blocks above the base).
pub(super) fn top(x: i32, z: i32) -> Option<i32> {
    if dist(x - ENTRY[0], z - ENTRY[1]) < 70.0 {
        return None;
    }
    let h = lift(x, z);
    if h < 2.0 {
        return None;
    }
    Some(((GROUND_Y as f64 + low_h(x, z) + h) as i32).min(TOP_Y - 3))
}

/// The surface block: grass on low gentle foothills, scree and banded rock on slopes, snow above a ragged snow line.
pub(super) fn surface(x: i32, z: i32, top: i32) -> Cell {
    let slope = [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .iter()
        .map(|&(dx, dz)| self::top(x + dx, z + dz).map_or(0, |t| (t - top).abs()))
        .max()
        .unwrap_or(0);
    let h = hash(x, z, 10) % 100;
    let line = GROUND_Y as f64 + 44.0 + 14.0 * (fbm(x as f64, z as f64, 80) - 0.5);
    let t = top as f64;
    let high = t - line;
    if high > 0.0 {
        let keep = if slope <= 2 {
            100
        } else if slope <= 4 {
            70
        } else {
            35
        };
        if (h as i32) < keep.min(100 - (-high).max(0.0) as i32) || high > 14.0 && slope <= 4 {
            return Cell::Block("snow");
        }
    } else if high > -9.0 && slope <= 2 && vnoise(x as f64 / 7.0, z as f64 / 7.0, 90) > 0.55 {
        return Cell::Block("snow");
    }
    if top < GROUND_Y + 30 && slope <= 1 {
        return Cell::Block(if h < 85 { "grass" } else { "gravel" });
    }
    if slope >= 4 {
        return Cell::Block(if h < 55 { "dark_stone" } else { "stone" });
    }
    let band = vnoise(x as f64 / 30.0, z as f64 / 30.0 + t / 5.0, 91);
    Cell::Block(match (band, h) {
        (_, 0..=7) => "gravel",
        (b, _) if b > 0.7 => "andesite",
        (b, _) if b < 0.3 => "dark_stone",
        (_, 8..=19) => "cobble",
        _ => "stone",
    })
}

/// The foothill ground and plants at a cell, if it is in the foothills: grass thinning to scree with boulders and
/// shrubs before the cliffs begin. `hh` is a per-cell roll of 0 to 99.
pub(super) fn foothill_cells(x: i32, z: i32, hh: u64) -> Option<(Cell, Cell)> {
    let m = lift(x, z);
    if !(0.2..2.0).contains(&m) {
        return None;
    }
    let k = sstep(0.2, 2.0, m);
    let stony = (hh as f64) < 12.0 + 55.0 * k;
    let surface = if stony {
        Cell::Block(if hh % 3 == 0 { "cobble" } else { "stone" })
    } else {
        Cell::Hook(&GARDEN_TURF)
    };
    let above = match hh % 20 {
        0 => Cell::Hook(&WILD_BOULDER),
        1 | 2 => Cell::Block("bush"),
        3..=6 => Cell::Hook(&WILD_WEEDS),
        _ => Cell::Air,
    };
    Some((surface, above))
}
