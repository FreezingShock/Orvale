//! Door paths (21 Dec 2026): from the gate of every house, mill, barn and shed a three-wide path runs straight out
//! along the way the building faces to the nearest main path, in the Garden's own path palette. Where the ground
//! steps up by a block along it, the lower cell carries a path slab, so the way is a staircase of half steps.
use super::*;

struct Run {
    /// Start of the path (a point on the building's axis, past its site) and the way it runs (a unit step).
    x: i32,
    z: i32,
    step: (i32, i32),
    len: i32,
}

fn runs() -> &'static Vec<Run> {
    static R: std::sync::OnceLock<Vec<Run>> = std::sync::OnceLock::new();
    R.get_or_init(|| {
        let mut v = Vec::new();
        for b in BUILDINGS {
            if matches!(b.kind, Kind::Well | Kind::Silo) {
                continue;
            }
            let (sx, sz) = b.face.front();
            let start = b.r as i32 + 1;
            let mut d = start;
            while d < start + 60 {
                let (x, z) = (b.x + sx * d, b.z + sz * d);
                if column_bare(x, z).is_none() {
                    break;
                }
                // Another site in the way: this door path does not run.
                if BUILDINGS
                    .iter()
                    .any(|o| (o.x, o.z) != (b.x, b.z) && dist(x - o.x, z - o.z) < o.r + 1.0)
                {
                    break;
                }
                if is_walkway_bare(x, z) {
                    v.push(Run {
                        x: b.x + sx * start,
                        z: b.z + sz * start,
                        step: (sx, sz),
                        len: d - start,
                    });
                    break;
                }
                d += 1;
            }
        }
        v
    })
}

/// The cells of every door path, with the cell's way (for the slab test): found once.
fn cells() -> &'static std::collections::HashMap<(i32, i32), (i32, i32)> {
    static C: std::sync::OnceLock<std::collections::HashMap<(i32, i32), (i32, i32)>> =
        std::sync::OnceLock::new();
    C.get_or_init(|| {
        let mut m = std::collections::HashMap::new();
        for r in runs() {
            let (sx, sz) = r.step;
            for i in 0..=r.len {
                for w in -1..=1 {
                    // across = the step turned a quarter.
                    let (x, z) = (r.x + sx * i - sz * w, r.z + sz * i + sx * w);
                    m.insert((x, z), r.step);
                }
            }
        }
        m
    })
}

/// The surface and the block above for a door-path cell, if (`x`, `z`) is one.
pub(super) fn at(x: i32, z: i32, top: i32) -> Option<(Cell, Cell)> {
    let &(sx, sz) = cells().get(&(x, z))?;
    // A cell is a half step when the next cell along the path (either way) is exactly one block higher.
    let higher = |dx: i32, dz: i32| ground_h(x + dx, z + dz) == top + 1;
    let slab = higher(sx, sz) || higher(-sx, -sz);
    let surface = palette::path(x, z, 0.0, 1.7);
    Some((
        surface,
        if slab {
            Cell::Block("path_slab")
        } else {
            Cell::Air
        },
    ))
}
