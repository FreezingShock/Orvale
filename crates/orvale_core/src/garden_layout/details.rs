//! Small details that make the land feel lived in: lamp posts along the avenue and round the well, and more to come
//! (stepping stones, flower borders, signposts).
use super::*;

/// Lamp positions round the central well (x, z).
const WELL_LAMPS: [(i32, i32); 4] = [(7, 3), (17, 3), (7, 13), (17, 13)];

/// A lamp post: a fence post three high with a lantern on top, standing on the ground at (`x`, `z`).
fn lamp_post(x: i32, y: i32, z: i32, ground: i32) -> Cell {
    let _ = (x, z);
    match y - ground {
        1..=3 => Cell::Block("plank_fence"),
        _ => Cell::Block("lantern"),
    }
}

/// The lamp posts: one every 14 blocks along the winding avenue, alternating sides, and four round the well.
pub(super) fn detail_cell(x: i32, y: i32, z: i32) -> Option<Cell> {
    if z.rem_euclid(14) == 0 && z < ENTRY[1] - 26 && z > -130 {
        let side = if (z / 14) % 2 == 0 { 2.9 } else { -2.9 };
        if x == (avenue_x(z) + side).round() as i32 {
            let ground = ground_h(x, z);
            if (ground + 1..=ground + 4).contains(&y) {
                return Some(lamp_post(x, y, z, ground));
            }
        }
    }
    if trail_ends().contains(&(x, z)) {
        let ground = ground_h(x, z);
        if (ground + 1..=ground + 4).contains(&y) {
            return Some(lamp_post(x, y, z, ground));
        }
    }
    if WELL_LAMPS.contains(&(x, z)) {
        let ground = ground_h(x, z);
        if (ground + 1..=ground + 4).contains(&y) {
            return Some(lamp_post(x, y, z, ground));
        }
    }
    None
}

/// Where a path runs out into the wild coast or the foothills it ends at a trailhead: one lamp post per run-out, so
/// no path just stops. Found once by scanning the paths (a cluster of path cells next to wild ground is one end).
fn trail_ends() -> &'static std::collections::HashSet<(i32, i32)> {
    use std::collections::{HashSet, VecDeque};
    static ENDS: std::sync::OnceLock<HashSet<(i32, i32)>> = std::sync::OnceLock::new();
    ENDS.get_or_init(|| {
        let mut cells: HashSet<(i32, i32)> = HashSet::new();
        for x in -BORDER_HALF..=BORDER_HALF {
            for z in -BORDER_HALF..=BORDER_HALF {
                let Some(c) = column(x, z) else { continue };
                if c.zone == Zone::Path && matches!(c.surface, Cell::Block("path")) {
                    let wild = |dx: i32, dz: i32| {
                        column(x + dx, z + dz).is_some_and(|o| {
                            matches!(o.zone, Zone::Wilds | Zone::Foothill | Zone::Rock)
                        })
                    };
                    if wild(1, 0) || wild(-1, 0) || wild(0, 1) || wild(0, -1) {
                        cells.insert((x, z));
                    }
                }
            }
        }
        let mut seen: HashSet<(i32, i32)> = HashSet::new();
        let mut posts = HashSet::new();
        let mut sorted: Vec<(i32, i32)> = cells.iter().copied().collect();
        sorted.sort();
        for e in sorted {
            if !seen.insert(e) {
                continue;
            }
            posts.insert(e);
            let mut q = VecDeque::from([e]);
            while let Some((x, z)) = q.pop_front() {
                for dx in -2..=2 {
                    for dz in -2..=2 {
                        let nb = (x + dx, z + dz);
                        if cells.contains(&nb) && seen.insert(nb) {
                            q.push_back(nb);
                        }
                    }
                }
            }
        }
        posts
    })
}

/// How many trailheads there are (for the tests).
pub(super) fn trail_end_count() -> usize {
    trail_ends().len()
}

#[cfg(test)]
pub(super) fn trail_ends_for_test() -> Vec<(i32, i32)> {
    let mut v: Vec<(i32, i32)> = trail_ends().iter().copied().collect();
    v.sort();
    v
}
