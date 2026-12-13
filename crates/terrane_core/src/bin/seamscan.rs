//! Counts see-through ground: pixels where a downward ray finds no solid face, though the world floor lies on it.
//!
//! It meshes the view like the app (`lod::select`, `lod::open_faces`, `World::mesh_seams`), rasterises every solid quad
//! on the CPU and applies the ring crossfade per fragment exactly as `fs_main` does (`lod::keep` with the ordered 4x4
//! dither threshold). A pixel whose ray points down and reaches the floor plane (y = 0, always solid) inside `REACH`
//! blocks must hit something. One that hits nothing is a crack: the fine copy and the coarse copy both dropped it.
//! Needs no GPU, so it is the repeatable check for LOD seams. Water and leaves are not drawn here; ground only.
//!
//! Usage: cargo run --release -p terrane_core --bin seamscan -- [seed ...] [--png DIR] [--radius N]
//! Output: one line per camera pose and one `SEAMSCAN seed S holes H of N pixels (P ppm)` summary per seed.
use std::collections::HashSet;
use terrane_core::{lod, world::World, ChunkPos, CS};

const LEVELS: u8 = 5;
const BUDGET: usize = 768 << 20;
const RW: usize = 480;
const RH: usize = 270;
/// Rays that reach the floor plane farther than this are not judged (the far edge of the view).
const REACH: f32 = 2400.0;
/// Lowest ground anywhere near the scan spots; a downward ray must meet solid by this plane.
const FLOOR_Y: f32 = 30.0;

/// `SEAMSCAN_LEGACY=1` scans the rule before 12 Dec 2026 (both copies fade, no depth push), for a before number.
fn legacy() -> bool {
    std::env::var("SEAMSCAN_LEGACY").is_ok()
}

fn legacy_keep(b: &[lod::Bounds], l: usize, p: [f32; 3], t: f32) -> bool {
    let inside = |x: &lod::Bounds| (0..3).all(|a| p[a] >= x.lo[a] && p[a] < x.hi[a]);
    let inset = |x: &lod::Bounds| {
        (p[0] - x.lo[0])
            .min(x.hi[0] - p[0])
            .min(p[2] - x.lo[2])
            .min(x.hi[2] - p[2])
    };
    if l > 0 && inside(&b[l - 1]) && t < inset(&b[l - 1]) / b[l].size {
        return false;
    }
    if let Some(c) = b.get(l + 1) {
        if inside(c) && t >= inset(&b[l]) / c.size {
            return false;
        }
    }
    true
}

fn unpack(q: u64) -> ([usize; 3], usize, usize, usize) {
    let x = (q & 63) as usize;
    let y = ((q >> 6) & 63) as usize;
    let z = ((q >> 12) & 63) as usize;
    let face = ((q >> 28) & 7) as usize;
    (
        [x, y, z],
        face,
        (((q >> 18) & 31) + 1) as usize,
        (((q >> 23) & 31) + 1) as usize,
    )
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn norm(a: [f32; 3]) -> [f32; 3] {
    let l = dot(a, a).sqrt();
    [a[0] / l, a[1] / l, a[2] / l]
}

struct Eye {
    cam: [f32; 3],
    f: [f32; 3],
    r: [f32; 3],
    u: [f32; 3],
    rays: Vec<[f32; 3]>,
    tanx: f32,
    tany: f32,
}

impl Eye {
    fn new(cam: [f32; 3], look: [f32; 3]) -> Eye {
        let f = norm(look);
        let r = norm([-f[2], 0.0, f[0]]);
        let u = [
            r[1] * f[2] - r[2] * f[1],
            r[2] * f[0] - r[0] * f[2],
            r[0] * f[1] - r[1] * f[0],
        ];
        let tany = (30f32).to_radians().tan();
        let tanx = tany * RW as f32 / RH as f32;
        let mut rays = Vec::with_capacity(RW * RH);
        for py in 0..RH {
            for px in 0..RW {
                let x = (2.0 * (px as f32 + 0.5) / RW as f32 - 1.0) * tanx;
                let y = (1.0 - 2.0 * (py as f32 + 0.5) / RH as f32) * tany;
                rays.push([
                    f[0] + r[0] * x + u[0] * y,
                    f[1] + r[1] * x + u[1] * y,
                    f[2] + r[2] * x + u[2] * y,
                ]);
            }
        }
        Eye {
            cam,
            f,
            r,
            u,
            rays,
            tanx,
            tany,
        }
    }

    fn bounds(&self, corners: &[[f32; 3]; 4]) -> (usize, usize, usize, usize) {
        let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        for c in corners {
            let v = [c[0] - self.cam[0], c[1] - self.cam[1], c[2] - self.cam[2]];
            let z = dot(v, self.f);
            if z <= 0.05 {
                return (0, RW, 0, RH);
            }
            let px = (dot(v, self.r) / (z * self.tanx) + 1.0) * 0.5 * RW as f32;
            let py = (1.0 - dot(v, self.u) / (z * self.tany)) * 0.5 * RH as f32;
            x0 = x0.min(px);
            x1 = x1.max(px);
            y0 = y0.min(py);
            y1 = y1.max(py);
        }
        let clamp = |v: f32, hi: usize| (v.floor().max(0.0) as usize).min(hi);
        (
            clamp(x0, RW),
            (x1.ceil().max(0.0) as usize + 1).min(RW),
            clamp(y0, RH),
            (y1.ceil().max(0.0) as usize + 1).min(RH),
        )
    }
}

/// The shader's ordered 4x4 dither threshold for pixel (x, y).
fn dither(x: usize, y: usize) -> f32 {
    const M: [f32; 16] = [
        0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0,
    ];
    (M[(y & 3) * 4 + (x & 3)] + 0.5) / 16.0
}

fn raster(
    list: &[u64],
    pos: ChunkPos,
    eye: &Eye,
    bounds: &[lod::Bounds],
    crossfade: bool,
    z: &mut [f32],
) {
    let (ox, oy, oz) = pos.origin();
    let origin = [ox as f32, oy as f32, oz as f32];
    let cell = pos.cell() as f32;
    for &q in list {
        let (c, face, w, h) = unpack(q);
        let d = face / 2;
        let plus = face % 2 == 0;
        let (u, v) = ((d + 1) % 3, (d + 2) % 3);
        let sign = if plus { 1.0 } else { -1.0 };
        let plane = origin[d] + (c[d] as f32 + if plus { 1.0 } else { 0.0 }) * cell;
        if sign * (eye.cam[d] - plane) < 0.0 {
            continue;
        }
        let (u0, u1) = (
            origin[u] + c[u] as f32 * cell,
            origin[u] + (c[u] + w) as f32 * cell,
        );
        let (v0, v1) = (
            origin[v] + c[v] as f32 * cell,
            origin[v] + (c[v] + h) as f32 * cell,
        );
        let mut corners = [[0f32; 3]; 4];
        for (i, (cu, cv)) in [(u0, v0), (u1, v0), (u1, v1), (u0, v1)]
            .into_iter()
            .enumerate()
        {
            corners[i][d] = plane;
            corners[i][u] = cu;
            corners[i][v] = cv;
        }
        let (xa, xb, ya, yb) = eye.bounds(&corners);
        for py in ya..yb {
            for px in xa..xb {
                let dir = eye.rays[py * RW + px];
                if dir[d] == 0.0 {
                    continue;
                }
                let t = (plane - eye.cam[d]) / dir[d];
                if t <= 0.0 {
                    continue;
                }
                let hu = eye.cam[u] + dir[u] * t;
                let hv = eye.cam[v] + dir[v] * t;
                if hu < u0 || hu > u1 || hv < v0 || hv > v1 {
                    continue;
                }
                let mut depth = t * dot(dir, eye.f);
                if !legacy() {
                    depth *= lod::coarse_push(pos.lod as u32, depth);
                }
                let i = py * RW + px;
                if depth >= z[i] {
                    continue;
                }
                if crossfade {
                    let mut p = [0f32; 3];
                    p[d] = plane;
                    p[u] = hu;
                    p[v] = hv;
                    if !legacy() && std::env::var("SEAMSCAN_BARE_FACE").is_err() {
                        p = lod::face_point(p, face as u32);
                    }
                    let kept = if legacy() {
                        legacy_keep(bounds, pos.lod as usize, p, dither(px, py))
                    } else {
                        lod::keep(bounds, pos.lod as usize, p, dither(px, py))
                    };
                    if !kept {
                        continue;
                    }
                }
                z[i] = depth;
            }
        }
    }
}

fn main() {
    let mut seeds: Vec<u64> = Vec::new();
    let mut png: Option<String> = None;
    let mut radius = 6;
    let mut crossfade = true;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--png" => png = args.next(),
            "--radius" => radius = args.next().and_then(|s| s.parse().ok()).unwrap_or(6),
            "--no-crossfade" => crossfade = false,
            s => {
                if let Ok(v) = s.parse() {
                    seeds.push(v)
                }
            }
        }
    }
    if seeds.is_empty() {
        seeds = vec![7, 2026, 1];
    }
    for seed in seeds {
        let mut world = World::new(seed, BUDGET, None);
        let (mut holes_all, mut judged_all) = (0usize, 0usize);
        // Spots spread over the map, each looked at from low and high, in four headings, down a little.
        let spots = [(0, 0)];
        for (sx, sz) in spots {
            let ground = world.surface_y(sx, sz, 255).max(47) + 1;
            if ground - 1 > 150 {
                continue;
            }
            // `SEAMSCAN_HEIGHTS=40,120,200` scans a fly-up: heights above the ground at the spot.
            let heights: Vec<i32> = std::env::var("SEAMSCAN_HEIGHTS")
                .ok()
                .map(|v| v.split(',').filter_map(|h| h.trim().parse().ok()).collect())
                .unwrap_or_else(|| vec![40]);
            for height in heights {
                let cam = (sx, ground + height, sz);
                let camf = [cam.0 as f32 + 0.5, cam.1 as f32 + 0.5, cam.2 as f32 + 0.5];
                let selection = lod::select(cam, radius, LEVELS);
                let drawn: HashSet<ChunkPos> = selection.iter().copied().collect();
                let centers: Vec<[i32; 3]> = (0..LEVELS)
                    .map(|l| {
                        let s = (CS as i32) << l;
                        [
                            cam.0.div_euclid(s) & !1,
                            cam.1.div_euclid(s) & !1,
                            cam.2.div_euclid(s) & !1,
                        ]
                    })
                    .collect();
                let bounds = lod::bounds(&centers, radius);
                let meshes: Vec<(ChunkPos, Vec<u64>)> = selection
                    .iter()
                    .map(|&p| (p, world.mesh_seams(p, lod::open_faces(&drawn, p)).quads))
                    .collect();
                for (k, yaw) in [0.3f32, 1.9, 3.5, 5.1].into_iter().enumerate() {
                    for pitch in [-0.06f32, -0.25] {
                        let look = [
                            yaw.cos() * pitch.cos(),
                            pitch.sin(),
                            yaw.sin() * pitch.cos(),
                        ];
                        let eye = Eye::new(camf, look);
                        let mut z = vec![f32::INFINITY; RW * RH];
                        for (p, quads) in &meshes {
                            raster(quads, *p, &eye, &bounds, crossfade, &mut z);
                        }
                        let (mut judged, mut holes) = (0usize, 0usize);
                        let mut img = vec![0u8; RW * RH * 3];
                        for i in 0..RW * RH {
                            let dir = eye.rays[i];
                            let hit = z[i].is_finite();
                            let down = dir[1] < 0.0;
                            let far = if down {
                                ((camf[1] - FLOOR_Y) / -dir[1]) * dot(dir, dir).sqrt()
                            } else {
                                f32::INFINITY
                            };
                            let ok = down && far < REACH;
                            let hole = ok && !hit;
                            if ok {
                                judged += 1;
                            }
                            if hole {
                                holes += 1;
                            }
                            let c = if hole {
                                [255, 0, 255]
                            } else if hit {
                                let g = (255.0 * (1.0 - (z[i] / 3000.0).min(1.0))) as u8;
                                [g / 2, g, g / 2]
                            } else {
                                [20, 20, 60]
                            };
                            img[i * 3..i * 3 + 3].copy_from_slice(&c);
                        }
                        holes_all += holes;
                        judged_all += judged;
                        if holes > 0 {
                            println!(
                                "seed {seed} spot ({sx},{sz}) h{height} yaw{k} pitch {pitch}: holes {holes} of {judged}"
                            );
                        }
                        if let (Some(dir), true) = (&png, holes > 0) {
                            let _ = std::fs::create_dir_all(dir);
                            let path = format!(
                                "{dir}/s{seed}_{sx}_{sz}_h{height}_y{k}_p{}.ppm",
                                (pitch * 100.0) as i32
                            );
                            let mut out = format!("P6\n{RW} {RH}\n255\n").into_bytes();
                            out.extend_from_slice(&img);
                            let _ = std::fs::write(path, out);
                        }
                    }
                }
            }
        }
        println!(
            "SEAMSCAN seed {seed} holes {holes_all} of {judged_all} pixels ({:.0} ppm)",
            1e6 * holes_all as f64 / judged_all.max(1) as f64
        );
    }
}
