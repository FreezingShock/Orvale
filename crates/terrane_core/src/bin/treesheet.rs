//! Draws the tree species and a forest, from the generator's own output, to PNG files.
//! A dev tool, like `worldmap`: no window, no input, no GPU. It is a stand-in for a game screenshot
//! and shows the blocks as the generator makes them, with plain flat shading.
//! Usage: cargo run --release -p terrane_core --bin treesheet -- [seed] [output folder]
use std::{collections::HashMap, fs, path::PathBuf};
use terrane_core::{
    block::{Block as B, COLORS},
    chunk::idx,
    gen::Generator,
    plan::WorldPlan,
    terrain::{grass_for, Biome},
    tree::{grow, Species, Tree},
    ChunkPos, CS,
};

/// Four corners of a face in block coordinates.
type Quad = [(f32, f32, f32); 4];

/// One cube: its corner in blocks, its size in blocks, and its flat color.
struct Vox {
    x: i32,
    y: i32,
    z: i32,
    s: i32,
    c: [u8; 3],
}

const LEAVES: [u8; 16] = [
    B::ForestGrass as u8,
    B::ForestLight as u8,
    B::OliveGrass as u8,
    B::OliveLight as u8,
    B::Leaf as u8,
    B::LightLeaf as u8,
    B::PineGrass as u8,
    B::LeafMeadow as u8,
    B::LeafForest as u8,
    B::LeafForestLight as u8,
    B::LeafOlive as u8,
    B::LeafOliveLight as u8,
    B::LeafPine as u8,
    B::LeafPineLight as u8,
    B::AutumnLeaf as u8,
    B::GoldLeaf as u8,
];

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let seed: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(7);
    let out = PathBuf::from(args.get(2).cloned().unwrap_or_else(|| "treesheet".into()));
    fs::create_dir_all(&out)?;
    let g = Generator::new(std::sync::Arc::new(WorldPlan::new(seed)));

    // ---- one tile per species, plus a snow-capped spruce ----
    let (tw, th, p) = (300usize, 300usize, 10.0f32);
    let mut sheet = background(tw * 4, th * 2);
    // Each species in the biome it grows in, plus birch in autumn to show the leaf colors change.
    let tiles = [
        (Species::Spruce, Biome::PineForest, false),
        (Species::Spruce, Biome::Snow, true),
        (Species::Oak, Biome::Forest, false),
        (Species::Willow, Biome::Forest, false),
        (Species::Birch, Biome::Forest, false),
        (Species::Maple, Biome::Autumn, false),
        (Species::Palm, Biome::Beach, false),
        (Species::Acacia, Biome::Meadow, false),
    ];
    for (n, &(species, biome, snowy)) in tiles.iter().enumerate() {
        let mut vox = vec![];
        for a in -6..=6 {
            for b in -6..=6 {
                vox.push(Vox {
                    x: a,
                    y: -1,
                    z: b,
                    s: 1,
                    c: COLORS[grass_for(biome) as usize],
                });
            }
        }
        let tree = Tree {
            species,
            x: 0,
            base: 0,
            z: 0,
            biome,
            snowy,
            seed: seed ^ terrane_core::salt::TREE_SUBSEED,
        };
        grow(&tree, &mut |x, y, z, b: B| {
            vox.push(Vox {
                x,
                y,
                z,
                s: 1,
                c: COLORS[b as usize],
            });
        });
        let (col, row) = (n % 4, n / 4);
        let (ox, oy) = ((col * tw + tw / 2) as f32, (row * th + 230) as f32);
        draw(&mut vox, &mut sheet, tw * 4, th * 2, p, ox, oy);
    }
    write_png(&out.join("treesheet_species.png"), tw * 4, th * 2, &sheet)?;

    // ---- a forest: the leafiest 2x2-chunk patch near the origin, at full detail and at level 1 ----
    let (mut best, mut best_n) = ((0, 0), 0usize);
    for cx in (-8..8).step_by(2) {
        for cz in (-8..8).step_by(2) {
            let mut n = 0;
            for dz in 0..2 {
                for dx in 0..2 {
                    for cy in 1..=2 {
                        let d = g
                            .generate(ChunkPos::new(0, cx + dx, cy, cz + dz))
                            .to_dense();
                        n += d.iter().filter(|b| LEAVES.contains(b)).count();
                    }
                }
            }
            if n > best_n {
                best_n = n;
                best = (cx, cz);
            }
        }
    }
    println!(
        "seed {seed}: forest patch at chunk x {}, z {} ({best_n} leaf blocks)",
        best.0, best.1
    );
    let (w, h) = (960usize, 720usize);
    // Full detail: four level-0 chunks covering x and z, y 32..96.
    let mut full = vec![];
    for dz in 0..2 {
        for dx in 0..2 {
            for cy in 1..=2 {
                cubes(&g, 0, &[(best.0 + dx, cy, best.1 + dz)], 32, 96, &mut full);
            }
        }
    }
    let mut img = background(w, h);
    fit(&mut full, &mut img, w, h);
    write_png(&out.join("treesheet_forest_lod0.png"), w, h, &img)?;
    // Level 1: the same ground as one level-1 chunk per 64 blocks.
    let mut far = vec![];
    for cy in 0..=1 {
        cubes(&g, 1, &[(best.0 / 2, cy, best.1 / 2)], 32, 96, &mut far);
    }
    let mut img = background(w, h);
    fit(&mut far, &mut img, w, h);
    write_png(&out.join("treesheet_forest_lod1.png"), w, h, &img)?;
    println!("wrote {}", out.display());
    Ok(())
}

/// Visible cubes of the given chunks at one level: blocks with at least one open face, inside y_lo..y_hi.
fn cubes(
    g: &Generator,
    lod: u8,
    chunks: &[(i32, i32, i32)],
    y_lo: i32,
    y_hi: i32,
    out: &mut Vec<Vox>,
) {
    let cell = 1i32 << lod;
    let mut map: HashMap<(i32, i32, i32), u8> = HashMap::new();
    for &(cx, cy, cz) in chunks {
        let p = ChunkPos::new(lod, cx, cy, cz);
        let dense = g.generate(p).to_dense();
        let (ox, oy, oz) = p.origin();
        for k in 0..CS {
            for j in 0..CS {
                for i in 0..CS {
                    let b = dense[idx(i, j, k)];
                    let y = oy + j as i32 * cell;
                    if b != 0 && y >= y_lo && y < y_hi {
                        map.insert((ox + i as i32 * cell, y, oz + k as i32 * cell), b);
                    }
                }
            }
        }
    }
    for (&(x, y, z), &b) in &map {
        let nb = [
            (x - cell, y, z),
            (x + cell, y, z),
            (x, y - cell, z),
            (x, y + cell, z),
            (x, y, z - cell),
            (x, y, z + cell),
        ];
        if nb.iter().all(|n| map.contains_key(n)) {
            continue;
        }
        out.push(Vox {
            x,
            y,
            z,
            s: cell,
            c: COLORS[b as usize],
        });
    }
}

/// Scale and centre a voxel set so it fills the image.
fn fit(vox: &mut [Vox], img: &mut [u8], w: usize, h: usize) {
    let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for v in vox.iter() {
        for &(x, z) in &[
            (v.x, v.z),
            (v.x + v.s, v.z + v.s),
            (v.x, v.z + v.s),
            (v.x + v.s, v.z),
        ] {
            let sx = (x - z) as f32;
            let sy = (v.x + v.z) as f32 * 0.5 - v.y as f32;
            x0 = x0.min(sx);
            x1 = x1.max(sx);
            y0 = y0.min(sy);
            y1 = y1.max(sy + 2.0);
        }
    }
    let p = ((w as f32 - 40.0) / (x1 - x0)).min((h as f32 - 40.0) / (y1 - y0));
    draw(vox, img, w, h, p, 20.0 - x0 * p, 20.0 - y0 * p);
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

/// Paint cubes back to front. A cube has its top, its +x face and its +z face in view.
fn draw(vox: &mut [Vox], img: &mut [u8], w: usize, h: usize, p: f32, ox: f32, oy: f32) {
    vox.sort_by_key(|v| v.x + v.y + v.z);
    for v in vox.iter() {
        let (x, y, z, s) = (v.x as f32, v.y as f32, v.z as f32, v.s as f32);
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
            let q: Vec<(f32, f32)> = quad.iter().map(|&(a, b, c)| sc(a, b, c)).collect();
            let col = [
                (v.c[0] as f32 * shade) as u8,
                (v.c[1] as f32 * shade) as u8,
                (v.c[2] as f32 * shade) as u8,
            ];
            fill(&q, col, img, w, h);
        }
    }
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

/// Write an RGB image as an uncompressed PNG (stored deflate blocks). No dependencies.
fn write_png(path: &PathBuf, w: usize, h: usize, rgb: &[u8]) -> std::io::Result<()> {
    let mut raw = Vec::with_capacity(h * (w * 3 + 1));
    for y in 0..h {
        raw.push(0);
        raw.extend_from_slice(&rgb[y * w * 3..(y + 1) * w * 3]);
    }
    let mut z = vec![0x78, 0x01];
    let n = raw.chunks(65535).count();
    for (i, c) in raw.chunks(65535).enumerate() {
        z.push(if i + 1 == n { 1 } else { 0 });
        let len = c.len() as u16;
        z.extend_from_slice(&len.to_le_bytes());
        z.extend_from_slice(&(!len).to_le_bytes());
        z.extend_from_slice(c);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &v in &raw {
        a = (a + v as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out = vec![137, 80, 78, 71, 13, 10, 26, 10];
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    png_chunk(&mut out, b"IHDR", &ihdr);
    png_chunk(&mut out, b"IDAT", &z);
    png_chunk(&mut out, b"IEND", &[]);
    fs::write(path, out)
}

fn png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let mut body = kind.to_vec();
    body.extend_from_slice(data);
    out.extend_from_slice(&body);
    out.extend_from_slice(&crc32(&body).to_be_bytes());
}

fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
    }
    !c
}
