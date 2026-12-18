//! Water: ponds, the aqueduct and its waterfall. Owned by the water work.
use super::*;

/// Ponds: (x, z, radius). Each is a round basin with a sand bank, flat water, on level ground away from the avenues.
pub(super) const PONDS: [(i32, i32, i32); 4] =
    [(-72, 52, 9), (88, -48, 11), (40, 118, 8), (-100, -80, 10)];

pub(super) fn pond_column(x: i32, z: i32, inside: f64) -> Option<Column> {
    for (cx, cz, r) in PONDS {
        let dp = dist(x - cx, z - cz);
        if dp > r as f64 + 2.0 {
            continue;
        }
        let level = ground_h(cx, cz);
        let natural = ground_h(x, z);
        let (top, water, zone, surface) = if dp <= r as f64 {
            (level - 3, Some(level - 1), Zone::Pond, Cell::Block("sand"))
        } else if dp <= r as f64 + 1.0 {
            (natural.max(level), None, Zone::Pond, Cell::Block("sand"))
        } else {
            (
                natural.max(level),
                None,
                Zone::Pond,
                Cell::Hook(&GARDEN_TURF),
            )
        };
        return Some(Column {
            zone,
            top,
            surface,
            above: Cell::Air,
            bottom: bottom_for(x, z, top, inside),
            water,
        });
    }
    None
}

/// The y of the aqueduct's water. The channel is flat; it stands on piers over low ground and is cut through the rock.
pub const AQUEDUCT_Y: i32 = 84;

/// The lowest y of the waterfall where the aqueduct leaves the island.
pub(super) const FALL_BOTTOM: i32 = 36;

/// The aqueduct's centre line, from a spring in the north rim, round the west side to the south-west coast. The last
/// point is far outside the island; the water ends where the line leaves the island (`canal_end`).
pub(super) const CANAL: [(f64, f64); 6] = [
    (-35.0, -168.0),
    (-105.0, -118.0),
    (-150.0, -30.0),
    (-135.0, 60.0),
    (-105.0, 128.0),
    (-84.0, 230.0),
];

/// Distance of a point from the aqueduct's centre line, and the arc length along it of the nearest point.
pub(super) fn canal_dist(x: i32, z: i32) -> (f64, f64) {
    let (px, pz) = (x as f64, z as f64);
    let (mut best, mut at, mut run) = (f64::MAX, 0.0, 0.0);
    for w in CANAL.windows(2) {
        let (ax, az, bx, bz) = (w[0].0, w[0].1, w[1].0, w[1].1);
        let (dx, dz) = (bx - ax, bz - az);
        let len = (dx * dx + dz * dz).sqrt();
        let t = (((px - ax) * dx + (pz - az) * dz) / (len * len)).clamp(0.0, 1.0);
        let (qx, qz) = (ax + dx * t, az + dz * t);
        let d = ((px - qx) * (px - qx) + (pz - qz) * (pz - qz)).sqrt();
        if d < best {
            best = d;
            at = run + len * t;
        }
        run += len;
    }
    (best, at)
}

/// Arc length where the aqueduct leaves the island and its water falls into the void.
pub(super) fn canal_end() -> f64 {
    static END: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *END.get_or_init(|| {
        let last = CANAL[CANAL.len() - 1];
        let prev = CANAL[CANAL.len() - 2];
        let (dx, dz) = (last.0 - prev.0, last.1 - prev.1);
        let len = (dx * dx + dz * dz).sqrt();
        let mut before = 0.0;
        for w in CANAL.windows(2).take(CANAL.len() - 2) {
            before += ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt();
        }
        let mut t = 0.0;
        while t < len {
            let (x, z) = (
                (prev.0 + dx * t / len).round() as i32,
                (prev.1 + dz * t / len).round() as i32,
            );
            if edge_r(x, z) > R_ISLAND {
                return before + t;
            }
            t += 0.5;
        }
        before + len
    })
}

/// The aqueduct: a 3-wide water channel at `AQUEDUCT_Y` between stone walls, a beam under it and a pier every 8
/// blocks, with headroom cleared where it cuts through rock. At its end the water falls off the island.
pub(super) fn canal_cell(x: i32, y: i32, z: i32) -> Option<Cell> {
    let (d, s) = canal_dist(x, z);
    if d > 2.6 {
        return None;
    }
    let end = canal_end();
    if s >= end - 0.5 {
        return (d <= 1.5 && (FALL_BOTTOM..=AQUEDUCT_Y).contains(&y))
            .then_some(Cell::Block("water"));
    }
    let wall = Cell::Hook(&TERRACE_STONE);
    match y - AQUEDUCT_Y {
        0 => Some(if d <= 1.4 { Cell::Block("water") } else { wall }),
        1 => Some(if d <= 1.4 { Cell::Air } else { wall }),
        2..=4 => Some(Cell::Air),
        -1 => Some(wall),
        -2 => Some(wall),
        _ => (d > 1.4 && s % 8.0 < 2.0 && column(x, z).is_some_and(|c| y >= c.bottom))
            .then_some(wall),
    }
}
