//! Counts the faces the app draws for a view, and how many of them face away from the camera.
//! It meshes the whole view (the same radius and levels as the app, before frustum culling) and,
//! for each draw list, reports:
//! - `quads`: faces in the list,
//! - `back`: faces whose normal points away from the camera (exact, per quad),
//! - `kept`: faces left after per-direction chunk buckets (a chunk keeps a direction only when the
//!   camera is on that side of the chunk, which is what the GPU would draw with bucket culling).
//!
//! Usage: cargo run --release -p terrane_core --bin cullcount -- [seed]
use std::collections::HashSet;
use terrane_core::{lod, world::World, ChunkPos, CS};

const VIEW_RADIUS: i32 = 6; // same as terrane_app
const VIEW_LEVELS: u8 = 5; // same as terrane_app
const BUDGET: usize = 768 << 20;

#[derive(Clone, Copy, Default)]
struct Tally {
    quads: usize,
    back: usize,
    kept: usize,
    /// Faces on a chunk side the mesher left open (level boundary, or the world floor is never open).
    open_side: usize,
}

impl Tally {
    fn add(&mut self, o: &Tally) {
        self.quads += o.quads;
        self.back += o.back;
        self.kept += o.kept;
        self.open_side += o.open_side;
    }
}

/// Unpacks a quad: local x, y, z, width, height, face. Face 2d is the +d side, 2d+1 the -d side.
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

/// Tallies one list of quads of chunk `pos` for camera `cam` (world blocks, as floats).
fn tally(list: &[u64], pos: ChunkPos, open: [bool; 6], cam: [f32; 3]) -> Tally {
    let mut t = Tally::default();
    let (ox, oy, oz) = pos.origin();
    let origin = [ox as f32, oy as f32, oz as f32];
    let cell = pos.cell() as f32;
    let size = CS as f32 * cell;
    // Bucket test per chunk: keep a +d bucket when the camera is past the chunk's low side on axis d,
    // keep a -d bucket when it is before the chunk's high side.
    let keep_plus = [cam[0] > origin[0], cam[1] > origin[1], cam[2] > origin[2]];
    let keep_minus = [
        cam[0] < origin[0] + size,
        cam[1] < origin[1] + size,
        cam[2] < origin[2] + size,
    ];
    for &q in list {
        let (c, face, _, _) = unpack(q);
        let d = face / 2;
        let plus = face % 2 == 0;
        t.quads += 1;
        // Plane of the face in world space.
        let plane = origin[d] + (c[d] as f32 + if plus { 1.0 } else { 0.0 }) * cell;
        let sign = if plus { 1.0 } else { -1.0 };
        if sign * (cam[d] - plane) < 0.0 {
            t.back += 1;
        }
        let kept = if plus { keep_plus[d] } else { keep_minus[d] };
        if kept {
            t.kept += 1;
        }
        // Open side: the face sits on a chunk side the mesher walled (index -d = 2d, +d = 2d+1).
        let on_side = if plus { c[d] == CS - 1 } else { c[d] == 0 };
        let idx = if plus { 2 * d + 1 } else { 2 * d };
        if on_side && open[idx] {
            t.open_side += 1;
        }
    }
    t
}

/// Screen size of the depth estimate. Small on purpose: it counts coverage, it does not draw.
const RW: usize = 480;
const RH: usize = 270;

/// Camera for the depth estimate: position, look direction and the screen's right and up axes.
struct Eye {
    cam: [f32; 3],
    f: [f32; 3],
    r: [f32; 3],
    u: [f32; 3],
    /// Ray direction for each pixel centre (unnormalised: `f + r * x + u * y`).
    rays: Vec<[f32; 3]>,
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn norm(a: [f32; 3]) -> [f32; 3] {
    let l = dot(a, a).sqrt();
    [a[0] / l, a[1] / l, a[2] / l]
}

impl Eye {
    fn new(cam: [f32; 3], look: [f32; 3]) -> Eye {
        let f = norm(look);
        // Right is horizontal, up is the remaining axis (a vertical field of view of 60 degrees).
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
        Eye { cam, f, r, u, rays }
    }

    /// Pixel bounds (x0, x1, y0, y1, inclusive-exclusive) of a world rectangle, or the whole screen when a
    /// corner is behind the camera.
    fn bounds(&self, corners: &[[f32; 3]; 4]) -> (usize, usize, usize, usize) {
        let tany = (30f32).to_radians().tan();
        let tanx = tany * RW as f32 / RH as f32;
        let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        for c in corners {
            let v = [c[0] - self.cam[0], c[1] - self.cam[1], c[2] - self.cam[2]];
            let z = dot(v, self.f);
            if z <= 0.05 {
                return (0, RW, 0, RH);
            }
            let sx = dot(v, self.r) / (z * tanx);
            let sy = dot(v, self.u) / (z * tany);
            let px = (sx + 1.0) * 0.5 * RW as f32;
            let py = (1.0 - sy) * 0.5 * RH as f32;
            x0 = x0.min(px);
            x1 = x1.max(px);
            y0 = y0.min(py);
            y1 = y1.max(py);
        }
        let clamp = |v: f32, hi: usize| (v.floor().max(0.0) as usize).min(hi);
        let xa = clamp(x0, RW);
        let xb = (x1.ceil().max(0.0) as usize + 1).min(RW);
        let ya = clamp(y0, RH);
        let yb = (y1.ceil().max(0.0) as usize + 1).min(RH);
        (xa, xb, ya, yb)
    }
}

/// Rasterises the quads of one chunk list against a depth buffer `z` (view depth, nearest wins).
/// Returns (fragments covered, fragments that pass the depth test and are written). `cull` drops faces
/// that point away from the eye, as the solid pipeline does. `write` updates `z`.
fn raster(
    list: &[u64],
    pos: ChunkPos,
    eye: &Eye,
    z: &mut [f32],
    cull: bool,
    write: bool,
) -> (usize, usize) {
    let (ox, oy, oz) = pos.origin();
    let origin = [ox as f32, oy as f32, oz as f32];
    let cell = pos.cell() as f32;
    let (mut raw, mut pass) = (0usize, 0usize);
    for &q in list {
        let (c, face, w, h) = unpack(q);
        let d = face / 2;
        let plus = face % 2 == 0;
        let (u, v) = ((d + 1) % 3, (d + 2) % 3);
        let sign = if plus { 1.0 } else { -1.0 };
        let plane = origin[d] + (c[d] as f32 + if plus { 1.0 } else { 0.0 }) * cell;
        if cull && sign * (eye.cam[d] - plane) < 0.0 {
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
                raw += 1;
                let depth = t * dot(dir, eye.f);
                let i = py * RW + px;
                if depth < z[i] {
                    pass += 1;
                    if write {
                        z[i] = depth;
                    }
                }
            }
        }
    }
    (raw, pass)
}

struct Pose {
    name: &'static str,
    cam: (i32, i32, i32),
    look: [f32; 3],
}

fn main() {
    let seed: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(7);
    let mut world = World::new(seed, BUDGET, None);
    let ground = world.surface_y(0, 0, 255) + 1;
    let g = ground;
    // Poses from the capture presets (seed 7 coordinates; ground at the origin is measured, not assumed).
    let poses = [
        Pose {
            name: "spawn (eye 2 above plaza)",
            cam: (0, g + 2, 0),
            look: [1.0, 0.0, 0.0],
        },
        Pose {
            name: "far_view (140 up)",
            cam: (-52, g + 140, -52),
            look: [1.0, -0.5, 1.0],
        },
        Pose {
            name: "shadow_close (7 up)",
            cam: (-18, g + 7, -18),
            look: [1.0, -0.3, 1.0],
        },
        Pose {
            name: "cottage_windows",
            cam: (8, g + 3, -14),
            look: [1.0, 0.0, 0.0],
        },
        Pose {
            name: "desert_far",
            cam: (180, 130, -90),
            look: [1.0, 0.0, 0.0],
        },
        Pose {
            name: "ring_water",
            cam: (150, 100, 96),
            look: [1.0, -0.25, 0.0],
        },
        Pose {
            name: "sea_low",
            cam: (300, 60, 110),
            look: [1.0, -0.3, 0.0],
        },
        Pose {
            name: "sea_high",
            cam: (330, 150, 110),
            look: [1.0, -0.6, 0.0],
        },
        Pose {
            name: "underwater_up (under sea)",
            cam: (330, 44, 110),
            look: [1.0, 0.7, 0.0],
        },
        Pose {
            name: "island_close",
            cam: (-168, 58, 800),
            look: [0.0, -0.6, -1.0],
        },
    ];
    println!("seed {seed}, ground at origin {g}, view radius {VIEW_RADIUS}, levels {VIEW_LEVELS}");
    println!("pose | list | quads | back-facing | kept by chunk buckets | open-side quads");

    for pose in &poses {
        let cam = pose.cam;
        let camf = [cam.0 as f32 + 0.5, cam.1 as f32 + 0.5, cam.2 as f32 + 0.5];
        let selection: Vec<ChunkPos> = lod::select(cam, VIEW_RADIUS, VIEW_LEVELS);
        let drawn: HashSet<ChunkPos> = selection.iter().copied().collect();
        // Totals per list: solid, cutout (leaves), inner (leaves seen from inside), glass, water.
        let mut solid = Tally::default();
        let mut cutout = Tally::default();
        let mut inner = Tally::default();
        let mut glass = Tally::default();
        let mut water = Tally::default();
        let mut nchunks = 0usize;
        let mut shell_quads = 0usize;
        for &p in &selection {
            let open = lod::open_faces(&drawn, p);
            let m = world.mesh_seams(p, open);
            solid.add(&tally(&m.quads, p, open, camf));
            cutout.add(&tally(&m.cutout, p, open, camf));
            inner.add(&tally(&m.inner, p, open, camf));
            glass.add(&tally(&m.glass, p, open, camf));
            water.add(&tally(&m.water, p, open, camf));
            // Same estimate as the bench: bushy shells come from the finest ring's leaf faces.
            if p.lod == 0 {
                for &q in &m.cutout {
                    if (q >> 28) & 7 != 3 {
                        shell_quads += 1;
                        if ((q ^ (q >> 7) ^ (q >> 13)) & 1) == 0 {
                            shell_quads += 1;
                        }
                    }
                }
            }
            nchunks += 1;
        }
        let rows = [
            ("solid", solid),
            ("cutout", cutout),
            ("inner", inner),
            ("glass", glass),
            ("water", water),
        ];
        println!("{} ({} chunks, cam {:?})", pose.name, nchunks, cam);
        for (name, t) in rows {
            if t.quads == 0 {
                continue;
            }
            let pct = |n: usize| 100.0 * n as f64 / t.quads as f64;
            println!(
                "  {:<7} {:>9} quads  back {:>9} ({:>5.1}%)  kept {:>9} ({:>5.1}%)  on open sides {:>7}",
                name,
                t.quads,
                t.back,
                pct(t.back),
                t.kept,
                pct(t.kept),
                t.open_side
            );
        }
        println!("  shells (estimate, finest ring) {shell_quads}");
        // Depth estimate: solids nearest chunk first (the best order for the depth test), then the leaves
        // and water against the solids' depth, without writing it.
        let eye = Eye::new(camf, pose.look);
        let mut order = selection.clone();
        order.sort_by_key(|p| {
            let (ox, oy, oz) = p.origin();
            let s = CS as i32 * p.cell() / 2;
            let (dx, dy, dz) = (ox + s - cam.0, oy + s - cam.1, oz + s - cam.2);
            dx as i64 * dx as i64 + dy as i64 * dy as i64 + dz as i64 * dz as i64
        });
        let mut zs = vec![f32::INFINITY; RW * RH];
        let (mut solid_raw, mut solid_pass) = (0usize, 0usize);
        for &p in &order {
            let open = lod::open_faces(&drawn, p);
            let m = world.mesh_seams(p, open);
            let (r, ps) = raster(&m.quads, p, &eye, &mut zs, true, true);
            solid_raw += r;
            solid_pass += ps;
        }
        let covered = zs.iter().filter(|z| z.is_finite()).count();
        let (mut leaf_raw, mut leaf_front, mut water_raw, mut water_front) =
            (0usize, 0usize, 0usize, 0usize);
        for &p in &order {
            let open = lod::open_faces(&drawn, p);
            let m = world.mesh_seams(p, open);
            let (r, ps) = raster(&m.cutout, p, &eye, &mut zs, false, false);
            leaf_raw += r;
            leaf_front += ps;
            let (r, ps) = raster(&m.inner, p, &eye, &mut zs, false, false);
            leaf_raw += r;
            leaf_front += ps;
            let (r, ps) = raster(&m.water, p, &eye, &mut zs, false, false);
            water_raw += r;
            water_front += ps;
        }
        let pct = |a: usize, b: usize| 100.0 * a as f64 / b.max(1) as f64;
        println!(
            "  depth ({} of {} pixels hit a solid): solid fragments {} (front-facing, before depth), {} written nearest-first = {:.2}x of covered pixels",
            covered,
            RW * RH,
            solid_raw,
            solid_pass,
            solid_raw as f64 / covered.max(1) as f64
        );
        println!(
            "  leaves: {} fragments, {:.1}% in front of the solids (the rest hidden behind terrain)",
            leaf_raw,
            pct(leaf_front, leaf_raw)
        );
        println!(
            "  water: {} fragments, {:.1}% in front of the solids",
            water_raw,
            pct(water_front, water_raw)
        );
    }
}
