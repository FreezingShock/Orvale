//! Draws the spawn village from the generator's own output, to PNG files: an oblique view and a top-down map.
//! A dev tool, like `treesheet`: no window, no input, no GPU. Flat shading, no textures.
//! Usage: cargo run --release -p terrane_core --bin villagesheet -- [seed] [output folder] [half-width in blocks]
use std::{fs, path::PathBuf, sync::Arc};
use terrane_core::block::BlockId;
use terrane_core::png;
/// Four corners of a face, in blocks.
type Quad = [(f32, f32, f32); 4];

use orvale_core::village::SPAWN;
use terrane_core::{
    block::{Block as B, COLORS},
    plan::WorldPlan,
    world::World,
};

/// Highest block drawn above the plaza ground, in blocks.
const ABOVE: i32 = 34;
/// Blocks drawn below the plaza ground, to show the edge of the plateau.
const BELOW: i32 = 6;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let seed: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(7);
    let out = PathBuf::from(
        args.get(2)
            .cloned()
            .unwrap_or_else(|| "villagesheet".into()),
    );
    let half: i32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(60);
    fs::create_dir_all(&out)?;
    let plan = WorldPlan::with_spawn(seed, &SPAWN);
    let ground = plan.landmarks[0].ground as i32;
    // The window is centred on the plaza, which is the origin on most seeds.
    let (px, pz) = (plan.landmarks[0].x, plan.landmarks[0].z);
    let mut world = World::with_plan(Arc::new(WorldPlan::with_spawn(seed, &SPAWN)), 1 << 28, None);

    // Sample the window once. A voxel is drawn when it is solid and has air on its +x, +y or +z side,
    // which is every face the oblique view can see.
    let (y0, y1) = (ground - BELOW, ground + ABOVE);
    let n = (2 * half) as usize;
    let mut cols = vec![0 as BlockId; n * n]; // top block per column, for the top-down map
    let mut vox: Vec<(i32, i32, i32, [u8; 3])> = Vec::new();
    // One extra row and column so the +x and +z neighbours of the last column are sampled too.
    let m = n + 1;
    let h = (y1 - y0 + 2) as usize;
    let mut grid = vec![0 as BlockId; m * m * h];
    let at = |x: i32, y: i32, z: i32| {
        ((x + half) as usize * m + (z + half) as usize) * h + (y - y0) as usize
    };
    for z in -half..=half {
        for x in -half..=half {
            for y in y0..=y1 + 1 {
                grid[at(x, y, z)] = world.get_block(x + px, y, z + pz);
            }
        }
    }
    for z in -half..half {
        for x in -half..half {
            let mut top = B::Air as BlockId;
            for y in (y0..=y1).rev() {
                let b = grid[at(x, y, z)];
                if b != B::Air as BlockId {
                    top = b;
                    break;
                }
            }
            cols[(x + half) as usize * n + (z + half) as usize] = top;
            for y in y0..=y1 {
                let b = grid[at(x, y, z)];
                if b == B::Air as BlockId {
                    continue;
                }
                let exposed = grid[at(x + 1, y, z)] == 0
                    || grid[at(x, y + 1, z)] == 0
                    || grid[at(x, y, z + 1)] == 0;
                if exposed {
                    vox.push((
                        x,
                        y,
                        z,
                        COLORS.get(b as usize).copied().unwrap_or([128, 128, 128]),
                    ));
                }
            }
        }
    }

    // ---- oblique view, from the +x +z side, painted back to front ----
    let (w, hh) = (1400usize, 1000usize);
    let mut img = background(w, hh);
    vox.sort_by_key(|v| v.0 + v.1 + v.2);
    let (mut x0, mut x1, mut y0p, mut y1p) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    let sc0 = |x: f32, y: f32, z: f32| ((x - z), (x + z) * 0.5 - y);
    for &(x, y, z, _) in &vox {
        for (px, pz) in [(x, z), (x + 1, z + 1)] {
            let (sx, sy) = sc0(px as f32, y as f32, pz as f32);
            x0 = x0.min(sx);
            x1 = x1.max(sx);
            y0p = y0p.min(sy);
            y1p = y1p.max(sy);
        }
    }
    let p = ((w as f32 - 40.0) / (x1 - x0)).min((hh as f32 - 40.0) / (y1p - y0p));
    let (ox, oy) = (20.0 - x0 * p, 20.0 - y0p * p);
    for &(x, y, z, c) in &vox {
        let (x, y, z) = (x as f32, y as f32, z as f32);
        let sc = |px: f32, py: f32, pz: f32| (ox + (px - pz) * p, oy + ((px + pz) * 0.5 - py) * p);
        let faces: [(Quad, f32); 3] = [
            (
                [
                    (x, y + 1.0, z),
                    (x + 1.0, y + 1.0, z),
                    (x + 1.0, y + 1.0, z + 1.0),
                    (x, y + 1.0, z + 1.0),
                ],
                1.0,
            ),
            (
                [
                    (x + 1.0, y, z),
                    (x + 1.0, y + 1.0, z),
                    (x + 1.0, y + 1.0, z + 1.0),
                    (x + 1.0, y, z + 1.0),
                ],
                0.8,
            ),
            (
                [
                    (x, y, z + 1.0),
                    (x + 1.0, y, z + 1.0),
                    (x + 1.0, y + 1.0, z + 1.0),
                    (x, y + 1.0, z + 1.0),
                ],
                0.62,
            ),
        ];
        for (quad, shade) in faces {
            let q: Vec<(f32, f32)> = quad.iter().map(|&(a, b, c2)| sc(a, b, c2)).collect();
            let col = c.map(|v| (v as f32 * shade) as u8);
            fill(&q, col, &mut img, w, hh);
        }
    }
    png::write_rgb(&out.join("village_oblique.png"), w, hh, &img)?;

    // ---- top-down map: top block colour, shaded by the slope to the west and north ----
    let s = 8usize;
    let (mw, mh) = (n * s, n * s);
    let mut map = vec![0u8; mw * mh * 3];
    for z in 0..n {
        for x in 0..n {
            let b = cols[x * n + z];
            let hgt = |xx: i64, zz: i64| -> i64 {
                if xx < 0 || zz < 0 || xx >= n as i64 || zz >= n as i64 {
                    return 0;
                }
                let (xx, zz) = (xx as usize, zz as usize);
                (0..h)
                    .rev()
                    .find(|&j| grid[(xx * m + zz) * h + j] != 0)
                    .unwrap_or(0) as i64
            };
            let me = hgt(x as i64, z as i64);
            let slope = (hgt(x as i64 - 1, z as i64) - me) + (hgt(x as i64, z as i64 - 1) - me);
            let shade = (1.0 + (slope as f32 * 0.08)).clamp(0.6, 1.25);
            let c = COLORS
                .get(b as usize)
                .copied()
                .unwrap_or([128, 128, 128])
                .map(|v| (v as f32 * shade).min(255.0) as u8);
            for dz in 0..s {
                for dx in 0..s {
                    let o = ((z * s + dz) * mw + x * s + dx) * 3;
                    map[o..o + 3].copy_from_slice(&c);
                }
            }
        }
    }
    png::write_rgb(&out.join("village_top.png"), mw, mh, &map)?;
    println!(
        "seed {seed}: spawn ground {ground}, window {}x{} blocks, {} visible voxels; wrote {}",
        n,
        n,
        vox.len(),
        out.display()
    );
    Ok(())
}

fn background(w: usize, h: usize) -> Vec<u8> {
    // Sunset: deep blue-purple overhead, warm light at the horizon.
    let (top, bot) = ([46u8, 52, 78], [246u8, 176, 96]);
    let mut img = vec![0u8; w * h * 3];
    for y in 0..h {
        let t = y as f32 / h as f32;
        for x in 0..w {
            for c in 0..3 {
                img[(y * w + x) * 3 + c] =
                    (top[c] as f32 + (bot[c] as f32 - top[c] as f32) * t) as u8;
            }
        }
    }
    img
}

/// Fill a convex quad, pixel centres inside all four edges.
fn fill(q: &[(f32, f32)], col: [u8; 3], img: &mut [u8], w: usize, h: usize) {
    let minx = q
        .iter()
        .map(|p| p.0)
        .fold(f32::MAX, f32::min)
        .floor()
        .max(0.0) as usize;
    let maxx = (q
        .iter()
        .map(|p| p.0)
        .fold(f32::MIN, f32::max)
        .ceil()
        .max(0.0) as usize)
        .min(w - 1);
    let miny = q
        .iter()
        .map(|p| p.1)
        .fold(f32::MAX, f32::min)
        .floor()
        .max(0.0) as usize;
    let maxy = (q
        .iter()
        .map(|p| p.1)
        .fold(f32::MIN, f32::max)
        .ceil()
        .max(0.0) as usize)
        .min(h - 1);
    for py in miny..=maxy {
        for px in minx..=maxx {
            let (cx, cy) = (px as f32 + 0.5, py as f32 + 0.5);
            let (mut pos, mut neg) = (false, false);
            for i in 0..4 {
                let (a, b) = (q[i], q[(i + 1) % 4]);
                let cr = (b.0 - a.0) * (cy - a.1) - (b.1 - a.1) * (cx - a.0);
                if cr > 0.0 {
                    pos = true;
                } else if cr < 0.0 {
                    neg = true;
                }
            }
            if !(pos && neg) {
                let o = (py * w + px) * 3;
                img[o..o + 3].copy_from_slice(&col);
            }
        }
    }
}
