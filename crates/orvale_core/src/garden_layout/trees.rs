//! Old-growth oaks along the coast, found once and read by `cell`.
use super::*;

/// Old-growth oaks grow along the coast, in the wild band. Anchors are on a jittered 16-block grid, found once.
pub(super) const TREE_GRID: i32 = 16;

#[derive(Clone, Copy)]
pub(super) struct Tree {
    pub(super) x: i32,
    pub(super) z: i32,
    pub(super) y0: i32,
    pub(super) h: i32,
    pub(super) seed: u64,
}

pub(super) fn trees() -> &'static std::collections::HashMap<(i32, i32), Tree> {
    static T: std::sync::OnceLock<std::collections::HashMap<(i32, i32), Tree>> =
        std::sync::OnceLock::new();
    T.get_or_init(|| {
        let mut m = std::collections::HashMap::new();
        let n = BORDER_HALF / TREE_GRID + 1;
        for gi in -n..=n {
            for gj in -n..=n {
                let h = hash(gi, gj, 50);
                if h % 100 >= 85 {
                    continue;
                }
                let x = gi * TREE_GRID + ((h >> 8) % TREE_GRID as u64) as i32;
                let z = gj * TREE_GRID + ((h >> 20) % TREE_GRID as u64) as i32;
                let inside = R_ISLAND - edge_r(x, z);
                if !(7.0..=26.0).contains(&inside) {
                    continue;
                }
                if let Some(c) = column(x, z) {
                    if c.zone == Zone::Wilds {
                        m.insert(
                            (gi, gj),
                            Tree {
                                x,
                                z,
                                y0: c.top,
                                h: 15 + ((h >> 32) % 8) as i32,
                                seed: h,
                            },
                        );
                    }
                }
            }
        }
        m
    })
}

/// A tree's block at an offset from its trunk base (`dy` >= 1): flared roots, a 3x3 trunk, four limbs that bend
/// outward, and a wide crown of leaves with gaps in it.
pub(super) fn oak_cell(t: &Tree, dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    let trunk = Cell::Block("trunk");
    if dy <= 3 && dx.abs() <= 2 && dz.abs() <= 2 && dx.abs() + dz.abs() <= 3 {
        return Some(trunk); // flared roots
    }
    if dy <= t.h && dx.abs() <= 1 && dz.abs() <= 1 {
        return Some(trunk);
    }
    // Limbs.
    let mut ends = [(0, 0, 0); 4];
    for (k, (ux, uz)) in [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().enumerate() {
        let start = t.h - 6 + (k as i32 * 2 + (t.seed >> (k * 5)) as i32 % 3) % 5;
        let len = 6 + ((t.seed >> (10 + k * 3)) % 3) as i32;
        for i in 2..=len {
            let (lx, ly, lz) = (ux * i, start + i / 2, uz * i);
            if (dx, dy, dz) == (lx, ly, lz) {
                return Some(trunk);
            }
        }
        ends[k] = (ux * len, start + len / 2 + 1, uz * len);
    }
    // Crown: one big blob over the top, a smaller one at the end of each limb.
    let blob = |cx: i32, cy: i32, cz: i32, r: f64| {
        let (a, b, c) = ((dx - cx) as f64, (dy - cy) as f64 * 1.5, (dz - cz) as f64);
        a * a + b * b + c * c <= r * r
    };
    let in_crown =
        blob(0, t.h + 2, 0, 7.5) || ends.iter().any(|&(ex, ey, ez)| blob(ex, ey + 1, ez, 5.0));
    if in_crown {
        let h = hash(dx + t.x, dy * 131 + dz + t.z, 51) % 100;
        if h < 14 {
            return None; // gap
        }
        return Some(Cell::Block(if h > 88 { "light_leaf" } else { "leaf" }));
    }
    None
}

/// The (x, z) of every old oak's trunk, sorted.
pub fn tree_positions() -> Vec<[i32; 2]> {
    let mut v: Vec<[i32; 2]> = trees().values().map(|t| [t.x, t.z]).collect();
    v.sort();
    v
}

pub(super) fn tree_cell(x: i32, y: i32, z: i32) -> Option<Cell> {
    let (gi, gj) = (x.div_euclid(TREE_GRID), z.div_euclid(TREE_GRID));
    for di in -1..=1 {
        for dj in -1..=1 {
            if let Some(t) = trees().get(&(gi + di, gj + dj)) {
                let (dx, dy, dz) = (x - t.x, y - t.y0, z - t.z);
                if dy >= 1 && dy <= t.h + 12 && dx.abs() <= 13 && dz.abs() <= 13 {
                    if let Some(c) = oak_cell(t, dx, dy, dz) {
                        return Some(c);
                    }
                }
            }
        }
    }
    None
}
