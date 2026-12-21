//! Offline pictures of the sprite templates: `cargo run --release -p orvale_core --bin spritesheet -- <out_dir>`.
//! Writes `sprites_full.png` and `sprites_half.png` (the far-detail version) plus `names.txt` listing the
//! cells left to right, top to bottom. A small software renderer: the real `fine::mesh` faces, one fixed
//! oblique view, flat face shading toward the blue-purple shade. Not the game's renderer, so judge shapes and
//! colours, not lighting.
//!
//! `spritesheet <out_dir> grass` instead writes `grass_models.png`: every model variant of the grass, fern, dry grass
//! and red shrub families (`grass_models`), as the world draws them (tinted to the meadow's ground, a lightness step of
//! 1), a row per family, at half scale so the two-block plants fit.
use orvale_core::sprites::{all, side_of};
use std::{fs, path::PathBuf};
use terrane_core::fine::{coarse, mesh_greedy_box, Vert};
use terrane_core::png;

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
    if std::env::args().nth(2).as_deref() == Some("grass") {
        return grass_sheet(&out);
    }
    if std::env::args().nth(2).as_deref() == Some("flowers") {
        return flower_sheet(&out);
    }
    if std::env::args().nth(2).as_deref() == Some("angles") {
        return angle_sheet(&out);
    }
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
                mesh_greedy_box(
                    &coarse(&s.voxels),
                    side_of(s.name, s.grid).div_ceil(2),
                    s.grid.div_ceil(2),
                )
            } else {
                mesh_greedy_box(&s.voxels, side_of(s.name, s.grid), s.grid)
            };
            render(
                &mut img,
                w,
                (i % COLS) * CELL,
                (i / COLS) * CELL,
                &verts,
                118.0,
            );
        }
        let name = if half {
            "sprites_half.png"
        } else {
            "sprites_full.png"
        };
        png::write_rgb(&out.join(name), w, h, &img)?;
    }
    let names: Vec<_> = sprites
        .iter()
        .map(|s| {
            let full = mesh_greedy_box(&s.voxels, side_of(s.name, s.grid), s.grid).len();
            let half = mesh_greedy_box(
                &coarse(&s.voxels),
                side_of(s.name, s.grid).div_ceil(2),
                s.grid.div_ceil(2),
            )
            .len();
            format!("{:?} {} full={full} half={half}", s.kind, s.name)
        })
        .collect();
    fs::write(out.join("names.txt"), names.join("\n") + "\n")?;
    println!("wrote {} sprites to {}", sprites.len(), out.display());
    Ok(())
}

/// Orthographic view from the +x/+z side, 30 degrees up. Block units in, pixels out.
fn project(p: [f32; 3], scale: f32, yaw: f32) -> (f32, f32, f32) {
    let pitch = 0.5f32;
    let (x, z) = (p[0] - 0.5, p[2] - 0.5);
    let rx = x * yaw.cos() - z * yaw.sin();
    let rz = x * yaw.sin() + z * yaw.cos();
    let sy = p[1] * pitch.cos() - rz * pitch.sin();
    let depth = rz * pitch.cos() + p[1] * pitch.sin();
    (
        CELL as f32 / 2.0 + rx * scale,
        CELL as f32 * 0.82 - sy * scale,
        depth,
    )
}

fn render(img: &mut [u8], w: usize, ox: usize, oy: usize, verts: &[Vert], scale: f32) {
    render_from(img, w, ox, oy, verts, scale, 0.6);
}

/// `render` seen from the compass angle `yaw`.
fn render_from(
    img: &mut [u8],
    w: usize,
    ox: usize,
    oy: usize,
    verts: &[Vert],
    scale: f32,
    yaw: f32,
) {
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
            t.map(|i| project(ground[i], scale, yaw)),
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
            [
                project(t[0].pos, scale, yaw),
                project(t[1].pos, scale, yaw),
                project(t[2].pos, scale, yaw),
            ],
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

/// The grass families' model variants as the world draws them, a row per family (see the module doc).
fn grass_sheet(out: &std::path::Path) -> std::io::Result<()> {
    use orvale_core::grass_models::FAMILIES;
    let meadow = orvale_core::placement::ground_tint(terrane_core::terrain::Biome::Meadow);
    let entries = orvale_core::sprites::world_entries();
    let cols = FAMILIES.iter().map(|f| f.variants.len()).max().unwrap_or(1);
    let (w, h) = (cols * CELL, FAMILIES.len() * CELL);
    let mut img = vec![0u8; w * h * 3];
    for px in img.chunks_mut(3) {
        px.copy_from_slice(&SKY);
    }
    for (row, f) in FAMILIES.iter().enumerate() {
        for (col, &(name, _)) in f.variants.iter().enumerate() {
            let want = orvale_core::placement::is_tinted(name).then_some(meadow);
            let Some(e) = entries
                .iter()
                .find(|e| e.name == name && e.tint == want && e.step == 1)
            else {
                continue;
            };
            let verts = mesh_greedy_box(&e.voxels, side_of(e.name, e.grid), e.grid);
            render(&mut img, w, col * CELL, row * CELL, &verts, 62.0);
        }
    }
    png::write_rgb(&out.join("grass_models.png"), w, h, &img)?;
    println!("wrote {} families to {}", FAMILIES.len(), out.display());
    Ok(())
}

/// Every flower's three models, a row per species, large.
fn flower_sheet(out: &std::path::Path) -> std::io::Result<()> {
    use orvale_core::flower_models::FAMILIES;
    let cols = 9;
    let rows = FAMILIES.len().div_ceil(3);
    let (w, h) = (cols * CELL, rows * CELL);
    let mut img = vec![0u8; w * h * 3];
    for px in img.chunks_mut(3) {
        px.copy_from_slice(&SKY);
    }
    for (i, f) in FAMILIES.iter().enumerate() {
        for (v, &(name, _)) in f.variants.iter().enumerate() {
            if let Some((verts, _)) = orvale_core::flower_models::meshes(name) {
                let (ox, oy) = (((i % 3) * 3 + v) * CELL, (i / 3) * CELL);
                render(&mut img, w, ox, oy, &verts, 118.0);
            }
        }
    }
    png::write_rgb(&out.join("flowers.png"), w, h, &img)
}

/// Every flower model from eight angles round it (0 to 315 degrees), a row per model: `angles_<model number>.png`.
fn angle_sheet(out: &std::path::Path) -> std::io::Result<()> {
    use orvale_core::flower_models::FAMILIES;
    for v in 0..3 {
        let (w, h) = (8 * CELL, FAMILIES.len() * CELL);
        let mut img = vec![0u8; w * h * 3];
        for px in img.chunks_mut(3) {
            px.copy_from_slice(&SKY);
        }
        for (row, f) in FAMILIES.iter().enumerate() {
            if let Some((verts, _)) = orvale_core::flower_models::meshes(f.variants[v].0) {
                for k in 0..8 {
                    let yaw = k as f32 * std::f32::consts::FRAC_PI_4;
                    render_from(&mut img, w, k * CELL, row * CELL, &verts, 118.0, yaw);
                }
            }
        }
        png::write_rgb(&out.join(format!("angles_{v}.png")), w, h, &img)?;
    }
    Ok(())
}
