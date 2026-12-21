//! Offline pictures of the villagers and their job blocks:
//! `cargo run --release -p orvale_core --bin villagerlook -- <out_dir>`.
//! Writes `villagers.png` (every trade, three-quarter front), `faces.png` (the eight faces), `backs.png` (every trade
//! from behind) and `stations.png` (the new job blocks). A small software renderer, flat face shading toward the
//! blue-purple shade: judge shapes and colours, not lighting.
use orvale_core::villagers::look::{rig, VillagerKey, FACES};
use orvale_core::villagers::{stations, Job};
use std::collections::HashMap;
use std::{fs, path::PathBuf};
use terrane_core::png;

const BG: [u8; 3] = [0x3A, 0x3F, 0x6B];
const GROUND: [u8; 3] = [0x6E, 0x86, 0x4E];

/// A voxel set: position (in voxel units) to colour, and the size of one voxel in blocks.
struct Model {
    cells: HashMap<[i32; 3], [u8; 3]>,
    unit: f32,
}

fn figure(key: VillagerKey) -> Model {
    let r = rig(key);
    let mut cells = HashMap::new();
    for p in r.parts {
        for c in p.cells {
            cells.insert([c.p[0] as i32, c.p[1] as i32, c.p[2] as i32], c.rgb);
        }
    }
    Model {
        cells,
        unit: r.scale,
    }
}

fn station(sprite: &str) -> Model {
    let mut cells = HashMap::new();
    for v in stations::voxels(sprite).unwrap() {
        cells.insert([v.x as i32 - 8, v.y as i32, v.z as i32 - 8], v.rgb);
    }
    Model {
        cells,
        unit: 1.0 / 16.0,
    }
}

struct Canvas {
    w: usize,
    h: usize,
    img: Vec<u8>,
    z: Vec<f32>,
}

impl Canvas {
    fn new(w: usize, h: usize) -> Canvas {
        let mut img = vec![0u8; w * h * 3];
        for y in 0..h {
            for x in 0..w {
                // A soft dusk gradient, sunset at the bottom.
                let t = y as f32 / h as f32;
                let c = [
                    BG[0] as f32 + t * 70.0,
                    BG[1] as f32 + t * 40.0,
                    BG[2] as f32 + t * 10.0,
                ];
                img[(y * w + x) * 3..][..3].copy_from_slice(&c.map(|v| v.min(255.0) as u8));
            }
        }
        Canvas {
            w,
            h,
            img,
            z: vec![f32::MIN; w * h],
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn tri(&mut self, p: [(f32, f32, f32); 3], col: [u8; 3], clip: (usize, usize, usize, usize)) {
        let (cx0, cy0, cx1, cy1) = clip;
        let minx = p
            .iter()
            .map(|q| q.0)
            .fold(f32::MAX, f32::min)
            .floor()
            .max(cx0 as f32) as usize;
        let maxx = p
            .iter()
            .map(|q| q.0)
            .fold(f32::MIN, f32::max)
            .ceil()
            .min(cx1 as f32 - 1.0) as usize;
        let miny = p
            .iter()
            .map(|q| q.1)
            .fold(f32::MAX, f32::min)
            .floor()
            .max(cy0 as f32) as usize;
        let maxy = p
            .iter()
            .map(|q| q.1)
            .fold(f32::MIN, f32::max)
            .ceil()
            .min(cy1 as f32 - 1.0) as usize;
        let area = (p[1].0 - p[0].0) * (p[2].1 - p[0].1) - (p[2].0 - p[0].0) * (p[1].1 - p[0].1);
        if area.abs() < 1e-6 || minx > maxx || miny > maxy {
            return;
        }
        for y in miny..=maxy {
            for x in minx..=maxx {
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let w0 = ((p[1].0 - fx) * (p[2].1 - fy) - (p[2].0 - fx) * (p[1].1 - fy)) / area;
                let w1 = ((p[2].0 - fx) * (p[0].1 - fy) - (p[0].0 - fx) * (p[2].1 - fy)) / area;
                let w2 = 1.0 - w0 - w1;
                if w0 < -1e-4 || w1 < -1e-4 || w2 < -1e-4 {
                    continue;
                }
                let d = w0 * p[0].2 + w1 * p[1].2 + w2 * p[2].2;
                let i = y * self.w + x;
                if d > self.z[i] {
                    self.z[i] = d;
                    self.img[i * 3..][..3].copy_from_slice(&col);
                }
            }
        }
    }

    /// Draws a model in the cell at (ox, oy) of size (cw, ch), turned by `yaw` radians, `scale` pixels per block.
    fn draw(
        &mut self,
        m: &Model,
        ox: usize,
        oy: usize,
        cw: usize,
        ch: usize,
        yaw: f32,
        scale: f32,
    ) {
        let pitch = 0.32f32;
        let clip = (ox, oy, ox + cw, oy + ch);
        let proj = |p: [f32; 3]| {
            let rx = p[0] * yaw.cos() + p[2] * yaw.sin();
            let rz = -p[0] * yaw.sin() + p[2] * yaw.cos();
            let sy = p[1] * pitch.cos() - rz * pitch.sin();
            let depth = rz * pitch.cos() + p[1] * pitch.sin();
            (
                ox as f32 + cw as f32 / 2.0 - rx * scale,
                oy as f32 + ch as f32 * 0.86 - sy * scale,
                depth,
            )
        };
        // A ground disc.
        let n = 24;
        for i in 0..n {
            let a0 = i as f32 / n as f32 * std::f32::consts::TAU;
            let a1 = (i + 1) as f32 / n as f32 * std::f32::consts::TAU;
            let r = 0.75;
            self.tri(
                [
                    proj([0.0, 0.0, 0.0]),
                    proj([a0.cos() * r, 0.0, a0.sin() * r]),
                    proj([a1.cos() * r, 0.0, a1.sin() * r]),
                ]
                .map(|(x, y, d)| (x, y, d - 100.0)),
                GROUND,
                clip,
            );
        }
        let u = m.unit;
        // Six faces: normal, then the four corners in order.
        let faces: [([i32; 3], [[f32; 3]; 4], f32); 6] = [
            (
                [0, 1, 0],
                [[0., 1., 0.], [1., 1., 0.], [1., 1., 1.], [0., 1., 1.]],
                1.0,
            ),
            (
                [0, -1, 0],
                [[0., 0., 0.], [1., 0., 0.], [1., 0., 1.], [0., 0., 1.]],
                0.5,
            ),
            (
                [1, 0, 0],
                [[1., 0., 0.], [1., 1., 0.], [1., 1., 1.], [1., 0., 1.]],
                0.80,
            ),
            (
                [-1, 0, 0],
                [[0., 0., 0.], [0., 1., 0.], [0., 1., 1.], [0., 0., 1.]],
                0.80,
            ),
            (
                [0, 0, 1],
                [[0., 0., 1.], [1., 0., 1.], [1., 1., 1.], [0., 1., 1.]],
                0.90,
            ),
            (
                [0, 0, -1],
                [[0., 0., 0.], [1., 0., 0.], [1., 1., 0.], [0., 1., 0.]],
                0.66,
            ),
        ];
        let dusk = [0x3B as f32, 0x35 as f32, 0x50 as f32];
        for (p, &rgb) in &m.cells {
            for (nrm, corners, lum) in &faces {
                if m.cells
                    .contains_key(&[p[0] + nrm[0], p[1] + nrm[1], p[2] + nrm[2]])
                {
                    continue;
                }
                // Side faces on the right of the view a touch darker than the left.
                let side = if nrm[0] != 0 {
                    if (nrm[0] as f32) * yaw.cos() > 0.0 {
                        0.72
                    } else {
                        0.88
                    }
                } else {
                    *lum
                };
                let sh = 1.0 - side;
                let col = [0, 1, 2].map(|i| {
                    (rgb[i] as f32 * side * (1.0 - sh * 0.5) + dusk[i] * sh * 0.5).min(255.0) as u8
                });
                let q = corners.map(|c| {
                    proj([
                        (p[0] as f32 + c[0]) * u,
                        (p[1] as f32 + c[1]) * u,
                        (p[2] as f32 + c[2]) * u,
                    ])
                });
                self.tri([q[0], q[1], q[2]], col, clip);
                self.tri([q[0], q[2], q[3]], col, clip);
            }
        }
    }
}

fn main() -> std::io::Result<()> {
    let out = PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "villager_out".into()),
    );
    fs::create_dir_all(&out)?;
    let (cw, ch, scale) = (220usize, 320usize, 120.0f32);
    // Every trade, faces cycling, three-quarter front and from behind.
    for (file, yaw) in [
        ("villagers.png", 0.55f32),
        ("backs.png", 0.55 + std::f32::consts::PI),
    ] {
        let cols = 8;
        let rows = Job::ALL.len().div_ceil(cols);
        let mut c = Canvas::new(cols * cw, rows * ch);
        for (i, job) in Job::ALL.into_iter().enumerate() {
            let key = VillagerKey {
                job,
                face: (i % FACES.len()) as u8,
            };
            c.draw(
                &figure(key),
                (i % cols) * cw,
                (i / cols) * ch,
                cw,
                ch,
                yaw,
                scale,
            );
        }
        png::write_rgb(&out.join(file), c.w, c.h, &c.img)?;
    }
    // The eight faces, close.
    {
        let (fw, fh) = (220usize, 320usize);
        let mut c = Canvas::new(8 * fw, fh);
        for f in 0..8u8 {
            c.draw(
                &figure(VillagerKey {
                    job: Job::Wanderer,
                    face: f,
                }),
                f as usize * fw,
                0,
                fw,
                fh,
                0.35,
                120.0,
            );
        }
        png::write_rgb(&out.join("faces.png"), c.w, c.h, &c.img)?;
    }
    // The new job blocks, each beside its trade.
    {
        let n = stations::STATIONS.len();
        let mut c = Canvas::new(n * 2 * 200, 300);
        for (i, s) in stations::STATIONS.iter().enumerate() {
            let job = Job::ALL
                .into_iter()
                .find(|j| j.workstation() == Some(s.name))
                .unwrap();
            c.draw(
                &station(&format!("model_{}", s.name)),
                i * 400,
                0,
                200,
                300,
                0.6,
                150.0,
            );
            c.draw(
                &figure(VillagerKey { job, face: i as u8 }),
                i * 400 + 200,
                0,
                200,
                300,
                0.55,
                120.0,
            );
        }
        png::write_rgb(&out.join("stations.png"), c.w, c.h, &c.img)?;
    }
    println!("wrote villager sheets to {}", out.display());
    Ok(())
}
