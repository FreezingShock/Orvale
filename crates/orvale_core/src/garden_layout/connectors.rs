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

/// One door-path cell: the way it runs, its place along the run (0 at the gate) and the run's length, and how far it is
/// from the axis.
#[derive(Clone, Copy)]
struct Spot {
    step: (i32, i32),
    i: i32,
    len: i32,
    w: i32,
}

/// The cells of every door path: found once.
fn cells() -> &'static std::collections::HashMap<(i32, i32), Spot> {
    static C: std::sync::OnceLock<std::collections::HashMap<(i32, i32), Spot>> =
        std::sync::OnceLock::new();
    C.get_or_init(|| {
        let mut m = std::collections::HashMap::new();
        for r in runs() {
            let (sx, sz) = r.step;
            for i in 0..=r.len {
                // The last two cells flare out to five wide where the path joins the main one.
                let half = if i >= r.len - 1 { 2 } else { 1 };
                for w in -half..=half {
                    // across = the step turned a quarter.
                    let (x, z) = (r.x + sx * i - sz * w, r.z + sz * i + sx * w);
                    let spot = Spot {
                        step: r.step,
                        i,
                        len: r.len,
                        w,
                    };
                    m.entry((x, z)).or_insert(spot);
                }
            }
        }
        m
    })
}

/// The slab that goes with a path surface block.
fn slab_for(surface: &str) -> &'static str {
    match surface {
        "cobble" => "cobble_slab",
        "gravel" | "gravel_bricks" => "gravel_slab",
        _ => "path_slab",
    }
}

/// The surface and the block above for a door-path cell, if (`x`, `z`) is one. A hierarchy: a cobbled apron at the
/// gate, then gravel-brick pavers, then the Garden's packed path, whose edge feathers into coarse dirt; the flared
/// mouth takes the main path's own palette so the join has no seam.
pub(super) fn at(x: i32, z: i32, top: i32) -> Option<(Cell, Cell)> {
    let sp = *cells().get(&(x, z))?;
    let (sx, sz) = sp.step;
    let h = hash(x, z, 61);
    let edge = sp.w.abs() == 1;
    let name = if sp.i < 3 {
        "cobble"
    } else if sp.i < 3 + (sp.len / 3).max(2) {
        if edge && h % 3 == 0 {
            "gravel"
        } else {
            "gravel_bricks"
        }
    } else if sp.i >= sp.len - 1 || sp.w.abs() == 2 {
        // The mouth blends into the main path's own mix.
        match palette::path(x, z, 0.0, 1.7) {
            Cell::Block(n) => n,
            _ => "path",
        }
    } else if edge && h % 2 == 0 {
        "coarse_dirt"
    } else {
        "path"
    };
    // A cell is a half step when the next cell along the path (either way) is exactly one block higher.
    let higher = |dx: i32, dz: i32| ground_h(x + dx, z + dz) == top + 1;
    let slab = higher(sx, sz) || higher(-sx, -sz);
    Some((
        Cell::Block(name),
        if slab {
            Cell::Block(slab_for(name))
        } else {
            Cell::Air
        },
    ))
}
