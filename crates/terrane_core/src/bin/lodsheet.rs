//! Draws the spawn area as one level of detail sees it: each sampled block at its level's cell size, from the
//! generator's own chunks. A dev tool, like `villagesheet`: no window, no GPU. Flat shading, oblique view.
//! Usage: cargo run --release -p terrane_core --bin lodsheet -- [seed] [output folder] [level] [half-width in blocks]
use terrane_core::block::BlockId;
use std::{collections::HashMap, fs, path::PathBuf};
use terrane_core::png;
use terrane_core::{
    block::{Block as B, COLORS},
    chunk::idx,
    gen::Generator,
    plan::WorldPlan,
    ChunkPos, CS,
};

/// Highest block drawn above the plaza ground, and the depth drawn below it.
const ABOVE: i32 = 34;
const BELOW: i32 = 6;

type Quad = [(f32, f32, f32); 4];

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let seed: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(7);
    let out = PathBuf::from(args.get(2).cloned().unwrap_or_else(|| "lodsheet".into()));
    let lod: u8 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(0);
    let half: i32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(60);
    fs::create_dir_all(&out)?;
    let plan = WorldPlan::new(seed);
    let ground = plan.landmarks[0].ground as i32;
    let g = Generator::new(std::sync::Arc::new(plan));
    let cell = 1i32 << lod;
    let span = CS as i32 * cell;
    let mut chunks: HashMap<ChunkPos, Vec<BlockId>> = HashMap::new();
    // The block a level shows at world position (x, y, z): its cell's value, from the level's own chunk.
    let mut sample = |x: i32, y: i32, z: i32| -> BlockId {
        let p = ChunkPos::new(
            lod,
            x.div_euclid(span),
            y.div_euclid(span),
            z.div_euclid(span),
        );
        let d = chunks.entry(p).or_insert_with(|| g.generate(p).to_dense());
        let (ox, oy, oz) = p.origin();
        let (i, j, k) = (
            ((x - ox) / cell) as usize,
            ((y - oy) / cell) as usize,
            ((z - oz) / cell) as usize,
        );
        d[idx(i, j, k)]
    };
    // Cells on the level's grid, from the window's corner to its far corner.
    let (c0, c1) = (-half.div_euclid(cell), half.div_euclid(cell));
    let (y0, y1) = (
        (ground - BELOW).div_euclid(cell),
        (ground + ABOVE).div_euclid(cell),
    );
    let mut vox: Vec<(i32, i32, i32, [u8; 3])> = Vec::new();
    for zc in c0..=c1 {
        for xc in c0..=c1 {
            for yc in y0..=y1 {
                let (x, y, z) = (xc * cell, yc * cell, zc * cell);
                let b = sample(x, y, z);
                if b == B::Air as BlockId {
                    continue;
                }
                let exposed = sample(x + cell, y, z) == 0
                    || sample(x, y + cell, z) == 0
                    || sample(x, y, z + cell) == 0;
                if exposed {
                    vox.push((x, y, z, COLORS[b as usize]));
                }
            }
        }
    }
    let (w, h) = (1400usize, 1000usize);
    let mut img = background(w, h);
    vox.sort_by_key(|v| v.0 + v.1 + v.2);
    let sc0 = |x: f32, y: f32, z: f32| (x - z, (x + z) * 0.5 - y);
    let (mut x0, mut x1, mut y0p, mut y1p) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for &(x, y, z, _) in &vox {
        for (px, pz) in [(x, z), (x + cell, z + cell)] {
            let (sx, sy) = sc0(px as f32, y as f32, pz as f32);
            x0 = x0.min(sx);
            x1 = x1.max(sx);
            y0p = y0p.min(sy);
            y1p = y1p.max(sy);
        }
    }
    let p = ((w as f32 - 40.0) / (x1 - x0)).min((h as f32 - 40.0) / (y1p - y0p));
    let (ox, oy) = (20.0 - x0 * p, 20.0 - y0p * p);
    let s = cell as f32;
    for &(x, y, z, c) in &vox {
        let (x, y, z) = (x as f32, y as f32, z as f32);
        let sc = |px: f32, py: f32, pz: f32| (ox + (px - pz) * p, oy + ((px + pz) * 0.5 - py) * p);
        let faces: [(Quad, f32); 3] = [
            (
                [
                    (x, y + s, z),
                    (x + s, y + s, z),
                    (x + s, y + s, z + s),
                    (x, y + s, z + s),
                ],
                1.0,
            ),
            (
                [
                    (x + s, y, z),
                    (x + s, y + s, z),
                    (x + s, y + s, z + s),
                    (x + s, y, z + s),
                ],
                0.8,
            ),
            (
                [
                    (x, y, z + s),
                    (x + s, y, z + s),
                    (x + s, y + s, z + s),
                    (x, y + s, z + s),
                ],
                0.62,
            ),
        ];
        for (quad, shade) in faces {
            let q: Vec<(f32, f32)> = quad.iter().map(|&(a, b, c2)| sc(a, b, c2)).collect();
            fill(&q, c.map(|v| (v as f32 * shade) as u8), &mut img, w, h);
        }
    }
    let path = out.join(format!("lod{lod}_oblique.png"));
    png::write_rgb(&path, w, h, &img)?;
    println!(
        "seed {seed} level {lod}: {} visible cells, wrote {}",
        vox.len(),
        path.display()
    );
    Ok(())
}

fn background(w: usize, h: usize) -> Vec<u8> {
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
