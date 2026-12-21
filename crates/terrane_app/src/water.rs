//! Water surface and glass, drawn in their own pass after the solid world. The surface is a
//! translucent sheet. Seabed rocks and seagrass are not here: they are fine-voxel props, drawn by the prop layer
//! like plants (see `PlantContent::seabed`). Shaders live in water.wgsl. The mesher's water quads come in through
//! `water_vertices`; the chunk's solid faces stay in `Vertex` as before.
use crate::mesh::Vertex;
use crate::render::make_pipeline;
use std::collections::BTreeMap;
use terrane_core::block::BlockId;
use terrane_core::ChunkPos;
use wgpu::util::DeviceExt;

/// What a chunk sends besides its solid faces.
#[derive(Default)]
pub struct Extra {
    pub water: Vec<Vertex>,
    /// Glass panes (roadmap S5), built from the mesher's glass quads. Drawn by `glass::Pass`.
    pub glass: Vec<Vertex>,
    /// Connected-ground fringe words, one per 6 vertices of the chunk's solid part (see `pool::Pool::insert`).
    /// Empty unless `TERRANE_BLEND=1`.
    pub fringe: Vec<u32>,
    /// The pieces of falls in the chunk (finest ring only), with their feet (`fall_feet`). The splashes and mist come
    /// from here (`water_fx`).
    pub falls: Vec<FallFoot>,
}

/// One piece of a falling sheet in a chunk (`Mesh::water_falls`): the plane the lowest falling cell stands on (its
/// centre, in world blocks), and the piece's height. Tall falls cross chunk borders, so a piece can go on above
/// (`top_open`) or below (`bottom_open`, no foot of its own); `falls_near` adds them up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FallFoot {
    pub at: [f32; 3],
    pub h: f32,
    pub top_open: bool,
    pub bottom_open: bool,
    /// The way the open air lies from the sheet (unit-ish, x and z), zero for a ramp step.
    pub out: [f32; 2],
}

/// World positions of a chunk's fall pieces (`Mesh::water_falls`). The point is the bottom of the lowest falling cell,
/// which is the flat water's surface where the fall lands (it sat one cell too high, in the sheet, before).
pub fn fall_feet(pos: ChunkPos, falls: &[u32]) -> Vec<FallFoot> {
    // `TERRANE_FALL_FOOT=old` puts the point back one cell up, where it sat before 18 Dec 2026.
    static OLD: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let lift = if *OLD.get_or_init(|| std::env::var("TERRANE_FALL_FOOT").as_deref() == Ok("old")) {
        1.0
    } else {
        0.0
    };
    let (ox, oy, oz) = pos.origin();
    let cell = pos.cell() as f32;
    falls
        .iter()
        .map(|&f| {
            let (x, y, z) = (
                (f & 63) as f32,
                ((f >> 6) & 63) as f32,
                ((f >> 12) & 63) as f32,
            );
            FallFoot {
                at: [
                    ox as f32 + (x + 0.5) * cell,
                    oy as f32 + (y + lift) * cell,
                    oz as f32 + (z + 0.5) * cell,
                ],
                h: ((f >> 18) & 255) as f32 * cell,
                top_open: f & terrane_core::mesh::FALL_TOP_OPEN != 0,
                bottom_open: f & terrane_core::mesh::FALL_BOTTOM_OPEN != 0,
                out: {
                    let b = |i: u32| ((f >> (terrane_core::mesh::FALL_OUT_SHIFT + i)) & 1) as f32;
                    let v = [b(0) - b(1), b(2) - b(3)];
                    let l = (v[0] * v[0] + v[1] * v[1]).sqrt();
                    if l > 0.0 {
                        [v[0] / l, v[1] / l]
                    } else {
                        [0.0, 0.0]
                    }
                },
            }
        })
        .collect()
}

/// The whole fall that ends in `f`: its height with the pieces above it added in (a fall taller than a chunk is cut
/// at the chunk borders), or `None` when it was only the stub of a sheet that goes on above, under three blocks.
fn fall_height_in(
    falls: &BTreeMap<ChunkPos, Vec<FallFoot>>,
    pos: ChunkPos,
    f: &FallFoot,
) -> Option<f32> {
    let (mut h, mut open, mut p) = (f.h, f.top_open, pos);
    let mut base = f.at[1] + f.h;
    while open {
        p = ChunkPos::new(p.lod, p.x, p.y + 1, p.z);
        let next = falls.get(&p).and_then(|v| {
            v.iter().find(|g| {
                g.bottom_open
                    && (g.at[0] - f.at[0]).abs() < 0.01
                    && (g.at[2] - f.at[2]).abs() < 0.01
                    && (g.at[1] - base).abs() < 0.01
            })
        });
        let Some(g) = next else { break };
        h += g.h;
        base += g.h;
        open = g.top_open;
    }
    (!f.top_open || h >= 3.0).then_some(h)
}

/// Unpack the water quads of a chunk. `corners` has one packed u32 per quad, from the mesher, and
/// `depths` one u32 per quad with the seabed depth at each corner (a byte per corner). Each vertex takes
/// the counts and the depth for its own grid corner, so the GPU interpolates them smoothly over the cell.
/// Colour (water.wgsl `vs_surface`): red is the seabed depth in blocks at that corner; green the land count at the
/// corner (0 to 4) times 12, plus 64 times the baked block light (0 to 3); blue the deeper-water count times 12, plus
/// 64 on the outer ring of the shallows; alpha the face (0 to 5) plus eight times the level of detail (0 to 7), plus
/// 64 times the river current's strength at that corner (0 to 3, high path top faces only; it fades the current out
/// smoothly into still water). The level once shared its byte with the light, so far water (level 2 and up) read as lantern-lit and took the
/// wrong level in the ring crossfade.
pub fn water_vertices(
    pos: ChunkPos,
    quads: &[u64],
    corners: &[u32],
    depths: &[u32],
    ramps: &[u32],
    light: Option<&[u8]>,
    flow_at: Option<&dyn Fn(f32, f32) -> Option<(f32, f32, f32)>>,
) -> Vec<Vertex> {
    let cell = pos.cell() as f32;
    let (ox, oy, oz) = pos.origin();
    let origin = [ox as f32, oy as f32, oz as f32];
    let lamp_at = |x: i32, y: i32, z: i32| -> u8 {
        match light {
            Some(l) => {
                let level = terrane_core::light::local_level(l, x, y, z);
                ((level as u32 * 3 + 7) / 15) as u8
            }
            None => 0,
        }
    };
    // `TERRANE_WATER_MERGE=off` keeps one quad per cell (the A/B check for the merge; the picture is the same).
    static MERGE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let merge = *MERGE.get_or_init(|| std::env::var("TERRANE_WATER_MERGE").as_deref() != Ok("off"));
    // A mesh without ramp words (older tests) reads as no ramps; `TERRANE_WATER_RAMP=off` drops them (the old
    // 2-block step where a river meets the sea, for A/B shots).
    static RAMP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let ramp_on = *RAMP.get_or_init(|| std::env::var("TERRANE_WATER_RAMP").as_deref() != Ok("off"));
    let poured_of = |q: u64| (q >> terrane_core::mesh::POURED_BIT) & 1 == 1;
    let ramps: Vec<u32> = if ramps.len() != quads.len() {
        vec![NO_RAMP; quads.len()]
    } else if ramp_on {
        ramps.to_vec()
    } else {
        // Poured water's ramp word is its own corner heights, not a ramp to other water: it stays.
        quads
            .iter()
            .zip(ramps)
            .map(|(&q, &r)| if poured_of(q) { r } else { NO_RAMP })
            .collect()
    };
    let (quads, corners, depths, ramps) = if merge {
        merge_open_tops(
            quads,
            corners,
            depths,
            &ramps,
            &lamp_at,
            LOOSE_MERGE.load(std::sync::atomic::Ordering::Relaxed),
        )
    } else {
        (quads.to_vec(), corners.to_vec(), depths.to_vec(), ramps)
    };
    let high = high_path();
    let mut out = Vec::with_capacity(quads.len() * 6);
    for (((&q, &packed), &corner_depth), &ramp) in
        quads.iter().zip(&corners).zip(&depths).zip(&ramps)
    {
        let mut base = [
            (q & 63) as f32,
            ((q >> 6) & 63) as f32,
            ((q >> 12) & 63) as f32,
        ];
        // The cell's own x and z, before the face offset below moves base along its normal.
        let (cell_x, cell_z) = (base[0], base[2]);
        let (w, h) = ((((q >> 18) & 31) + 1) as f32, (((q >> 23) & 31) + 1) as f32);
        let face = ((q >> 28) & 7) as usize;
        let d = face / 2;
        let (u, v) = ((d + 1) % 3, (d + 2) % 3);
        if face % 2 == 0 {
            base[d] += 1.0;
        }
        // Flowing water tops out at its own level: amount `a` reaches `a / 8` of the cell. The source and full
        // cells reach the top, so their quads are unchanged. Only vertices at the top of the cell move.
        let cell_y = base[1] - if d == 1 && face % 2 == 0 { 1.0 } else { 0.0 };
        let block = ((q >> 32) & 0xffff) as BlockId;
        // Poured water (a bucket's): the ramp word holds its corner heights, so the cell's own top is its full height,
        // and the depth word its way down the water level at each corner (`mesh::pour_water`).
        let poured = poured_of(q) && field_look();
        let edge = face != 2 && face != 3 && (q >> terrane_core::mesh::EDGE_BIT) & 1 == 1;
        let surface = if poured {
            1.0
        } else {
            terrane_core::block::water_surface(block)
        };
        // 64 in blue when the cell's own seabed is one block down. That flag marks the outer ring of the shallows for
        // the offshore foam, which must stay on whole cells (see water.wgsl).
        let ring: u8 = if (q >> 48) & 255 == 1 { 64 } else { 0 };
        // Baked block light at the water cell, in four steps (0 to 3), in green's top two bits (see water.wgsl).
        // Water lets light through, so the cell's own level is the light it sits in.
        let lamp = lamp_at(cell_x as i32, ((q >> 6) & 63) as i32, cell_z as i32);
        let alpha = face as u8 + 8 * pos.lod.min(7);
        // River current on the high path (which measures the depth per pixel, so red is free there): a top face of
        // water above the sea, in or beside a channel, carries the way the water runs as 1 + its angle in 254 steps.
        // Its strength goes per corner (alpha's top two bits), so the current fades out over a few blocks into a lake
        // or the sea and the flowing look blends into the still one with no line between them. The way is the
        // quad's, from its middle (or its strongest corner, on a quad at the fade's edge).
        let mut corner_flow = [0u8; 4];
        // The way per corner (`TERRANE_WATER_FIELD`): each corner carries its own angle, so the flow is one smooth field
        // across the face and the faces around it, not one flat angle per face.
        let mut corner_code = [0u8; 4];
        let field = field_look();
        let flow_code = flow_at
            .filter(|_| face == 2 && high && !poured)
            .and_then(|at| {
                // The quad's size along x and z (a top face runs `w` along z and `h` along x).
                let mut ext = [0.0f32; 3];
                ext[u] = w;
                ext[v] = h;
                let wx = |a: f32| origin[0] + (base[0] + a * ext[0]) * cell;
                let wz = |b: f32| origin[2] + (base[2] + b * ext[2]) * cell;
                let mut way = at(wx(0.5), wz(0.5)).filter(|f| f.2 > 0.0);
                let mut best = way.map_or(0.0, |f| f.2);
                for (c, slot) in corner_flow.iter_mut().enumerate() {
                    let (a, b) = ((c & 1) as f32, (c >> 1) as f32);
                    if let Some(f) = at(wx(a), wz(b)) {
                        *slot = (f.2 * 3.0).round().clamp(0.0, 3.0) as u8;
                        if f.2 > 0.0 {
                            corner_code[c] = angle_code(f.0, f.1);
                        }
                        if f.2 > best {
                            best = f.2;
                            way = Some(f);
                        }
                    }
                }
                let (dx, dz, _) = way?;
                if corner_flow == [0; 4] {
                    return None;
                }
                let code = angle_code(dx, dz);
                for slot in corner_code.iter_mut().filter(|s| **s == 0) {
                    *slot = code;
                }
                Some(code)
            });
        if flow_code.is_none() {
            corner_flow = [0; 4];
        }
        if poured && face == 2 {
            // Poured water: strength 0-3 in bits 6-7 and angle in 64 steps in bits 0-5, per corner.
            for c in 0..4 {
                let b = (corner_depth >> (8 * c)) & 255;
                corner_flow[c] = (b >> 6) as u8;
                corner_code[c] = 1 + (((b & 63) as f32 / 64.0 * 254.0).round() as u8).min(253);
            }
        }
        let corner = |a: f32, b: f32| {
            let mut p = base;
            p[u] += w * a;
            p[v] += h * b;
            // Which grid corner of the cell this vertex sits on: dx + 2 dz, with dx and dz 0 or 1.
            let dx = (p[0] - cell_x).round() as usize;
            let dz = (p[2] - cell_z).round() as usize;
            let c = (dx.min(1) + 2 * dz.min(1)) as u32;
            let top = p[1] > cell_y + 0.5;
            if top {
                p[1] = cell_y + surface;
            }
            // A ramp corner (a lower surface next to this one, `Mesh::water_ramps`) drops to it: the step down to a
            // lower river reach or to the sea becomes a slope. Side faces drop at both ends, so the wall under the
            // slope shrinks to nothing instead of turning inside out.
            let byte = (ramp >> (8 * c)) & 255;
            // Only a part-full surface cell shrinks its sides. A full cell (a falling column's sheet over the pool at
            // a fall's foot) keeps its walls: dropping them opened a hole down to the bed, where the pool has no top
            // of its own under the falling water.
            if byte != 255 && ((d == 1 && top) || (d != 1 && (surface < 0.99 || poured))) {
                let drop = cell_y - 1.0 + byte as f32 / 16.0;
                // A side face never sinks under its own cell: the cells below keep their walls, so no gap opens.
                p[1] = if d != 1 {
                    p[1].min(drop.max(cell_y))
                } else {
                    p[1].min(drop)
                };
            }
            let land = (packed >> (4 * c)) & 15;
            let deeper = (packed >> (16 + 4 * c)) & 15;
            let depth = ((corner_depth >> (8 * c)) & 255) as u8;
            // 255 in red marks the outer edge of a fall's sheet on the high path (a side face with air beside it along
            // the face, `mesh::EDGE_BIT`): water.wgsl churns it white.
            let red = if high && edge {
                255
            } else if poured {
                // Poured water: its way at this corner on the high path; the low path reads a fixed depth.
                if high {
                    corner_code[c as usize]
                } else {
                    4
                }
            } else if field && corner_code[c as usize] != 0 {
                corner_code[c as usize]
            } else {
                flow_code.unwrap_or(if high { 0 } else { depth })
            };
            let color = [
                // The high path never reads the depth (it measures it per pixel), so still water carries 0 there.
                red,
                (land.min(4) * 12) as u8 + 64 * lamp,
                // Bit 7 of blue marks poured water (water.wgsl).
                (deeper.min(4) * 12) as u8 + ring + if poured { 128 } else { 0 },
                alpha + 64 * corner_flow[c as usize],
            ];
            Vertex {
                pos: [
                    origin[0] + p[0] * cell,
                    origin[1] + p[1] * cell,
                    origin[2] + p[2] * cell,
                ],
                color,
            }
        };
        out.extend_from_slice(&[
            corner(0.0, 0.0),
            corner(1.0, 0.0),
            corner(1.0, 1.0),
            corner(0.0, 0.0),
            corner(1.0, 1.0),
            corner(0.0, 1.0),
        ]);
    }
    out
}

/// Merge open-water top faces into rectangles. The mesher sends one quad per water cell; a top face whose four corners
/// see no land and no deeper water, and the same seabed depth, carries the same values at every corner, so a run of
/// such cells with the same block, depth and block light draws the same as one quad over all of them (the surface is
/// flat, the waves live in the normal). Open sea and flat lake beds fall to a few quads a chunk. Every other face is
/// kept as it came. Returns the quads with their corner words and depths, in the mesher's packing (`water_vertices`).
///
/// With `loose` (the high path, `LOOSE_MERGE`) the depth and the deeper-water count do not have to match: that path
/// measures the depth per pixel from the depth buffer and reads the deeper count only on the outer ring of the
/// shallows (the offshore foam line), so any top face with no land at its corners and off that ring can merge. The
/// merged quad then carries depth 0 and deeper count 0, which that path never reads.
fn merge_open_tops(
    quads: &[u64],
    corners: &[u32],
    depths: &[u32],
    ramps: &[u32],
    lamp_at: &dyn Fn(i32, i32, i32) -> u8,
    loose: bool,
) -> (Vec<u64>, Vec<u32>, Vec<u32>, Vec<u32>) {
    const N: usize = terrane_core::CS;
    // Position (bits 0-17) and size (bits 18-27) are not part of what must match.
    const KEY_MASK: u64 = !((1u64 << 28) - 1);
    let mut kept = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    // Per layer y: each cell's merge key and the index of its quad.
    type Key = (u64, u32, u8);
    let mut layers: BTreeMap<u64, Vec<Option<(Key, usize)>>> = BTreeMap::new();
    for (i, (((&q, &packed), &d), &ramp)) in
        quads.iter().zip(corners).zip(depths).zip(ramps).enumerate()
    {
        let face = (q >> 28) & 7;
        let one = (q >> 18) & 1023 == 0;
        let flat_depth = d & 255;
        let ring = (q >> 48) & 255 == 1;
        // Land counts are the low nibble of each corner byte pair (bits 0-15); deeper counts bits 16-31.
        let open = if loose {
            packed & 0xffff == 0 && !ring
        } else {
            packed == 0 && d == flat_depth * 0x0101_0101
        };
        // A sloped face (any ramp corner) keeps its own quad.
        if face == 2 && one && open && ramp == NO_RAMP {
            let (x, y, z) = (q & 63, (q >> 6) & 63, (q >> 12) & 63);
            // Loose: the depth byte (bits 48-55) is set to 2 (not the ring's 1) and the depth word to 0, so they match.
            let (q_key, d_key) = if loose {
                ((q & KEY_MASK & !(255u64 << 48)) | 2u64 << 48, 0)
            } else {
                (q & KEY_MASK, d)
            };
            let key = (q_key, d_key, lamp_at(x as i32, y as i32, z as i32));
            layers.entry(y).or_insert_with(|| vec![None; N * N])[x as usize + z as usize * N] =
                Some((key, i));
        } else {
            kept.0.push(q);
            kept.1.push(packed);
            kept.2.push(d);
            kept.3.push(ramp);
        }
    }
    for (y, mut grid) in layers {
        for z0 in 0..N {
            for x0 in 0..N {
                let Some((key, i)) = grid[x0 + z0 * N] else {
                    continue;
                };
                let same = |c: Option<(Key, usize)>| c.is_some_and(|(k, _)| k == key);
                let mut w = 1;
                while x0 + w < N && same(grid[x0 + w + z0 * N]) {
                    w += 1;
                }
                let mut h = 1;
                while z0 + h < N && (0..w).all(|dx| same(grid[x0 + dx + (z0 + h) * N])) {
                    h += 1;
                }
                for dz in 0..h {
                    for dx in 0..w {
                        grid[x0 + dx + (z0 + dz) * N] = None;
                    }
                }
                // A top face (axis 1): its first span runs along z (bits 18-22), its second along x (bits 23-27).
                let merged = key.0
                    | x0 as u64
                    | y << 6
                    | (z0 as u64) << 12
                    | ((h - 1) as u64) << 18
                    | ((w - 1) as u64) << 23;
                kept.0.push(merged);
                kept.1.push(if loose { 0 } else { corners[i] });
                kept.2.push(key.1);
                kept.3.push(NO_RAMP);
            }
        }
    }
    kept
}

/// Whether the mesher threads build for the high path (`LOOSE_MERGE`).
fn high_path() -> bool {
    LOOSE_MERGE.load(std::sync::atomic::Ordering::Relaxed)
}

/// A ramp word with no ramp corner (`Mesh::water_ramps`).
pub const NO_RAMP: u32 = u32::MAX;

/// Set by `Renderer::new` on the high path: the mesher threads then merge water tops by the loose rule
/// (`merge_open_tops`). False until then, which merges only what draws the same on either path.
static LOOSE_MERGE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// How far above the surface the eye can be and still see the waterline split (water.wgsl `fs_lens`), in blocks.
pub const LENS_BAND: f32 = 0.45;
/// Seconds the lens takes to dry after the eye comes up.
pub const LENS_DRY: f32 = 1.8;

/// Rings at once (water.wgsl `Water::ripples`).
pub const RIPPLES: usize = 8;

/// The pass's uniform (water.wgsl `Water`).
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Params {
    t: [f32; 4],
    inv_vp: [[f32; 4]; 4],
    ripples: [[f32; 4]; RIPPLES],
    lens: [f32; 4],
}

/// Rain rings on the water surface (water.wgsl, shared `rain_rings`) instead of the bead particles; high path only.
/// `TERRANE_WATER_RAIN=off` brings the beads back.
pub fn rain_rings_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_WATER_RAIN").as_deref() != Ok("off"))
}

/// A flow's way as one byte of the red channel: 1 + its angle in 254 steps (0 is still water).
fn angle_code(dx: f32, dz: f32) -> u8 {
    let a = dz.atan2(dx).rem_euclid(std::f32::consts::TAU);
    1 + ((a / std::f32::consts::TAU * 254.0).round() as u8).min(253)
}

/// The flow field and the poured-water look: the way is one smooth field (an angle at every corner, streaks snapped to
/// 32 lane directions), and water from a bucket is a body of its own. `TERRANE_WATER_FIELD=off` brings back the old flat
/// angle per face and the old bucket look (the mesher's `TERRANE_WATER_POUR=off` is the same switch for the shapes).
pub fn field_look() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_WATER_FIELD").as_deref() != Ok("off"))
}

/// Current streaks (water-tinted dashes along the flow) instead of white flecks; `TERRANE_WATER_STREAKS=off` for the old look.
fn streaks_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_WATER_STREAKS").as_deref() != Ok("off"))
}

/// The water look. `TERRANE_WATER=low` keeps the old translucent sheet (no frame copy, no refraction, no bed light);
/// anything else is the high path when the window's surface can be copied. `TERRANE_WATER_SHAFTS=off` drops the
/// underwater light shafts.
pub fn high_for(setting: &str, can_copy: bool) -> bool {
    can_copy && !matches!(setting, "low" | "off" | "0")
}

/// Strength of the underwater shafts for a `TERRANE_WATER_SHAFTS` value (0 turns the pass off).
pub fn shafts_for(setting: &str) -> f32 {
    match setting {
        "off" | "0" => 0.0,
        _ => 1.2,
    }
}

/// Per-chunk buffers, the pipelines for this pass, and on the high path the copy of the frame the surface reads.
pub struct Renderer {
    surface: wgpu::RenderPipeline,
    shafts: wgpu::RenderPipeline,
    /// The waterline and wet-lens overlay (`fs_lens`), alpha-blended over the finished frame.
    lens_pipe: wgpu::RenderPipeline,
    /// x: the surface just under the eye when the eye is above it by under `LENS_BAND` (else -1); y: the wet lens,
    /// 1 on surfacing and fading to 0 (`set_lens`).
    lens: [f32; 4],
    /// Wave-clock time the eye last came up out of the water.
    surfaced_at: Option<f32>,
    was_under: bool,
    glass: crate::glass::Pass,
    params: wgpu::Buffer,
    layout: wgpu::BindGroupLayout,
    /// Rebuilt by `resize` with the window's depth buffer and the frame copy.
    bind: Option<wgpu::BindGroup>,
    /// The frame as the solid world left it, copied before the surface draws (high path only).
    scene: Option<wgpu::Texture>,
    format: wgpu::TextureFormat,
    high: bool,
    shaft_strength: f32,
    ripples: [[f32; 4]; RIPPLES],
    next_ripple: usize,
    /// When the wading body last left a ring (wave clock), or None while it is out of the water.
    last_wade: Option<f32>,
    water_chunks: BTreeMap<ChunkPos, (wgpu::Buffer, u32, [f32; 6])>,
    /// Fall feet per chunk (`Extra::falls`), for the splashes and mist.
    falls: BTreeMap<ChunkPos, Vec<FallFoot>>,
}

/// The water, glass and falls of a world that is loaded but not on screen yet (`app/travel.rs`).
#[derive(Default)]
pub(crate) struct Parked {
    water: BTreeMap<ChunkPos, (wgpu::Buffer, u32, [f32; 6])>,
    falls: BTreeMap<ChunkPos, Vec<FallFoot>>,
    glass: crate::glass::Panes,
}

impl Parked {
    pub(crate) fn upload(&mut self, device: &wgpu::Device, pos: ChunkPos, extra: &Extra) {
        put(device, &mut self.water, pos, &extra.water);
        self.glass.upload(device, pos, &extra.glass);
        if extra.falls.is_empty() {
            self.falls.remove(&pos);
        } else {
            self.falls.insert(pos, extra.falls.clone());
        }
    }

    pub(crate) fn remove(&mut self, pos: ChunkPos) {
        self.water.remove(&pos);
        self.glass.remove(pos);
        self.falls.remove(&pos);
    }
}

impl Renderer {
    /// `globals` and `shadow` are the same bind group layouts the world pipeline uses, so the
    /// water binds the same buffers. `high` picks the composited look (see `high_for`).
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        globals: &wgpu::BindGroupLayout,
        shadow: &wgpu::BindGroupLayout,
        high: bool,
        shaft_strength: f32,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("water"),
            source: wgpu::ShaderSource::Wgsl(
                {
                    let src: String = crate::with_atmosphere!("water.wgsl").into();
                    let src = if std::env::var("TERRANE_WATER_SHALLOW_NET").as_deref() == Ok("off")
                    {
                        src.replace(
                            "const SHALLOW_NET: f32 = 1.0;",
                            "const SHALLOW_NET: f32 = 0.0;",
                        )
                    } else {
                        src
                    };
                    if std::env::var("TERRANE_WATER_SHALLOW_TINT").as_deref() == Ok("off") {
                        src.replace(
                            "const SHALLOW_TINT: f32 = 8.0;",
                            "const SHALLOW_TINT: f32 = 0.0;",
                        )
                    } else {
                        src
                    }
                }
                .into(),
            ),
        });
        let vis = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let layout_g2 = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("water"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: vis,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("water"),
            bind_group_layouts: &[Some(globals), Some(shadow), Some(&layout_g2)],
            immediate_size: 0,
        });
        let params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("water params"),
            size: std::mem::size_of::<Params>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let surface_attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Unorm8x4];
        let surface_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &surface_attrs,
        };
        let surface_targets = [Some(wgpu::ColorTargetState {
            format,
            blend: Some(wgpu::BlendState::ALPHA_BLENDING),
            write_mask: wgpu::ColorWrites::ALL,
        })];
        let surface = make_pipeline(
            device,
            &layout,
            &shader,
            &surface_targets,
            "water surface",
            "vs_surface",
            "fs_surface",
            &[surface_layout],
            false,
            wgpu::CompareFunction::Less,
            None,
        );
        // The shafts add light over the finished frame: no depth attachment (they read the depth buffer instead).
        let additive = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        };
        let shafts = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("water shafts"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_full"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_shafts"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState {
                        color: additive,
                        alpha: wgpu::BlendComponent::OVER,
                    }),
                    write_mask: wgpu::ColorWrites::COLOR,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        let lens_pipe = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("water lens"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_full"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_lens"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::COLOR,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let glass = crate::glass::Pass::new(device, format, &layout, &shader);
        LOOSE_MERGE.store(high, std::sync::atomic::Ordering::Relaxed);

        Self {
            surface,
            shafts,
            glass,
            params,
            layout: layout_g2,
            bind: None,
            scene: None,
            format,
            high,
            shaft_strength,
            ripples: [[0.0, 0.0, 0.0, -1.0]; RIPPLES],
            next_ripple: 0,
            last_wade: None,
            lens_pipe,
            lens: [-1.0, 0.0, 0.0, 0.0],
            surfaced_at: None,
            was_under: false,
            water_chunks: BTreeMap::new(),
            falls: BTreeMap::new(),
        }
    }

    /// True when the surface composites over a copy of the frame (the caller copies it with `copy_scene`).
    pub fn high(&self) -> bool {
        self.high
    }

    /// Rebuild the frame copy and the bind group for a new window size. `depth` is the window's depth buffer.
    pub fn resize(&mut self, device: &wgpu::Device, depth: &wgpu::TextureView, w: u32, h: u32) {
        let size = |w: u32, h: u32| wgpu::Extent3d {
            width: w.max(1),
            height: h.max(1),
            depth_or_array_layers: 1,
        };
        let (cw, ch) = if self.high { (w, h) } else { (1, 1) };
        let scene = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("water scene"),
            size: size(cw, ch),
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let scene_view = scene.create_view(&wgpu::TextureViewDescriptor::default());
        self.bind = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("water"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.params.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&scene_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(depth),
                },
            ],
        }));
        self.scene = Some(scene);
    }

    /// Copy the frame as the solid world left it, for the surface to read. High path only, and only when some
    /// water is in view (`any_visible`), so a dry frame pays nothing.
    pub fn copy_scene(&self, encoder: &mut wgpu::CommandEncoder, frame: &wgpu::Texture) {
        let Some(scene) = self.scene.as_ref().filter(|_| self.high) else {
            return;
        };
        let size = scene.size();
        if frame.size().width != size.width || frame.size().height != size.height {
            return;
        }
        encoder.copy_texture_to_texture(frame.as_image_copy(), scene.as_image_copy(), size);
    }

    /// Start a ring where something breaks the surface at `at` (y is the surface), at wave-clock `time`. The oldest
    /// ring makes room.
    pub fn ripple(&mut self, at: [f32; 3], time: f32) {
        self.ripples[self.next_ripple] = [at[0], at[1], at[2], time];
        self.next_ripple = (self.next_ripple + 1) % RIPPLES;
    }

    /// A body that stands or swims in the water with its head out leaves rings: one as it enters, then one every
    /// `WADE_EVERY` seconds while it moves and every `IDLE_EVERY` while it stands. `top` is the surface over its feet
    /// (0 when it is out of the water), `speed` its horizontal speed in blocks a second, `time` the wave clock.
    pub fn wade(&mut self, feet: [f32; 3], top: f32, speed: f32, time: f32) {
        const WADE_EVERY: f32 = 0.45;
        const IDLE_EVERY: f32 = 1.6;
        if top <= 0.0 {
            self.last_wade = None;
            return;
        }
        let every = if speed > 0.6 { WADE_EVERY } else { IDLE_EVERY };
        let due = self.last_wade.is_none_or(|t| time - t >= every || time < t);
        if due {
            // The drawn surface is WATER_DROP (water.wgsl) under the block's top.
            self.ripple([feet[0], top - 0.12, feet[2]], time);
            self.last_wade = Some(time);
        }
    }

    /// Replace a chunk's water and glass. An empty list removes that part.
    pub fn upload(&mut self, device: &wgpu::Device, pos: ChunkPos, extra: &Extra) {
        put(device, &mut self.water_chunks, pos, &extra.water);
        self.glass.upload(device, pos, &extra.glass);
        if extra.falls.is_empty() {
            self.falls.remove(&pos);
        } else {
            self.falls.insert(pos, extra.falls.clone());
        }
    }

    pub fn remove(&mut self, pos: ChunkPos) {
        self.water_chunks.remove(&pos);
        self.glass.remove(pos);
        self.falls.remove(&pos);
    }

    /// Puts the water and glass of a parked world on screen; what was there goes into `other`.
    pub(crate) fn swap(&mut self, other: &mut Parked) {
        std::mem::swap(&mut self.water_chunks, &mut other.water);
        std::mem::swap(&mut self.falls, &mut other.falls);
        self.glass.swap(&mut other.glass);
    }

    /// Forget every chunk's water and glass (a new seed).
    pub fn clear(&mut self) {
        self.water_chunks.clear();
        self.glass.clear();
        self.falls.clear();
    }

    /// The fall feet within `reach` blocks of `eye`, nearest first, at most `max` of them: the point where the sheet
    /// lands on the water, and the whole fall's height in blocks.
    pub fn falls_near(&self, eye: [f32; 3], reach: f32, max: usize) -> Vec<[f32; 4]> {
        let mut near: Vec<(f32, [f32; 4])> = self
            .falls
            .iter()
            .flat_map(|(pos, v)| v.iter().map(move |f| (*pos, f)))
            .filter(|(_, f)| !f.bottom_open)
            .filter_map(|(pos, f)| {
                let d2 = (f.at[0] - eye[0]).powi(2)
                    + (f.at[1] - eye[1]).powi(2)
                    + (f.at[2] - eye[2]).powi(2);
                if d2 >= reach * reach {
                    return None;
                }
                let h = fall_height_in(&self.falls, pos, f)?;
                // Foam, spray and mist start in the open air beside the sheet, not inside its cell, so they are not
                // seen through (or hidden by) the water. The farther out, the broader the foam disc (`water_fx`).
                let off = 0.6 + 0.75 * (h / 6.0).clamp(0.8, 2.0);
                Some((
                    d2,
                    [
                        f.at[0] + f.out[0] * off,
                        f.at[1],
                        f.at[2] + f.out[1] * off,
                        h,
                    ],
                ))
            })
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        // A wide sheet has a foot in every column; without spacing the nearest step's feet took every slot and a
        // second fall a little further off threw nothing. Keep feet at least 2.5 blocks apart.
        let mut out: Vec<[f32; 4]> = Vec::with_capacity(max);
        for (_, f) in near {
            if out.len() >= max {
                break;
            }
            if out.iter().all(|o| {
                (o[0] - f[0]).powi(2) + (o[1] - f[1]).powi(2) + (o[2] - f[2]).powi(2) > 6.25
            }) {
                out.push(f);
            }
        }
        out
    }

    /// Whether any water chunk is drawn this frame (inside the frustum and revealed).
    pub fn any_visible(
        &self,
        frustum: Option<&crate::cull::Frustum>,
        gate: &dyn Fn(ChunkPos) -> Option<u32>,
    ) -> bool {
        self.water_chunks
            .iter()
            .any(|(pos, (_, _, b))| in_view(frustum, b) && gate(*pos).is_some())
    }

    /// Sorts the glass near `cam` back to front for this frame (`glass::Pass::prepare`).
    pub fn prepare_glass(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, cam: [f32; 3]) {
        self.glass.prepare(device, queue, cam);
    }

    /// Whether any chunk holds glass (it draws in the water pass).
    pub fn any_glass(&self) -> bool {
        self.glass.any()
    }

    /// Write this frame's values. `time` is the wave clock in seconds (see `App::wave_clock`).
    pub fn write_params(&self, queue: &wgpu::Queue, time: f32, view_proj: [[f32; 4]; 4]) {
        let inv = glam::Mat4::from_cols_array_2d(&view_proj).inverse();
        let p = Params {
            t: [
                time,
                if self.high { 1.0 } else { 0.0 },
                self.shaft_strength,
                if !streaks_on() {
                    0.0
                } else if crate::water_fx::falls_v2() {
                    2.0
                } else {
                    1.0
                },
            ],
            inv_vp: inv.to_cols_array_2d(),
            ripples: self.ripples,
            lens: [
                self.lens[0],
                self.lens[1],
                if rain_rings_on() { 1.0 } else { 0.0 },
                if field_look() { 1.0 } else { 0.0 },
            ],
        };
        queue.write_buffer(&self.params, 0, bytemuck::bytes_of(&p));
    }

    /// Draw the surface, then glass back to front. The caller has bound groups 0 (globals) and 1 (shadow) and called
    /// `write_params`. `cam` is the eye position, for sorting glass. Chunks outside `frustum` are skipped (their
    /// bounds are kept at upload). Returns the number of water chunks drawn.
    pub fn draw(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        cam: [f32; 3],
        frustum: Option<&crate::cull::Frustum>,
        gate: &dyn Fn(ChunkPos) -> Option<u32>,
    ) -> u32 {
        let Some(bind) = self.bind.as_ref() else {
            return 0;
        };
        pass.set_bind_group(2, bind, &[]);
        pass.set_pipeline(&self.surface);
        let mut drawn = 0;
        for (pos, (buffer, count, bounds)) in self.water_chunks.iter() {
            if !in_view(frustum, bounds) {
                continue;
            }
            // The chunk's reveal state rides in the instance index, like the solid chunks' (see `Pool::chunk_gate`).
            let Some(code) = gate(*pos) else { continue };
            pass.set_vertex_buffer(0, buffer.slice(..));
            pass.draw(0..*count, code..code + 1);
            drawn += 1;
        }
        self.glass.draw(pass, cam, gate);
        drawn
    }

    /// The waterline and the wet lens for this frame. `under`: the eye is under the water. `near_surface`: the
    /// surface under an eye that is above it by less than `LENS_BAND`. `time` is the wave clock. Coming up out of the
    /// water wets the lens, which dries over `LENS_DRY` seconds. `TERRANE_WATER_LENS=off` turns both off.
    pub fn set_lens(&mut self, under: bool, near_surface: Option<f32>, time: f32) {
        static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if !*ON.get_or_init(|| std::env::var("TERRANE_WATER_LENS").as_deref() != Ok("off")) {
            self.lens = [-1.0, 0.0, 0.0, 0.0];
            return;
        }
        if self.was_under && !under {
            self.surfaced_at = Some(time);
        }
        if under {
            self.surfaced_at = None;
        }
        self.was_under = under;
        let wet = self
            .surfaced_at
            .map_or(0.0, |t0| (1.0 - (time - t0) / LENS_DRY).clamp(0.0, 1.0));
        let line = near_surface.filter(|_| !under).unwrap_or(-1.0);
        self.lens = [line, wet, 0.0, 0.0];
    }

    /// Whether the lens pass has anything to draw this frame.
    pub fn lens_on(&self) -> bool {
        self.lens[0] > 0.0 || self.lens[1] > 0.0
    }

    /// The waterline split and the wet lens over the finished frame (see `set_lens`). The caller has called
    /// `write_params` this frame.
    pub fn draw_lens(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        globals: &wgpu::BindGroup,
        shadow: &wgpu::BindGroup,
    ) {
        let Some(bind) = self.bind.as_ref() else {
            return;
        };
        if !self.lens_on() {
            return;
        }
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("water lens"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            multiview_mask: None,
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        pass.set_pipeline(&self.lens_pipe);
        pass.set_bind_group(0, globals, &[]);
        pass.set_bind_group(1, shadow, &[]);
        pass.set_bind_group(2, bind, &[]);
        pass.draw(0..3, 0..1);
    }

    /// The underwater light shafts, added over the frame. Only while the eye is under the water (`under`) and the
    /// shafts are on. The caller has called `write_params` this frame.
    pub fn draw_shafts(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        globals: &wgpu::BindGroup,
        shadow: &wgpu::BindGroup,
        under: bool,
    ) {
        let Some(bind) = self.bind.as_ref() else {
            return;
        };
        if !under || self.shaft_strength <= 0.0 {
            return;
        }
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("water shafts"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            multiview_mask: None,
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        pass.set_pipeline(&self.shafts);
        pass.set_bind_group(0, globals, &[]);
        pass.set_bind_group(1, shadow, &[]);
        pass.set_bind_group(2, bind, &[]);
        pass.draw(0..3, 0..1);
    }
}

/// Whether a chunk's box (`[min xyz, max xyz]`) is in the frustum. No frustum draws everything.
fn in_view(frustum: Option<&crate::cull::Frustum>, b: &[f32; 6]) -> bool {
    frustum.is_none_or(|f| {
        f.contains_box(
            glam::Vec3::new(b[0], b[1], b[2]),
            glam::Vec3::new(b[3], b[4], b[5]),
        )
    })
}

fn put(
    device: &wgpu::Device,
    map: &mut BTreeMap<ChunkPos, (wgpu::Buffer, u32, [f32; 6])>,
    pos: ChunkPos,
    verts: &[Vertex],
) {
    if verts.is_empty() {
        map.remove(&pos);
        return;
    }
    // The box around the water, a little taller for the assembling rise (pool.rs ASSEMBLE_RISE) and the wave glare.
    let mut b = [f32::MAX, f32::MAX, f32::MAX, f32::MIN, f32::MIN, f32::MIN];
    for v in verts {
        for a in 0..3 {
            b[a] = b[a].min(v.pos[a]);
            b[a + 3] = b[a + 3].max(v.pos[a]);
        }
    }
    b[1] -= 1.0;
    b[4] += 25.0;
    let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: None,
        contents: bytemuck::cast_slice(verts),
        usage: wgpu::BufferUsages::VERTEX,
    });
    map.insert(pos, (buffer, verts.len() as u32, b));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 4 by 3 patch of open water (no land, no deeper water, one depth) becomes one quad over the same area. A cell
    /// that sees land keeps its own quad, and so does every side face.
    #[test]
    fn open_water_tops_merge_into_one_quad() {
        use terrane_core::block::Block;
        use terrane_core::mesh::pack;
        let water = Block::Water as BlockId;
        let mut quads = Vec::new();
        let mut corners = Vec::new();
        let mut depths = Vec::new();
        for z in 0..3 {
            for x in 0..4 {
                quads.push(pack(x, 10, z, 1, 1, 2, water) | 5u64 << 48);
                corners.push(0);
                depths.push(0x0505_0505);
            }
        }
        // A shore cell (a land corner), and a side face.
        quads.push(pack(4, 10, 0, 1, 1, 2, water) | 5u64 << 48);
        corners.push(1);
        depths.push(0x0505_0505);
        quads.push(pack(0, 10, 0, 1, 1, 0, water));
        corners.push(0);
        depths.push(0x0505_0505);
        let (q, c, d, _) = merge_open_tops(
            &quads,
            &corners,
            &depths,
            &vec![NO_RAMP; quads.len()],
            &|_, _, _| 0,
            false,
        );
        assert_eq!(q.len(), 3, "one merged top, the shore cell, the side face");
        assert_eq!((c.len(), d.len()), (3, 3));
        let merged = q
            .iter()
            .find(|&&m| (m >> 18) & 1023 != 0)
            .expect("a merged quad");
        // Along z (bits 18-22) 3 cells, along x (bits 23-27) 4 cells, from the corner (0, 10, 0).
        assert_eq!(((merged >> 18) & 31) + 1, 3);
        assert_eq!(((merged >> 23) & 31) + 1, 4);
        assert_eq!(merged & 0x3ffff, 10 << 6);
        assert_eq!(merged >> 48 & 255, 5, "the depth byte rides along");
        // The vertices cover the same area: 12 cells, so the corners span x 0..4 and z 0..3.
        let pos = ChunkPos::new(0, 0, 0, 0);
        let v = water_vertices(pos, &q, &c, &d, &[], None, None);
        let xs: Vec<f32> = v.iter().map(|v| v.pos[0]).collect();
        let zs: Vec<f32> = v.iter().map(|v| v.pos[2]).collect();
        assert!(xs.iter().any(|&x| x == 4.0) && zs.iter().any(|&z| z == 3.0));
    }

    /// The loose rule (high path) merges cells of different depths and deeper counts, but never a cell that sees land
    /// or one on the outer ring of the shallows (depth byte 1).
    #[test]
    fn loose_merge_ignores_depth_but_keeps_shore_and_ring() {
        use terrane_core::block::Block;
        use terrane_core::mesh::pack;
        let water = Block::Water as BlockId;
        let mut quads = Vec::new();
        let mut corners = Vec::new();
        let mut depths = Vec::new();
        for x in 0..6u32 {
            quads.push(pack(x as usize, 10, 0, 1, 1, 2, water) | ((3 + x as u64) << 48));
            corners.push(1 << 16); // a deeper cell at corner 0, no land
            depths.push(0x0304_0506 + x);
        }
        quads.push(pack(6, 10, 0, 1, 1, 2, water) | 1u64 << 48); // the ring
        corners.push(0);
        depths.push(0x0101_0101);
        quads.push(pack(7, 10, 0, 1, 1, 2, water) | 3u64 << 48); // land at a corner
        corners.push(1);
        depths.push(0x0303_0303);
        let (q, c, d, _) = merge_open_tops(
            &quads,
            &corners,
            &depths,
            &vec![NO_RAMP; quads.len()],
            &|_, _, _| 0,
            true,
        );
        assert_eq!(
            q.len(),
            3,
            "six open cells merge; the ring and the shore cell stay"
        );
        let merged = q
            .iter()
            .position(|&m| (m >> 23) & 31 == 5)
            .expect("a 6-wide quad");
        assert_eq!((c[merged], d[merged]), (0, 0));
        assert_eq!(q[merged] >> 48 & 255, 2, "not marked as the ring");
    }

    #[test]
    fn the_current_s_strength_rides_each_corner_so_it_fades_into_still_water() {
        if !high_path() {
            return;
        }
        // One top face at (0, 10, 0): the current is full at x 0 and gone by x 2, so the face's x 0 corners carry 3
        // in alpha's top bits and its x 1 corners 2 (half strength, rounded), all with the same way in red.
        use terrane_core::mesh::pack;
        let water = terrane_core::block::Block::Water as BlockId;
        let q = [pack(0, 10, 0, 1, 1, 2, water)];
        let flow = |x: f32, _z: f32| Some((1.0, 0.0, (1.0 - x / 2.0).clamp(0.0, 1.0)));
        let v = water_vertices(
            ChunkPos::new(0, 0, 0, 0),
            &q,
            &[0],
            &[0],
            &[NO_RAMP],
            None,
            Some(&flow),
        );
        assert_eq!(v.len(), 6);
        for vert in &v {
            let strength = vert.color[3] >> 6;
            let want = if vert.pos[0] < 0.5 { 3 } else { 2 };
            assert_eq!(strength, want, "corner at x {}", vert.pos[0]);
            assert_eq!(
                vert.color[3] & 63,
                2,
                "the face and level stay in the low bits"
            );
            assert_eq!(vert.color[0], 1, "way 0 (along +x) is code 1");
        }
        // Away from any river the face is still: no way, no strength.
        let none = |_: f32, _: f32| None;
        let v = water_vertices(
            ChunkPos::new(0, 0, 0, 0),
            &q,
            &[0],
            &[0],
            &[NO_RAMP],
            None,
            Some(&none),
        );
        assert!(v.iter().all(|v| v.color[0] == 0 && v.color[3] >> 6 == 0));
    }

    #[test]
    fn water_shader_parses_and_validates() {
        let module = wgpu::naga::front::wgsl::parse_str(crate::with_atmosphere!("water.wgsl"))
            .expect("water.wgsl does not parse");
        wgpu::naga::valid::Validator::new(
            wgpu::naga::valid::ValidationFlags::all(),
            wgpu::naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .expect("water.wgsl does not validate");
    }
}

#[cfg(test)]
mod fall_tests {
    use super::*;

    fn foot(at: [f32; 3], h: f32, top_open: bool, bottom_open: bool) -> FallFoot {
        FallFoot {
            at,
            h,
            top_open,
            bottom_open,
            out: [0.0, 0.0],
        }
    }

    #[test]
    fn a_tall_fall_is_one_foot_as_tall_as_the_whole_sheet() {
        let mut r = BTreeMap::new();
        // Chunk y 2 (blocks 64..96): the foot, a 2-block stub under a sheet that goes on above.
        r.insert(
            ChunkPos::new(0, 0, 2, 0),
            vec![foot([4.5, 94.0, 4.5], 2.0, true, false)],
        );
        // Chunk y 3: the whole chunk, then the top piece in chunk y 4.
        r.insert(
            ChunkPos::new(0, 0, 3, 0),
            vec![foot([4.5, 96.0, 4.5], 32.0, true, true)],
        );
        r.insert(
            ChunkPos::new(0, 0, 4, 0),
            vec![foot([4.5, 128.0, 4.5], 5.0, false, true)],
        );
        let pos = ChunkPos::new(0, 0, 2, 0);
        assert_eq!(fall_height_in(&r, pos, &r[&pos][0]), Some(39.0));
    }
}
