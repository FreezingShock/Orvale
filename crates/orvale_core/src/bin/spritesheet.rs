//! Offline pictures of the sprite templates: `cargo run --release -p orvale_core --bin spritesheet -- <out_dir>`.
//! Writes `sprites_full.png` and `sprites_half.png` (the far-detail version) plus `names.txt` listing the
//! cells left to right, top to bottom. A small software renderer: the real `fine::mesh` faces, one fixed
//! oblique view, flat face shading toward the blue-purple shade. Not the game's renderer, so judge shapes and
//! colours, not lighting.
use orvale_core::sprites::all;
use std::{fs, path::PathBuf};
use terrane_core::fine::{coarse, mesh_greedy, Vert};

const CELL: usize = 150;
const COLS: usize = 6;
const SKY: [u8; 3] = [0x3A, 0x3F, 0x6B];
const GROUND: [u8; 3] = [0x7A, 0x7A, 0x3C];

fn main() -> std::io::Result<()> {
    let out = PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "sprites_out".into()),
    );
    fs::create_dir_all(&out)?;
    let sprites = all();
    let rows = sprites.len().div_ceil(COLS);
    let (w, h) = (COLS * CELL, rows * CELL);
    for half in [false, true] {
        let mut img = vec![0u8; w * h * 3];
        for px in img.chunks_mut(3) {
            px.copy_from_slice(&SKY);
        }
        for (i, s) in sprites.iter().enumerate() {
            let verts = if half {
                mesh_greedy(&coarse(&s.voxels), s.grid.div_ceil(2))
            } else {
                mesh_greedy(&s.voxels, s.grid)
            };
            render(&mut img, w, (i % COLS) * CELL, (i / COLS) * CELL, &verts);
        }
        let name = if half {
            "sprites_half.png"
        } else {
            "sprites_full.png"
        };
        write_png(&out.join(name), w, h, &img)?;
    }
    let names: Vec<_> = sprites
        .iter()
        .map(|s| {
            let full = mesh_greedy(&s.voxels, s.grid).len();
            let half = mesh_greedy(&coarse(&s.voxels), s.grid.div_ceil(2)).len();
            format!("{:?} {} full={full} half={half}", s.kind, s.name)
        })
        .collect();
    fs::write(out.join("names.txt"), names.join("\n") + "\n")?;
    println!("wrote {} sprites to {}", sprites.len(), out.display());
    Ok(())
}

/// Orthographic view from the +x/+z side, 30 degrees up. Block units in, pixels out.
fn project(p: [f32; 3]) -> (f32, f32, f32) {
    let (yaw, pitch) = (0.6f32, 0.5f32);
    let (x, z) = (p[0] - 0.5, p[2] - 0.5);
    let rx = x * yaw.cos() - z * yaw.sin();
    let rz = x * yaw.sin() + z * yaw.cos();
    let sy = p[1] * pitch.cos() - rz * pitch.sin();
    let depth = rz * pitch.cos() + p[1] * pitch.sin();
    let scale = 118.0;
    (
        CELL as f32 / 2.0 + rx * scale,
        CELL as f32 * 0.82 - sy * scale,
        depth,
    )
}

fn render(img: &mut [u8], w: usize, ox: usize, oy: usize, verts: &[Vert]) {
    let mut z = vec![f32::MIN; CELL * CELL];
    // a ground square under the block cell
    let ground = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
    ];
    for t in [[0usize, 1, 2], [0, 2, 3]] {
        tri(
            img,
            w,
            ox,
            oy,
            &mut z,
            t.map(|i| project(ground[i])),
            GROUND,
            -1.0,
        );
    }
    for t in verts.chunks(3) {
        let col = shade(t[0].rgb, t[0].face);
        tri(
            img,
            w,
            ox,
            oy,
            &mut z,
            [project(t[0].pos), project(t[1].pos), project(t[2].pos)],
            col,
            0.0,
        );
    }
}

/// Face shading: top bright, sides stepped, shade pulled toward the blue-purple, never black.
fn shade(c: [u8; 3], face: u8) -> [u8; 3] {
    let (l, shadow) = match face {
        2 => (1.0, 0.0),
        4 => (0.92, 0.06),
        0 => (0.84, 0.12),
        1 => (0.72, 0.2),
        5 => (0.66, 0.26),
        _ => (0.55, 0.35),
    };
    let dusk = [0x3B as f32, 0x35 as f32, 0x50 as f32];
    let m = |i: usize| (c[i] as f32 * l * (1.0 - shadow) + dusk[i] * shadow).min(255.0) as u8;
    [m(0), m(1), m(2)]
}

#[allow(clippy::too_many_arguments)]
fn tri(
    img: &mut [u8],
    w: usize,
    ox: usize,
    oy: usize,
    zb: &mut [f32],
    p: [(f32, f32, f32); 3],
    col: [u8; 3],
    bias: f32,
) {
    let minx = p
        .iter()
        .map(|q| q.0)
        .fold(f32::MAX, f32::min)
        .floor()
        .max(0.0) as usize;
    let maxx = p
        .iter()
        .map(|q| q.0)
        .fold(f32::MIN, f32::max)
        .ceil()
        .min(CELL as f32 - 1.0) as usize;
    let miny = p
        .iter()
        .map(|q| q.1)
        .fold(f32::MAX, f32::min)
        .floor()
        .max(0.0) as usize;
    let maxy = p
        .iter()
        .map(|q| q.1)
        .fold(f32::MIN, f32::max)
        .ceil()
        .min(CELL as f32 - 1.0) as usize;
    let area = (p[1].0 - p[0].0) * (p[2].1 - p[0].1) - (p[2].0 - p[0].0) * (p[1].1 - p[0].1);
    if area.abs() < 1e-6 {
        return;
    }
    for y in miny..=maxy {
        for x in minx..=maxx {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let w0 = ((p[1].0 - fx) * (p[2].1 - fy) - (p[2].0 - fx) * (p[1].1 - fy)) / area;
            let w1 = ((p[2].0 - fx) * (p[0].1 - fy) - (p[0].0 - fx) * (p[2].1 - fy)) / area;
            let w2 = 1.0 - w0 - w1;
            if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                continue;
            }
            // a larger depth is nearer the camera (higher and toward +z), so keep the larger value
            let d = (w0 * p[0].2 + w1 * p[1].2 + w2 * p[2].2) + bias;
            let i = y * CELL + x;
            if d > zb[i] {
                zb[i] = d;
                let o = ((oy + y) * w + ox + x) * 3;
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
