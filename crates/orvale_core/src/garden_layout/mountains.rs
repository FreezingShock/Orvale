//! The mountains: the rock rim on the north side, its foothills and cliffs. Owned by the mountains and snow work.
use super::*;

/// How far into the mountains a point is: (score, threshold). Rock starts where score >= threshold; the foothills
/// are the 0.2 below it. The threshold is high (no mountain) on the south side.
pub(super) fn rock_score(x: i32, z: i32) -> (f64, f64) {
    let d = dist(x, z) / R_ISLAND;
    let b = north(z);
    let score = d + 0.10 * (vnoise(x as f64 / 30.0, z as f64 / 30.0, 7) - 0.5);
    let thr = 0.80 + 0.45 * (1.0 - b) * (1.0 - b);
    // No mountains where the threshold is high: the south and the flanks stay open coast.
    (score, if thr > 1.02 { 9.0 } else { thr })
}

/// The top of a rock outcrop at a cell, if the cell is rock: cliffs in ledges 3 blocks high rising from the foothills,
/// with a few tall spires.
pub(super) fn rock_top(x: i32, z: i32) -> Option<i32> {
    let (score, thr) = rock_score(x, z);
    if score < thr {
        return None;
    }
    let t = sstep(thr, thr + 0.17, score);
    let cliff = t * 34.0 * (0.35 + 0.65 * vnoise(x as f64 / 14.0, z as f64 / 14.0, 8));
    let n = vnoise(x as f64 / 40.0, z as f64 / 40.0, 9);
    let spire = 20.0 * sstep(0.72, 0.85, n) * t;
    let ledges = ((cliff + spire) / 3.0).floor() * 3.0;
    Some((ground_natural(x, z) + 2 + ledges as i32).min(TOP_Y - 1))
}

/// The rock column at a cell, if it is rock: stone, dark stone and cobble with grassy ledges.
pub(super) fn rock_column(x: i32, z: i32, inside: f64) -> Option<Column> {
    let top = rock_top(x, z)?;
    let h = hash(x, z, 10) % 100;
    let (surface, above) = if h < 22 {
        let above = match h % 5 {
            0 => Cell::Hook(&WILD_WEEDS),
            1 => Cell::Block("bush"),
            _ => Cell::Air,
        };
        (Cell::Hook(&GARDEN_TURF), above)
    } else {
        let n = if h < 70 {
            "stone"
        } else if h < 92 {
            "dark_stone"
        } else {
            "cobble"
        };
        (Cell::Block(n), Cell::Air)
    };
    Some(Column {
        zone: Zone::Rock,
        top,
        surface,
        above,
        bottom: bottom_for(x, z, top, inside),
        water: None,
    })
}

/// The foothill ground and plants at a cell, if it is in the foothills: grass thinning to scree with boulders and
/// shrubs before the cliffs begin. `hh` is a per-cell roll of 0 to 99.
pub(super) fn foothill_cells(x: i32, z: i32, hh: u64) -> Option<(Cell, Cell)> {
    let (score, thr) = rock_score(x, z);
    if score < thr - 0.2 || thr >= 1.15 {
        return None;
    }
    let k = sstep(thr - 0.2, thr, score);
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
