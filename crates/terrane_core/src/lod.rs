//! Level of detail as nested rings around the camera. Level 0 is full detail; each level out
//! doubles the cell size and the distance covered, for about the same number of chunks.
use crate::{ChunkPos, BUILD_MIN_Y, BUILD_TOP_Y, CS};
use std::collections::HashSet;
/// The smallest ring radius, in chunks, that `keep` can crossfade correctly. Below it, a band can overlap
/// the next one, so some fragments are drawn twice and others not at all. Checked by `keep_draws_each_fragment_once`:
/// radius 4 fails from some camera spots, radius 6 never did. A smaller setting is raised to this.
pub const MIN_RADIUS: i32 = 6;

/// Chunks to show for a camera at block position `cam`. `radius` is in chunks and must be even.
/// With radius 6 and 5 levels the view reaches about 3,000 blocks. A smaller radius is raised to `MIN_RADIUS`.
pub fn select(cam: (i32, i32, i32), radius: i32, levels: u8) -> Vec<ChunkPos> {
    rings(&snapped(cam, levels), radius.max(MIN_RADIUS), levels)
}

/// Ring centres for a camera at `cam`, one per level, in that level's chunk units. Each is the
/// camera's chunk index rounded down to an even number, so every ring edge lies on a pair of
/// chunks of the level above. `rings` relies on that alignment.
fn snapped(cam: (i32, i32, i32), levels: u8) -> Vec<[i32; 3]> {
    (0..levels)
        .map(|lod| {
            let size = (CS as i32) << lod;
            [
                cam.0.div_euclid(size) & !1,
                cam.1.div_euclid(size) & !1,
                cam.2.div_euclid(size) & !1,
            ]
        })
        .collect()
}

/// Vertical half-height of every ring, in chunks of its own level.
const RING_HALF_HEIGHT: i32 = 2;

/// A ring's footprint in blocks: the box `lo..hi` it covers, and the chunk size `size` of its level.
/// `keep` reads these to crossfade neighbouring rings.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bounds {
    pub lo: [f32; 3],
    pub hi: [f32; 3],
    pub size: f32,
}

/// How much of `new`'s horizontal and vertical footprint `old` covers, 0 to 1 (the smaller of the three axes).
/// Near 1 for a step, 0 once a teleport or a long flight has left the old ring behind.
pub fn overlap_fraction(old: &Bounds, new: &Bounds) -> f32 {
    (0..3)
        .map(|a| {
            let w = (new.hi[a] - new.lo[a]).max(1.0);
            ((old.hi[a].min(new.hi[a]) - old.lo[a].max(new.lo[a])) / w).clamp(0.0, 1.0)
        })
        .fold(1.0, f32::min)
}

/// The footprint of each ring for the given centres (see `snapped`), one entry per level.
pub fn bounds(centers: &[[i32; 3]], radius: i32) -> Vec<Bounds> {
    let radius = radius.max(MIN_RADIUS);
    centers
        .iter()
        .enumerate()
        .map(|(lod, c)| {
            let size = (CS as i32) << lod;
            let lo = [
                (c[0] - radius) * size,
                (c[1] - RING_HALF_HEIGHT) * size,
                (c[2] - radius) * size,
            ];
            let hi = [
                (c[0] + radius + 1) * size,
                (c[1] + RING_HALF_HEIGHT + 1) * size,
                (c[2] + radius + 1) * size,
            ];
            Bounds {
                lo: lo.map(|v| v as f32),
                hi: hi.map(|v| v as f32),
                size: size as f32,
            }
        })
        .collect()
}

/// Ring membership for the given centres (see `snapped`). Shared by `select` and `Hold`.
///
/// A ring's chunks are skipped only where the finer ring covers the ground and sits at least one of
/// its own chunks inside that ring's edge (horizontally). The band between is drawn by both rings, and
/// `keep` decides which copy shows each fragment, so the two trade places across the band.
fn rings(centers: &[[i32; 3]], radius: i32, levels: u8) -> Vec<ChunkPos> {
    let mut out = Vec::new();
    let mut finer: Option<Bounds> = None;
    let ry = RING_HALF_HEIGHT;
    let all = bounds(centers, radius);
    for lod in 0..levels {
        let size = (CS as i32) << lod;
        let c = centers[lod as usize];
        let range = [
            (c[0] - radius, c[0] + radius + 1),
            (c[1] - ry, c[1] + ry + 1),
            (c[2] - radius, c[2] + radius + 1),
        ];
        let top = (BUILD_TOP_Y - 1).div_euclid(size);
        let floor = BUILD_MIN_Y.div_euclid(size);
        for y in range[1].0.max(floor)..=range[1].1.min(top) {
            for z in range[2].0..=range[2].1 {
                for x in range[0].0..=range[0].1 {
                    if let Some(f) = finer {
                        // Chunk extent in blocks; skipped when it lies in the finer box shrunk by one chunk
                        // in x and z, and inside the finer box in y.
                        let lo = [x * size, y * size, z * size];
                        let hi = [lo[0] + size, lo[1] + size, lo[2] + size];
                        let s = size as f32;
                        let deep = (0..3).all(|a| {
                            let inset = if a == 1 { 0.0 } else { s };
                            lo[a] as f32 >= f.lo[a] + inset && hi[a] as f32 <= f.hi[a] - inset
                        });
                        if deep {
                            continue;
                        }
                    }
                    out.push(ChunkPos::new(lod, x, y, z));
                }
            }
        }
        finer = Some(all[lod as usize]);
    }
    out
}

/// The ring footprints of a `Hold`, after its last `select`. Pass the same `radius`.
impl Hold {
    pub fn bounds(&self, radius: i32) -> Vec<Bounds> {
        bounds(&self.centers, radius)
    }
}

/// The footprints to draw with while `new` is being loaded. A level moves to its new footprint only when its own
/// chunks (`ready[l]`) and those of the next coarser level are all on screen: advancing an edge needs the level's own
/// chunks there, and pulling one back needs the coarser level's chunks to take over the strip it leaves. Until then the
/// level keeps its `shown` footprint, so the crossfade never discards a chunk whose replacement is not drawn yet (a
/// hole of sky colour in the ground). `ready` has one entry per level; a different length than `shown` or `new` takes
/// `new` whole, since the levels themselves changed.
pub fn staged(shown: &[Bounds], new: &[Bounds], ready: &[bool]) -> Vec<Bounds> {
    if shown.len() != new.len() || ready.len() != new.len() {
        return new.to_vec();
    }
    (0..new.len())
        .map(|l| {
            let coarser = ready.get(l + 1).copied().unwrap_or(true);
            if ready[l] && coarser {
                new[l]
            } else {
                shown[l]
            }
        })
        .collect()
}

/// Whether `bounds` still ask for chunk `pos` to be drawn: its ground meets its own level's footprint, and does not lie
/// deep inside the finer footprint (as in `rings`, one chunk in from its edge). A chunk that has left the selection
/// stays on screen while this holds, because the replacement the bounds point to is not the one being drawn yet.
pub fn drawn_under(bounds: &[Bounds], pos: ChunkPos) -> bool {
    let l = pos.lod as usize;
    let Some(b) = bounds.get(l) else {
        return false;
    };
    let size = (CS as i32 * pos.cell()) as f32;
    let (ox, oy, oz) = pos.origin();
    let lo = [ox as f32, oy as f32, oz as f32];
    let hi = [lo[0] + size, lo[1] + size, lo[2] + size];
    if !(0..3).all(|a| lo[a] < b.hi[a] && hi[a] > b.lo[a]) {
        return false;
    }
    if l > 0 {
        let f = &bounds[l - 1];
        let deep = (0..3).all(|a| {
            let inset = if a == 1 { 0.0 } else { size };
            lo[a] >= f.lo[a] + inset && hi[a] <= f.hi[a] - inset
        });
        if deep {
            return false;
        }
    }
    true
}

/// Horizontal distance from `p` to the nearest edge of `b`, inside positive. Negative outside.
fn inset(b: &Bounds, p: [f32; 3]) -> f32 {
    (p[0] - b.lo[0])
        .min(b.hi[0] - p[0])
        .min(p[2] - b.lo[2])
        .min(b.hi[2] - p[2])
}

/// Whether `p` lies inside the box `b`.
fn inside(b: &Bounds, p: [f32; 3]) -> bool {
    (0..3).all(|a| p[a] >= b.lo[a] && p[a] < b.hi[a])
}

/// How much of a coarser chunk's size the finer copy takes to fade out, measured in from its outer edge. It must be
/// under 1: the coarser copy yields from a full chunk in, and the gap between the two is what keeps a grazing ray from
/// losing both. A coarse surface a block higher than the fine one is met some blocks nearer the camera, so with no gap
/// (1.0, until 21 Dec 2026) the fine copy dropped the pixel at its hit while the coarse copy had already yielded at its
/// own, and rows of sky dots showed in the ground. `wgsl` mirrors this.
pub const FINE_FADE: f32 = 0.5;

/// Whether ring `lod` draws the fragment at world position `p`, given the threshold `t` in [0, 1) for
/// that fragment (an ordered dither value, the same for both rings at one pixel).
///
/// Across the band where a finer ring meets a coarser one, the fine copy is kept while `t` is below
/// `inset / coarse size`. The coarse copy stays through the whole band and yields only once the finer ring is a
/// whole coarse chunk deep (`inset >= size`), where the finer ring has already skipped its chunks. The renderer
/// pushes a coarse chunk back along the view ray by `COARSE_PUSH` per level, so where both copies are drawn the fine
/// one wins the depth test and the coarse one shows where the fade dropped the fine one. Before (until 12 Dec 2026)
/// the coarse copy also dropped by `t`: where it stood above the fine ground, a ray lost both copies at one pixel and
/// saw through the ground (`seamscan`). `wgsl` mirrors this function.
pub fn keep(bounds: &[Bounds], lod: usize, p: [f32; 3], t: f32) -> bool {
    keep_masked(bounds, lod, p, t, true, true)
}

/// `keep` with what is really on screen around the chunk. `covered`: the finer level draws the octant of this chunk
/// that `p` lies in (its finer chunk there has arrived). `parent`: the coarser chunk over this one is drawn. A coarse
/// chunk yields to the finer ring only where the finer chunks are there, and a fine chunk fades out across the band
/// only where the coarse chunk behind it is, so ground is never left to a level that has nothing on screen there,
/// whatever the bounds say. With both true this is `keep`. The app packs both into each chunk's instance code
/// (`pool::Pool::cover_mask`); `wgsl` mirrors this function.
pub fn keep_masked(
    bounds: &[Bounds],
    lod: usize,
    p: [f32; 3],
    t: f32,
    covered: bool,
    parent: bool,
) -> bool {
    if lod > 0 && covered {
        let f = &bounds[lod - 1];
        if inside(f, p) && inset(f, p) >= bounds[lod].size {
            return false;
        }
    }
    if parent {
        if let Some(c) = bounds.get(lod + 1) {
            if inside(c, p) && t >= inset(&bounds[lod], p) / (c.size * FINE_FADE) {
                return false;
            }
        }
    }
    true
}

/// The octant (bit 0 x, bit 1 y, bit 2 z) of a chunk of level `lod` that the point `p` lies in: which of its eight
/// finer chunks holds `p`. `wgsl` mirrors this.
pub fn octant(lod: u8, p: [f32; 3]) -> u32 {
    let half = ((CS as i32) << lod) as f32 * 0.5;
    let bit = |v: f32| ((v / half).floor() as i64 & 1) as u32;
    bit(p[0]) | (bit(p[1]) << 1) | (bit(p[2]) << 2)
}

/// How far `face_point` moves a face fragment into its own block before `keep` tests it.
pub const FACE_INSET: f32 = 0.01;

/// The point `keep` must test for a fragment at `p` on face `face` (0 +x, 1 -x, 2 +y, 3 -y, 4 +z, 5 -z): moved a
/// little against the face's normal, into the block the face belongs to. A face lies on its block's edge, so where
/// that edge is also a ring's edge (the top and bottom of a ring box are on chunk lines), the bare face position
/// says the face is inside the finer ring though its block is outside it. The coarse copy then yields and the finer
/// ring has no chunk there: a whole layer of tops vanished (flying up, the ground at the finer box's floor showed
/// sky in streaks, 13 Dec 2026), and float error along the plane made it flicker pixel by pixel. `wgsl` mirrors this.
pub fn face_point(p: [f32; 3], face: u32) -> [f32; 3] {
    let mut q = p;
    let a = (face / 2) as usize % 3;
    q[a] += if face.is_multiple_of(2) {
        -FACE_INSET
    } else {
        FACE_INSET
    };
    q
}

/// How far a coarse chunk is pushed back along the view ray, as a fraction of its distance, per level. The shader's
/// `COARSE_PUSH` is the same value.
pub const COARSE_PUSH: f32 = 0.002;

/// The push never exceeds this many blocks along the ray. Without a cap, the push grows with distance until it equals
/// a whole-block height gap between a coarse and a fine top, and the two z-fight in rows across the flat layer
/// (seen flying up high, 12 Dec 2026). Capped under one block, no integer gap can meet it. `wgsl` mirrors this.
pub const COARSE_PUSH_MAX: f32 = 0.5;

/// The depth factor for a chunk of level `lod` at `dist` blocks from the eye.
pub fn coarse_push(lod: u32, dist: f32) -> f32 {
    1.0 + (COARSE_PUSH * lod as f32).min(COARSE_PUSH_MAX / dist.max(1.0))
}

/// Ring selection with hysteresis. `select` moves a ring the moment the camera crosses an even chunk
/// boundary, so a camera that jitters or walks back and forth across one rebuilds a whole edge of
/// chunks each time. `Hold` keeps each level's centre until the camera is half a chunk of that level
/// past the ring's edge. Centres stay even, so the nesting in `rings` still holds. The rings can lag
/// the camera by up to half a chunk, which the view distance easily absorbs.
#[derive(Default)]
pub struct Hold {
    centers: Vec<[i32; 3]>,
    /// The camera of the last `select`, to tell a jump from a step.
    last: Option<(i32, i32, i32)>,
}

/// A camera that moves this many blocks along any axis between two selections has jumped (a teleport, or the character
/// select handing over to the world): every ring is centred on it afresh. Held centres only make sense for a camera
/// that moves in steps. After a jump the coarse rings (whose bands are hundreds of blocks wide) would keep the centres
/// of the old place, so their boxes no longer nested in the finer rings, and a coarse chunk covering the player's feet
/// was drawn at its coarse size ("brown wedges", 18 Dec 2026).
pub const JUMP_BLOCKS: i32 = 3 * CS as i32;

impl Hold {
    /// Forgets the held centres, so the next `select` centres every ring on its camera exactly as `select` would
    /// for a fresh `Hold`. For when the point the rings follow jumps back to the camera (a flight lead ends).
    pub fn recenter(&mut self) {
        self.centers.clear();
        self.last = None;
    }

    /// Chunks to show for `cam`, keeping the previous centres while the camera stays inside the band.
    pub fn select(&mut self, cam: (i32, i32, i32), radius: i32, levels: u8) -> Vec<ChunkPos> {
        let radius = radius.max(MIN_RADIUS);
        let fresh = snapped(cam, levels);
        let jumped = self.last.is_some_and(|l| {
            (l.0 - cam.0).abs() >= JUMP_BLOCKS
                || (l.1 - cam.1).abs() >= JUMP_BLOCKS
                || (l.2 - cam.2).abs() >= JUMP_BLOCKS
        });
        self.last = Some(cam);
        if self.centers.len() != fresh.len() || jumped {
            self.centers = fresh;
        } else {
            let c = [cam.0, cam.1, cam.2];
            for (lod, held_centers) in self.centers.iter_mut().enumerate() {
                let size = (CS as i32) << lod;
                let margin = size / 2;
                for (axis, held) in held_centers.iter_mut().enumerate() {
                    let lo = *held * size - margin;
                    let hi = (*held + 2) * size + margin;
                    if c[axis] < lo || c[axis] >= hi {
                        *held = fresh[lod][axis];
                    }
                }
            }
        }
        rings(&self.centers, radius, levels)
    }
}

/// Chunks whose centre lies within this many blocks (horizontally) of the camera build first, nearest first.
/// Inside this radius a missing chunk shows as a hole in the ground, so it is filled before the horizon.
pub const NEAR_BLOCKS: i64 = 208;

/// The order to build `chunks` in, first to build first, for a camera at block position `cam`.
///
/// Two tiers. First, every chunk within `NEAR_BLOCKS` of the camera, nearest first, whatever its level, so the
/// ground around the player has no hole. Then the rest, coarsest level first, so the horizon fills while the
/// finer rings are still queued; within a level, nearest first. The result depends only on the chunk set and
/// the camera, so the same view always builds in the same order.
pub fn load_order(cam: (i32, i32, i32), chunks: Vec<ChunkPos>) -> Vec<ChunkPos> {
    load_order_within(cam, chunks, NEAR_BLOCKS)
}

/// `load_order` with the near radius given in blocks. `0` builds coarse-first with no near tier.
pub fn load_order_within(
    cam: (i32, i32, i32),
    mut chunks: Vec<ChunkPos>,
    near_blocks: i64,
) -> Vec<ChunkPos> {
    let key = |p: &ChunkPos| {
        // Chunk centre in blocks, relative to the camera, squared horizontally and in full.
        let s = (CS as i64) << p.lod;
        let half = s / 2;
        let dx = p.x as i64 * s + half - cam.0 as i64;
        let dy = p.y as i64 * s + half - cam.1 as i64;
        let dz = p.z as i64 * s + half - cam.2 as i64;
        let horiz2 = dx * dx + dz * dz;
        let near = horiz2 <= near_blocks * near_blocks;
        // Equal distances fall back to position, so the order never depends on the input order.
        (
            !near,
            if near { 0 } else { -(p.lod as i32) },
            dx * dx + dy * dy + dz * dz,
            (p.x, p.y, p.z),
        )
    };
    chunks.sort_by_key(key);
    chunks
}
/// The order to build `chunks` in once the first view is on screen, for a camera at block position `cam`.
///
/// Ground that nothing draws yet (`bare`) comes before ground a coarser or finer chunk already stands in for, so a
/// flight fills holes before it sharpens detail. Within each group, chunks go in the order of their distance measured
/// in their own sizes, which gives every level the same angular resolution: a chunk of level 4 at 1,500 blocks ranks
/// with a chunk of level 0 at 100, not behind all of them. (`load_order` builds all near chunks first and then
/// coarse first, which in a fast flight never reaches the horizon: the near chunks are replaced faster than they are
/// built.) The result depends only on the arguments.
pub fn urgency_order(
    cam: (i32, i32, i32),
    chunks: Vec<ChunkPos>,
    bare: impl Fn(ChunkPos) -> bool,
) -> Vec<ChunkPos> {
    urgency_order_ahead(cam, chunks, bare, [0.0; 3])
}

/// How much `urgency_order_ahead` favours chunks in the direction of travel: straight ahead a chunk ranks as if it
/// were `1 - AHEAD_WEIGHT` times as far, straight behind `1 + AHEAD_WEIGHT` times.
pub const AHEAD_WEIGHT: f64 = 0.5;

/// `urgency_order` for a camera moving along `ahead` (a unit vector, or zero when still): within each group a chunk's
/// distance is scaled by `1 - AHEAD_WEIGHT * cos`, the angle measured between the travel and the chunk. In a fast flight
/// the ground ahead, which the player is looking at and flying into, builds before the ground behind, which is about
/// to leave the view anyway. Zero `ahead` gives `urgency_order` exactly.
pub fn urgency_order_ahead(
    cam: (i32, i32, i32),
    mut chunks: Vec<ChunkPos>,
    bare: impl Fn(ChunkPos) -> bool,
    ahead: [f32; 3],
) -> Vec<ChunkPos> {
    let a = [ahead[0] as f64, ahead[1] as f64, ahead[2] as f64];
    let key = |p: &ChunkPos| {
        let s = (CS as i64) << p.lod;
        let half = s / 2;
        let dx = p.x as i64 * s + half - cam.0 as i64;
        let dy = p.y as i64 * s + half - cam.1 as i64;
        let dz = p.z as i64 * s + half - cam.2 as i64;
        // Distance in chunks of the chunk's own size, fixed point (x16) so the key stays an integer.
        let len = ((dx * dx + dy * dy + dz * dz) as f64).sqrt();
        let cos = if len > 0.0 {
            (dx as f64 * a[0] + dy as f64 * a[1] + dz as f64 * a[2]) / len
        } else {
            0.0
        };
        let d = len / s as f64 * (1.0 - AHEAD_WEIGHT * cos);
        (!bare(*p), (d * 16.0) as i64, p.lod, (p.x, p.y, p.z))
    };
    chunks.sort_by_key(key);
    chunks
}

/// The order to build `chunks` in right after a teleport: the ground around the camera (level 0 within `near` blocks)
/// first, then the coarsest level to the finest, nearest first within a level. The horizon fills in a few batches
/// instead of arriving last, which is how `urgency_order` ranks it when the view is mostly bare. Ground that nothing draws
/// (`bare`) still goes before ground already covered. The result depends only on the arguments.
pub fn teleport_order(
    cam: (i32, i32, i32),
    mut chunks: Vec<ChunkPos>,
    near: i32,
    bare: impl Fn(ChunkPos) -> bool,
) -> Vec<ChunkPos> {
    let key = |p: &ChunkPos| {
        let s = (CS as i64) << p.lod;
        let half = s / 2;
        let dx = p.x as i64 * s + half - cam.0 as i64;
        let dy = p.y as i64 * s + half - cam.1 as i64;
        let dz = p.z as i64 * s + half - cam.2 as i64;
        let d = dx * dx + dy * dy + dz * dz;
        let close = p.lod == 0 && d <= (near as i64) * (near as i64);
        (
            !bare(*p),
            !close,
            std::cmp::Reverse(if close { 0 } else { p.lod }),
            d,
            (p.x, p.y, p.z),
        )
    };
    chunks.sort_by_key(key);
    chunks
}

/// Which of a chunk's six faces get side walls. Face order matches `mesh`: -x, +x, -y, +y, -z, +z.
/// A face is open (walled) unless the chunk beyond it is drawn at the same level, because only
/// level boundaries can show a crack. Two drawn chunks at the same level have identical data
/// across their shared face, so their faces stay closed and no wall is built inside the terrain.
/// The bottom of the build range (y below -512) is always solid, so the bottom face is never opened there.
pub fn open_faces(selected: &HashSet<ChunkPos>, pos: ChunkPos) -> [bool; 6] {
    let mut open = [true; 6];
    for (f, o) in open.iter_mut().enumerate() {
        let (axis, step) = (f / 2, if f % 2 == 0 { -1 } else { 1 });
        let mut n = [pos.x, pos.y, pos.z];
        n[axis] += step;
        if axis == 1 && step < 0 && n[1] * (CS as i32 * pos.cell()) < crate::BUILD_MIN_Y {
            *o = false;
            continue;
        }
        // The top is never walled: the air above a finer chunk's top is the coarser chunk's data, and a
        // wall there is a flat face inside the terrain, which shows as stripes on flat ground.
        if axis == 1 && step > 0 {
            *o = false;
            continue;
        }
        if selected.contains(&ChunkPos::new(pos.lod, n[0], n[1], n[2])) {
            *o = false;
        }
    }
    open
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The fragments drawn at block `p` with threshold `t`: how many selected chunks contain `p` and
    /// `keep` their level for it. Exactly one must be drawn, and at least one chunk must cover `p`.
    fn drawn_at(sel: &[ChunkPos], bounds: &[Bounds], p: (i32, i32, i32), t: f32) -> (usize, usize) {
        let p3 = [p.0 as f32, p.1 as f32, p.2 as f32];
        let (mut covering, mut drawn) = (0, 0);
        for c in sel {
            let (ox, oy, oz) = c.origin();
            let s = CS as i32 * c.cell();
            if p.0 >= ox && p.0 < ox + s && p.1 >= oy && p.1 < oy + s && p.2 >= oz && p.2 < oz + s {
                covering += 1;
                if keep(bounds, c.lod as usize, p3, t) {
                    drawn += 1;
                }
            }
        }
        (covering, drawn)
    }

    #[test]
    fn teleport_order_fills_the_ground_around_the_camera_then_coarse_to_fine() {
        let chunks = vec![
            ChunkPos::new(0, 40, 0, 0),
            ChunkPos::new(3, 2, 0, 0),
            ChunkPos::new(0, 1, 0, 0),
            ChunkPos::new(5, 1, 0, 0),
            ChunkPos::new(1, 4, 0, 0),
        ];
        let got = teleport_order((8, 0, 8), chunks, 64, |_| true);
        assert_eq!(got[0], ChunkPos::new(0, 1, 0, 0));
        let lods: Vec<u8> = got.iter().map(|p| p.lod).collect();
        assert_eq!(lods, vec![0, 5, 3, 1, 0]);
    }

    /// For a fragment at `p` and any threshold, exactly one selected chunk draws it. Checked at the
    /// smallest radius the view can use, from camera spots that are off the snapped grid.
    /// The masks as the app's pool works them out from the chunks on screen (`Pool::cover_mask`).
    fn masks_for(present: &HashSet<ChunkPos>, c: ChunkPos, p: [f32; 3]) -> (bool, bool) {
        let child = |q: ChunkPos, o: u32| {
            ChunkPos::new(
                q.lod - 1,
                q.x * 2 + (o & 1) as i32,
                q.y * 2 + ((o >> 1) & 1) as i32,
                q.z * 2 + ((o >> 2) & 1) as i32,
            )
        };
        let covered = c.lod > 0 && {
            let k = child(c, octant(c.lod, p));
            present.contains(&k) || (k.lod > 0 && (0..8).all(|o| present.contains(&child(k, o))))
        };
        let parent = present.contains(&ChunkPos::new(c.lod + 1, c.x >> 1, c.y >> 1, c.z >> 1));
        (covered, parent)
    }

    fn holds(c: &ChunkPos, p: [f32; 3]) -> bool {
        let (ox, oy, oz) = c.origin();
        let s = (CS as i32 * c.cell()) as f32;
        let o = [ox as f32, oy as f32, oz as f32];
        (0..3).all(|a| p[a] >= o[a] && p[a] < o[a] + s)
    }

    #[test]
    fn with_masks_the_bounds_can_jump_to_the_new_view_while_half_of_it_is_loaded() {
        // The old view is all on screen (its chunks stay until their ground is covered), the camera moves, the bounds
        // go straight to the new view, and only some of its chunks have arrived. Every point the old view drew is
        // still drawn by someone at every dither threshold.
        let mut seed = 7u64;
        let mut rnd = |n: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) % n
        };
        let mut hold = Hold::default();
        let mut cam = (5i32, 80i32, 9i32);
        let mut old = hold.select(cam, 6, 5);
        for step in 0..30 {
            let d = [96i32, 40, 300, 10][step % 4];
            cam.0 += rnd(2 * d as u64 + 1) as i32 - d;
            cam.1 = (cam.1 + rnd(41) as i32 - 20).clamp(20, 400);
            cam.2 += rnd(2 * d as u64 + 1) as i32 - d;
            let new = hold.select(cam, 6, 5);
            let b = hold.bounds(6);
            let mut present: HashSet<ChunkPos> = old.iter().copied().collect();
            for c in &new {
                if rnd(2) == 0 {
                    present.insert(*c);
                }
            }
            for _ in 0..400 {
                let p = [
                    (cam.0 as i64 + rnd(900) as i64 - 450) as f32 + 0.3,
                    (cam.1 as i64 + rnd(160) as i64 - 80).max(1) as f32 + 0.5,
                    (cam.2 as i64 + rnd(900) as i64 - 450) as f32 + 0.7,
                ];
                if !old.iter().any(|c| holds(c, p)) {
                    continue;
                }
                for t in [0.03f32, 0.35, 0.7, 0.97] {
                    let drawn = present
                        .iter()
                        .filter(|c| holds(c, p))
                        .filter(|c| {
                            let (cov, par) = masks_for(&present, **c, p);
                            keep_masked(&b, c.lod as usize, p, t, cov, par)
                        })
                        .count();
                    assert!(
                        drawn >= 1,
                        "hole at {p:?} t {t}, camera {cam:?}, step {step}"
                    );
                }
            }
            old = present.into_iter().collect();
        }
    }

    #[test]
    fn a_flight_builds_the_ground_ahead_first_and_standing_still_changes_nothing() {
        // Two chunks of the finest level: one five chunks ahead of the flight, one four behind.
        let ahead_chunk = ChunkPos::new(0, 5, 0, 0);
        let behind_chunk = ChunkPos::new(0, -4, 0, 0);
        let cam = (16, 16, 16);
        let list = vec![behind_chunk, ahead_chunk];
        let still = urgency_order(cam, list.clone(), |_| true);
        assert_eq!(
            still,
            vec![behind_chunk, ahead_chunk],
            "still: nearest first"
        );
        let flying = urgency_order_ahead(cam, list.clone(), |_| true, [1.0, 0.0, 0.0]);
        assert_eq!(
            flying,
            vec![ahead_chunk, behind_chunk],
            "flying +x: the chunk ahead first"
        );
        assert_eq!(urgency_order_ahead(cam, list, |_| true, [0.0; 3]), still);
        // Bare ground still goes before covered ground, whatever the direction.
        let covered_ahead = urgency_order_ahead(
            cam,
            vec![ahead_chunk, behind_chunk],
            |p| p == behind_chunk,
            [1.0, 0.0, 0.0],
        );
        assert_eq!(covered_ahead, vec![behind_chunk, ahead_chunk]);
    }

    #[test]
    fn with_the_whole_view_loaded_the_masks_change_nothing() {
        let mut hold = Hold::default();
        for (i, cam) in [(5, 80, 9), (700, 60, -300), (-1500, 200, 40)]
            .into_iter()
            .enumerate()
        {
            let sel = hold.select(cam, 6, 5);
            let b = hold.bounds(6);
            let present: HashSet<ChunkPos> = sel.iter().copied().collect();
            let mut checked = 0;
            for k in 0..3000 {
                let p = [
                    cam.0 as f32 + ((k * 37 + i * 11) % 1200) as f32 - 600.3,
                    cam.1 as f32 + ((k * 13) % 120) as f32 - 60.5,
                    cam.2 as f32 + ((k * 71) % 1200) as f32 - 600.7,
                ];
                for c in sel.iter().filter(|c| holds(c, p)) {
                    let (cov, par) = masks_for(&present, *c, p);
                    for t in [0.03f32, 0.5, 0.97] {
                        assert_eq!(
                            keep(&b, c.lod as usize, p, t),
                            keep_masked(&b, c.lod as usize, p, t, cov, par),
                            "{c:?} at {p:?} t {t}"
                        );
                        checked += 1;
                    }
                }
            }
            assert!(checked > 1000);
        }
    }

    #[test]
    fn keep_draws_each_fragment_at_least_once_and_only_in_bands() {
        let mut seed = 99u64;
        let mut rnd = |n: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) % n
        };
        let mut hold = Hold::default();
        let mut cam = (37i32, 70i32, -41i32);
        for _ in 0..40 {
            cam.0 += rnd(301) as i32 - 150;
            cam.2 += rnd(301) as i32 - 150;
            let sel = hold.select(cam, 2, 6);
            let b = hold.bounds(2);
            for _ in 0..300 {
                let p = [
                    (cam.0 as i64 + rnd(600) as i64 - 300) as f32 + 0.3,
                    cam.1 as f32 + 0.5,
                    (cam.2 as i64 + rnd(600) as i64 - 300) as f32 + 0.7,
                ];
                for t in [0.05f32, 0.35, 0.7, 0.95] {
                    let drawn = sel
                        .iter()
                        .filter(|c| {
                            let (ox, oy, oz) = c.origin();
                            let s = (CS as i32 * c.cell()) as f32;
                            let o = [ox as f32, oy as f32, oz as f32];
                            (0..3).all(|a| p[a] >= o[a] && p[a] < o[a] + s)
                                && keep(&b, c.lod as usize, p, t)
                        })
                        .count();
                    assert!(
                        (1..=3).contains(&drawn),
                        "point {p:?} threshold {t} with camera {cam:?}: drawn {drawn}"
                    );
                }
            }
        }
    }

    /// A camera high above the ground puts the finer box's floor on a chunk line. A top face lying on that line
    /// belongs to the block below it, which only the coarser ring holds, so the coarser ring must keep it.
    #[test]
    fn a_top_face_on_the_finer_floor_is_drawn_once() {
        let cam = (40, 150, 40);
        let sel = select(cam, 6, 5);
        let b = bounds(&snapped(cam, 5), 6);
        let floor = b[0].lo[1];
        assert_eq!(floor, 64.0);
        let p = [41.3, floor, 39.6];
        let owners = |q: [f32; 3]| {
            sel.iter()
                .filter(|c| {
                    let (ox, oy, oz) = c.origin();
                    let s = (CS as i32 * c.cell()) as f32;
                    let o = [ox as f32, oy as f32, oz as f32];
                    let blk = [q[0], floor - 0.5, q[2]];
                    (0..3).all(|a| blk[a] >= o[a] && blk[a] < o[a] + s)
                        && keep(&b, c.lod as usize, q, 0.5)
                })
                .count()
        };
        assert_eq!(owners(p), 0, "the bare face point drops the top (the bug)");
        assert_eq!(owners(face_point(p, 2)), 1);
        // The finer ring's own top at its ceiling: the face point stays inside and the coarse copy yields.
        let top = b[0].hi[1];
        let q = face_point([41.3, top, 39.6], 2);
        assert!(inside(&b[0], q));
    }

    #[test]
    fn a_radius_below_the_minimum_is_raised() {
        let cam = (1234, 70, -987);
        assert_eq!(select(cam, 2, 5), select(cam, MIN_RADIUS, 5));
        assert_eq!(
            Hold::default().select(cam, 2, 5),
            select(cam, MIN_RADIUS, 5)
        );
    }

    #[test]
    fn hold_matches_select_on_its_first_frame() {
        let cam = (1234, 70, -987);
        assert_eq!(Hold::default().select(cam, 6, 4), select(cam, 6, 4));
    }

    #[test]
    fn a_jump_centres_every_ring_afresh() {
        // The character select looks from far below the world, then the game starts at the spawn: the coarse rings' bands
        // are hundreds of blocks tall, so without the jump rule they keep the old height and stop nesting in the finer
        // rings. A coarse chunk then covered the spawn at its coarse size.
        let mut hold = Hold::default();
        hold.select((0, -408, 0), 10, 6);
        let after = (9, 78, 85);
        assert_eq!(hold.select(after, 10, 6), select(after, 10, 6));
        // Same for a teleport inside the world.
        let far = (3000, 130, 3000);
        assert_eq!(hold.select(far, 10, 6), select(far, 10, 6));
    }

    #[test]
    fn jitter_across_a_boundary_keeps_the_rings() {
        // Chunk boundaries at level 0 are every 64 blocks on x; the camera walks 60 to 68 across x = 64.
        let mut hold = Hold::default();
        let first = hold.select((70, 64, 0), 6, 4);
        let mut changes = 0;
        for x in (60..=68).cycle().take(200) {
            if hold.select((x, 64, 0), 6, 4) != first {
                changes += 1;
            }
        }
        assert_eq!(
            changes, 0,
            "rings moved while the camera stayed in the band"
        );
        // Without hysteresis the same walk does move the rings, so the test is not vacuous.
        assert!((60..=68).any(|x| select((x, 64, 0), 6, 4) != first));
    }

    #[test]
    fn ring_moves_once_the_camera_leaves_the_band() {
        let mut hold = Hold::default();
        hold.select((70, 64, 0), 6, 4);
        assert_eq!(hold.select((40, 64, 0), 6, 4), select((40, 64, 0), 6, 4));
    }

    #[test]
    fn hold_keeps_rings_nested_on_a_random_walk() {
        let mut seed = 7u64;
        let mut rnd = |n: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) % n
        };
        let mut cam = (0i32, 64i32, 0i32);
        let mut hold = Hold::default();
        for _ in 0..300 {
            let span: i32 = if rnd(20) == 0 { 400 } else { 40 };
            cam.0 += rnd(2 * span as u64 + 1) as i32 - span;
            cam.2 += rnd(2 * span as u64 + 1) as i32 - span;
            cam.1 = (cam.1 + rnd(9) as i32 - 4).clamp(40, 200);
            let sel = hold.select(cam, 6, 4);
            let bounds = hold.bounds(6);
            // Sample inside the finest ring, where the view is guaranteed to reach for any hold lag.
            for _ in 0..12 {
                let p = (
                    cam.0 + rnd(257) as i32 - 128,
                    cam.1 + rnd(33) as i32 - 16,
                    cam.2 + rnd(257) as i32 - 128,
                );
                let t = rnd(1000) as f32 / 1000.0;
                let (covering, drawn) = drawn_at(&sel, &bounds, p, t);
                assert!(covering >= 1, "no ring covers {p:?} with camera {cam:?}");
                assert!(
                    (1..=3).contains(&drawn),
                    "point {p:?} t {t} with camera {cam:?}: drawn {drawn}"
                );
            }
        }
    }

    #[test]
    fn crossfade_draws_each_fragment_at_least_once_across_the_band() {
        // Walk the camera across a ring edge and check every block in a strip over the band, for
        // many thresholds: every fragment is drawn by the fine copy, the coarse copy or both (never none).
        let cam = (0, 64, 0);
        let sel = select(cam, 6, 4);
        let bounds = bounds(&snapped(cam, 4), 6);
        // The finest ring's east edge sits at 6 chunks of 32 blocks from the snapped centre.
        let edge = bounds[0].hi[0] as i32;
        for x in (edge - 80)..(edge + 80) {
            for t in [0.02f32, 0.3, 0.5, 0.77, 0.98] {
                let (covering, drawn) = drawn_at(&sel, &bounds, (x, 64, 0), t);
                assert!(covering >= 1, "x {x} is not covered");
                assert!((1..=3).contains(&drawn), "x {x} t {t}: drawn {drawn}");
            }
        }
        // And the band is real: the coarse ring has chunks inside the fine ring's footprint there.
        let inside_fine = sel
            .iter()
            .filter(|c| c.lod == 1)
            .any(|c| (c.origin().0) < edge && c.origin().0 + 64 > edge - 64);
        assert!(inside_fine, "no coarse chunk in the band at the fine edge");
    }

    #[test]
    fn overlap_is_one_for_the_same_ring_and_zero_after_a_jump() {
        let a = bounds(&[[10, 2, 10]], 6)[0];
        let near = bounds(&[[11, 2, 10]], 6)[0];
        let far = bounds(&[[200, 2, 10]], 6)[0];
        assert_eq!(overlap_fraction(&a, &a), 1.0);
        assert!(overlap_fraction(&a, &near) > 0.9);
        assert_eq!(overlap_fraction(&a, &far), 0.0);
    }
    #[test]
    fn staged_bounds_move_a_level_only_when_it_and_the_next_coarser_are_ready() {
        let old = bounds(&[[10, 2, 10], [4, 1, 4], [2, 0, 2]], 6);
        let new = bounds(&[[12, 2, 10], [6, 1, 4], [2, 0, 2]], 6);
        assert_eq!(staged(&old, &new, &[true, true, true]), new);
        assert_eq!(staged(&old, &new, &[false, true, true])[0], old[0]);
        // Level 0 is ready but level 1 is not: level 0 stays, so level 1 can cover what it gives up.
        let held = staged(&old, &new, &[true, false, true]);
        assert_eq!(held[0], old[0]);
        assert_eq!(held[1], old[1]);
        assert_eq!(held[2], new[2]);
        // A change of level count takes the new bounds whole.
        assert_eq!(staged(&old[..2], &new, &[true; 3]), new);
    }

    #[test]
    fn a_chunk_is_drawn_under_bounds_that_reach_it_and_not_deep_inside_the_finer_ring() {
        let b = bounds(&[[10, 2, 10], [4, 1, 4], [2, 0, 2]], 6);
        // Level 0 at the ring's middle, and level 0 far outside it.
        assert!(drawn_under(&b, ChunkPos::new(0, 10, 2, 10)));
        assert!(!drawn_under(&b, ChunkPos::new(0, 100, 2, 10)));
        // Level 1 inside the fine ring is deep and not drawn; at the fine ring's edge it is.
        assert!(!drawn_under(&b, ChunkPos::new(1, 5, 1, 5)));
        assert!(drawn_under(&b, ChunkPos::new(1, 2, 1, 5)));
        // A level the bounds do not have.
        assert!(!drawn_under(&b[..1], ChunkPos::new(1, 2, 1, 5)));
    }

    #[test]
    fn bare_ground_builds_first_and_levels_rank_by_distance_in_their_own_sizes() {
        let cam = (0, 64, 0);
        let near_fine = ChunkPos::new(0, 3, 2, 0);
        let far_coarse = ChunkPos::new(4, 3, 0, 0);
        let covered_near = ChunkPos::new(0, 1, 2, 0);
        let order = urgency_order(cam, vec![covered_near, far_coarse, near_fine], |p| {
            p != covered_near
        });
        // The covered chunk is last although it is the nearest.
        assert_eq!(order.last(), Some(&covered_near));
        // Among bare ground the far level-4 chunk (about 3 of its own sizes away) ranks with the near fine one.
        assert_eq!(order.len(), 3);
        let again = urgency_order(cam, vec![near_fine, covered_near, far_coarse], |p| {
            p != covered_near
        });
        assert_eq!(order, again);
    }

    #[test]
    fn the_coarse_push_never_reaches_a_whole_block() {
        for lod in 1..6u32 {
            for d in [1.0f32, 40.0, 125.0, 300.0, 900.0, 5000.0] {
                let along = (coarse_push(lod, d) - 1.0) * d;
                assert!(along <= COARSE_PUSH_MAX + 1e-3, "lod {lod} at {d}: {along}");
            }
        }
        // Near the eye the push stays the old fraction.
        assert!((coarse_push(2, 20.0) - 1.004).abs() < 1e-6);
    }
}
