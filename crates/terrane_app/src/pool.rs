//! Chunk geometry in pooled buffers. A page is one vertex buffer that many chunks share. A chunk takes
//! a range of vertices inside a page, laid out as the mesher's `Ranges`: opaque first, then leaves. Each
//! part gets one record in the page's record list, so the culler (gpu_cull.rs) can test it on the GPU.
//!
//! The range and slot bookkeeping is plain Rust with no GPU types, so it is tested by `cargo test`.

use crate::cull::Frustum;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Write;
use std::sync::OnceLock;
use terrane_core::{ChunkPos, CS};
use wgpu::util::DeviceExt;

/// Bytes per vertex: `Vertex` in mesh.rs (`Float32x3` then `Unorm8x4`).
pub const VERTEX_BYTES: u64 = 16;
/// Bytes per record on the GPU (see `Record` in gpu_cull.wgsl).
pub const RECORD_BYTES: u64 = 48;
/// Vertices in a page: 2^21 vertices is 32 MiB.
pub const PAGE_VERTICES: u32 = 1 << 21;
/// Slots per kind per page. The view holds about 2,800 chunks, so 4,096 is enough.
/// Must be a multiple of 64, the culler's workgroup size.
pub const PAGE_SLOTS: u32 = 4096;
/// Record kinds: opaque geometry (drawn with the world pipeline) and leaves (the leaf pipeline).
/// Kind k of a page uses record and argument indices `k * PAGE_SLOTS ..`.
/// Instance bit 20: the draw is an indexed leaf part (four vertices a quad). Read by `vs_main`.
pub const INDEXED_BIT: u32 = 1 << 20;
/// Bit where a chunk's coverage mask starts in its instance code (`Pool::cover_mask`; bit 20 is `INDEXED_BIT`).
pub const MASK_SHIFT: u32 = 21;
/// Instance bit 30: the chunk lies where it never snows. The shader reads it as bit 9 of the mask word (`shade`).
pub const DRY_BIT: u32 = 1 << 30;
/// The mask bit that says the chunk's parent (the next coarser chunk over it) is drawn.
pub const PARENT_BIT: u32 = 1 << 8;
/// Every octant covered and the parent drawn: the ring crossfade exactly as it was before the masks.
pub const MASK_ALL: u32 = 0x1FF;

/// Whether chunks carry coverage masks (the default). `TERRANE_COVER=off` gives every chunk `MASK_ALL` and puts the
/// world thread back on staged ring bounds (see `worker`), for an A/B against the old streaming.
pub fn cover_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_COVER").as_deref() != Ok("off"))
}

/// Whether new ground waits for the reveal front before it shows (the old way: up to `SPREAD_SECS` after it arrived,
/// and never before a reveal given out earlier). Off by default: a chunk over new ground shows the frame it arrives,
/// with its rim glow (or its rise, in the assemble style). `TERRANE_REVEAL_HOLD=on` brings the hold back.
fn reveal_hold() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_REVEAL_HOLD").as_deref() == Ok("on"))
}

/// The chunk of the next finer level in octant `o` of `p` (bit 0 x, bit 1 y, bit 2 z). `p.lod` must be above 0.
fn child(p: ChunkPos, o: u32) -> ChunkPos {
    ChunkPos::new(
        p.lod - 1,
        p.x * 2 + (o & 1) as i32,
        p.y * 2 + ((o >> 1) & 1) as i32,
        p.z * 2 + ((o >> 2) & 1) as i32,
    )
}
/// Seconds of pool time an empty page waits before `trim` gives its buffers back.
const TRIM_AFTER: f32 = 20.0;
pub const OPAQUE: usize = 0;
pub const LEAVES: usize = 1;

/// One record on the GPU: box min, first vertex, box max, vertex count, level of detail. 48 bytes, the WGSL
/// `Record` layout.
#[repr(C)]
#[derive(Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Record {
    pub min: [f32; 3],
    pub first: u32,
    pub max: [f32; 3],
    /// Vertex count. 0 means the slot is empty.
    pub count: u32,
    /// Level of detail. The culler passes it as the draw's instance, which the shaders read for the crossfade.
    pub lod: u32,
    /// Vertex counts drawn far from the eye and in the card band (leaf records; equal to `count` otherwise).
    pub far: u32,
    pub mid: u32,
    pub _pad: u32,
}

/// Where a chunk's vertices split, as the mesher reports them: `[0, solid)` opaque, `[solid, total)` leaves.
/// `shadow` is the part that casts shadows, `[0, shadow)`.
#[derive(Clone, Copy)]
pub struct Ranges {
    pub solid: u32,
    pub shadow: u32,
    pub total: u32,
    /// Leaf-range trim (mesh.rs `expand`): `[solid, far)` is drawn at any distance, `[far, mid)` (the cards) only
    /// within `CARD_RANGE` of the eye, `[mid, total)` (the inner planes) only within `INNER_RANGE`. See gpu_cull.wgsl.
    pub far: u32,
    pub mid: u32,
    /// The chunk's ground is somewhere it never snows (desert, steppe): settled snow skips its faces (`DRY_BIT`).
    pub dry: bool,
}

/// Free ranges of one page, sorted by start. First fit, with neighbours joined on free.
pub struct RangeAlloc {
    free: Vec<(u32, u32)>,
    capacity: u32,
}

impl RangeAlloc {
    pub fn new(capacity: u32) -> Self {
        Self {
            free: vec![(0, capacity)],
            capacity,
        }
    }

    /// Takes `len` consecutive units from the first free range that fits, or None.
    pub fn alloc(&mut self, len: u32) -> Option<u32> {
        let i = self.free.iter().position(|&(_, l)| l >= len)?;
        let (start, l) = self.free[i];
        if l == len {
            self.free.remove(i);
        } else {
            self.free[i] = (start + len, l - len);
        }
        Some(start)
    }

    /// Gives back a range taken by `alloc`, joining it to free neighbours.
    pub fn free(&mut self, start: u32, len: u32) {
        if len == 0 {
            return;
        }
        let i = self.free.partition_point(|&(s, _)| s < start);
        self.free.insert(i, (start, len));
        if i + 1 < self.free.len() && self.free[i].0 + self.free[i].1 == self.free[i + 1].0 {
            self.free[i].1 += self.free[i + 1].1;
            self.free.remove(i + 1);
        }
        if i > 0 && self.free[i - 1].0 + self.free[i - 1].1 == self.free[i].0 {
            self.free[i - 1].1 += self.free[i].1;
            self.free.remove(i);
        }
    }

    pub fn reset(&mut self) {
        self.free = vec![(0, self.capacity)];
    }

    /// True when the page holds no chunk at all (and has not been retired).
    pub fn is_empty(&self) -> bool {
        self.capacity > 0 && self.free == [(0, self.capacity)]
    }

    /// True for a page whose big buffers were given back (see `Pool::trim`).
    pub fn is_retired(&self) -> bool {
        self.capacity == 0
    }

    /// Takes the whole page out of use: nothing fits any more.
    fn retire(&mut self) {
        self.capacity = 0;
        self.free.clear();
    }

    /// Units taken by chunks (0 for a retired page).
    pub fn used(&self) -> u32 {
        self.capacity - self.free.iter().map(|&(_, l)| l).sum::<u32>()
    }

    /// Units not taken by any range.
    #[cfg(test)]
    pub fn free_total(&self) -> u32 {
        self.free.iter().map(|&(_, l)| l).sum()
    }
}

/// Record slots of one kind in one page. Released slots are reused before a new one is opened.
pub struct SlotAlloc {
    free: Vec<u32>,
    next: u32,
    capacity: u32,
}

impl SlotAlloc {
    pub fn new(capacity: u32) -> Self {
        Self {
            free: Vec::new(),
            next: 0,
            capacity,
        }
    }

    pub fn has_room(&self) -> bool {
        !self.free.is_empty() || self.next < self.capacity
    }

    pub fn alloc(&mut self) -> Option<u32> {
        if let Some(s) = self.free.pop() {
            return Some(s);
        }
        if self.next < self.capacity {
            self.next += 1;
            return Some(self.next - 1);
        }
        None
    }

    pub fn release(&mut self, slot: u32) {
        self.free.push(slot);
    }

    /// One past the highest slot ever handed out. Culling and drawing only look below this.
    pub fn high_water(&self) -> u32 {
        self.next
    }

    pub fn reset(&mut self) {
        self.free.clear();
        self.next = 0;
    }
}

/// Whether opaque chunks are drawn nearest first. Off unless `TERRANE_SORT_OPAQUE` is `1` or `on`. Off by default
/// because coplanar opaque faces then resolve by draw order, and the order changes as the camera moves, so those
/// pixels can flicker. Turn it on to A/B the gain (see `memory/decisions/2026/2026-12-04-nearest-first-opaque.md`).
pub fn sort_opaque() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        matches!(
            std::env::var("TERRANE_SORT_OPAQUE").as_deref(),
            Ok("1") | Ok("on")
        )
    })
}

/// The draw order of one kind within a page: `rank[s]` is the position of slot `s` in the draws, nearest
/// first when `sort`. `dist` holds the squared distance of each used slot (infinity for free ones). Slots at
/// or past `high` keep their own index. The result is a permutation of `0..PAGE_SLOTS`.
pub fn draw_rank(dist: &[f32], high: usize, sort: bool) -> Vec<u32> {
    let mut idx: Vec<u32> = (0..high as u32).collect();
    if sort {
        idx.sort_by(|&a, &b| dist[a as usize].total_cmp(&dist[b as usize]));
    }
    let mut rank: Vec<u32> = (0..PAGE_SLOTS).collect();
    for (r, &s) in idx.iter().enumerate() {
        rank[s as usize] = r as u32;
    }
    rank
}

/// The record order of a page with sorting off: `draw_rank` unsorted for each kind, one after the other. That is
/// `0..PAGE_SLOTS` twice, so `Page::new` writes it once and `write_order` skips it on unsorted frames.
pub fn identity_order() -> Vec<u32> {
    (0..2 * PAGE_SLOTS).map(|i| i % PAGE_SLOTS).collect()
}

/// One vertex buffer shared by many chunks, with the records the culler reads.
pub struct Page {
    pub vertices: wgpu::Buffer,
    /// Records for both kinds: opaque at `0..PAGE_SLOTS`, leaves at `PAGE_SLOTS..2 * PAGE_SLOTS`.
    pub records: wgpu::Buffer,
    /// DrawIndirect entries, same indexing as `records`, written by the culling pass. Entry `k * PAGE_SLOTS + r`
    /// is the `r`-th draw of kind `k` in the page, so the draw order is set by `order`.
    pub args: wgpu::Buffer,
    /// Per kind, the draw position of each slot (see `draw_rank`), read by the culling pass.
    pub order: wgpu::Buffer,
    /// Connected-ground fringe table: four u32 per 6 vertices (quad k of a chunk sits at vertex 6k of its span). Word
    /// 4k is the mask and U-axis spill word, 4k+1 its grass tint, 4k+2 the V-axis spill word, 4k+3 its grass tint
    /// (mesh.rs `expand`). Only written when `TERRANE_BLEND=1`; otherwise it is sixteen bytes and unused. Bound as group 2 for the chunk draws.
    pub fringe: wgpu::Buffer,
    pub fringe_bind: wgpu::BindGroup,
    ranges: RangeAlloc,
    slots: [SlotAlloc; 2],
    /// Pool clock time since which no chunk lived in this page (`Pool::trim`).
    empty_since: Option<f32>,
}

impl Page {
    fn new(
        device: &wgpu::Device,
        fringe_layout: &wgpu::BindGroupLayout,
        vertices: u32,
        blend: bool,
    ) -> Page {
        // Vertices come in whole quads (6 each), so a page's size and every chunk's span are multiples of 6.
        let vertices = vertices.div_ceil(6) * 6;
        let buffer = |label: &str, size: u64, usage: wgpu::BufferUsages| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage,
                mapped_at_creation: false,
            })
        };
        let records = 2 * PAGE_SLOTS as u64;
        let storage = wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_DST
            | if pool_dump_on() {
                wgpu::BufferUsages::COPY_SRC
            } else {
                wgpu::BufferUsages::empty()
            };
        let indirect = wgpu::BufferUsages::INDIRECT
            | wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_SRC;
        // The identity order, so an unsorted frame never has to write it (see `write_order`).
        let order = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("chunk draw order"),
            contents: bytemuck::cast_slice(&identity_order()),
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        });
        // Two words (mask and tint) per 6-vertex slot.
        let fringe_slots = if blend { vertices as u64 / 6 } else { 1 };
        let fringe = buffer(
            "chunk fringe",
            fringe_slots * 16,
            wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_DST
                | wgpu::BufferUsages::COPY_SRC,
        );
        let fringe_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("chunk fringe"),
            layout: fringe_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: fringe.as_entire_binding(),
            }],
        });
        Page {
            order,
            fringe,
            fringe_bind,
            vertices: buffer(
                "chunk pool",
                vertices as u64 * VERTEX_BYTES,
                wgpu::BufferUsages::VERTEX
                    | wgpu::BufferUsages::COPY_DST
                    | wgpu::BufferUsages::COPY_SRC,
            ),
            records: buffer("chunk records", records * RECORD_BYTES, storage),
            // The leaf half holds 5-word indexed draws when the leaf part is indexed (leaf_index.rs).
            args: buffer(
                "chunk args",
                PAGE_SLOTS as u64 * (16 + if crate::leaf_index::enabled() { 20 } else { 16 }),
                indirect,
            ),
            ranges: RangeAlloc::new(vertices),
            slots: [SlotAlloc::new(PAGE_SLOTS), SlotAlloc::new(PAGE_SLOTS)],
            empty_since: None,
        }
    }

    /// One past the highest record slot of `kind` in use.
    pub fn high_water(&self, kind: usize) -> u32 {
        self.slots[kind].high_water()
    }

    fn fits(&self, vertices: u32, opaque: bool, leaves: bool) -> bool {
        (!opaque || self.slots[OPAQUE].has_room())
            && (!leaves || self.slots[LEAVES].has_room())
            && self.ranges.free_total_hint() >= vertices
    }
}

impl RangeAlloc {
    /// Largest free range, used to skip pages that cannot take a chunk.
    fn free_total_hint(&self) -> u32 {
        self.free.iter().map(|&(_, l)| l).max().unwrap_or(0)
    }
}

/// The culler record of one part (`kind`) of a chunk placed at vertex `first` of its page, with `pad` vertices
/// skipped before an indexed leaf part. Shared by `insert` and the compaction step.
#[allow(clippy::too_many_arguments)]
fn make_record(
    pos: ChunkPos,
    ranges: &Ranges,
    indexed: bool,
    kind: usize,
    first: u32,
    pad: u32,
    hidden: bool,
    code: u32,
) -> Record {
    let (ox, oy, oz) = pos.origin();
    let size = (CS as i32 * pos.cell()) as f32;
    let min = [ox as f32, oy as f32, oz as f32];
    let max = [min[0] + size, min[1] + size, min[2] + size];
    // Indexed leaf parts start after the alignment pad and draw with the index bit. With the toggle on, a leaf part
    // the mesher could not compact is not culled on the GPU: `draw_plain_leaves` draws it.
    let leaf_ix = kind == LEAVES && crate::leaf_index::enabled();
    let (part_first, count) = if kind == OPAQUE {
        (first, ranges.solid)
    } else {
        let f = first + ranges.solid;
        (
            if leaf_ix && indexed { f + pad } else { f },
            ranges.total - ranges.solid,
        )
    };
    let count = if leaf_ix && !indexed { 0 } else { count };
    Record {
        min,
        first: part_first,
        max,
        count: if hidden { 0 } else { count },
        lod: code
            | if kind == LEAVES && indexed {
                INDEXED_BIT
            } else {
                0
            },
        far: if kind == LEAVES {
            ranges.far - ranges.solid
        } else {
            count
        },
        mid: if kind == LEAVES {
            ranges.mid - ranges.solid
        } else {
            count
        },
        _pad: 0,
    }
}

/// Seconds of pool time between compaction steps, chunks moved per step, and the used share below which a page
/// is emptied into the others.
const COMPACT_EVERY: f32 = 0.25;
const COMPACT_MOVES: usize = 96;
const COMPACT_BELOW: f64 = 0.75;
/// Compaction runs only while at least this share of the live pages is free space (below it, moving chunks gains little).
const COMPACT_SLACK: f64 = 0.2;

/// `TERRANE_SKIP_LOD=4,5`: levels the pool never shows (diagnostic, to bisect which level a stray slab belongs to).
fn skip_lod(lod: u8) -> bool {
    static SKIP: OnceLock<Vec<u8>> = OnceLock::new();
    SKIP.get_or_init(|| {
        std::env::var("TERRANE_SKIP_LOD")
            .map(|v| v.split(',').filter_map(|t| t.trim().parse().ok()).collect())
            .unwrap_or_default()
    })
    .contains(&lod)
}

fn compact_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_POOL_COMPACT").as_deref() != Ok("0"))
}

impl Pool {
    /// Once per frame. `TERRANE_POOL_COMPACT=0` turns it off. A page after the first that is under three quarters used is
    /// emptied into fuller pages, a few chunks at a time with GPU buffer copies, so that `trim` can give the page
    /// back. Fragmentation otherwise keeps every page half alive after a long flight (audit 12 Dec: 2.5 GB of pages
    /// for 0.3 to 0.6 GB of chunks). The picture does not change: a chunk keeps its vertices and its record values,
    /// only its place in the buffers moves. Chunks still revealing stay where they are.
    pub fn maintain(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        // Trim runs every frame, not only when a chunk arrives: after a flight ends or a seed switch nothing is inserted
        // for a while, and the emptied pages must still go back (long-play audit 13 Dec: 65 pages held at idle).
        self.trim(device);
        self.sync_codes(queue);
        if !compact_on() || self.clock - self.last_compact < COMPACT_EVERY {
            return;
        }
        self.last_compact = self.clock;
        let (cap, used): (u64, u64) = self
            .pages
            .iter()
            .filter(|p| !p.ranges.is_retired())
            .fold((0, 0), |(c, u), p| {
                (c + p.ranges.capacity as u64, u + p.ranges.used() as u64)
            });
        if cap == 0 || ((cap - used) as f64 / cap as f64) < COMPACT_SLACK {
            return;
        }
        // The sparse pages, emptiest first. A page whose chunks cannot move now (still revealing, or no free range
        // big enough elsewhere) is skipped for the next one, so one stuck page does not stall the rest.
        let share = |p: &Page| p.ranges.used() as f64 / p.ranges.capacity.max(1) as f64;
        let mut sparse: Vec<usize> = (1..self.pages.len())
            .filter(|&i| {
                let p = &self.pages[i];
                !p.ranges.is_retired() && !p.ranges.is_empty() && share(p) < COMPACT_BELOW
            })
            .collect();
        sparse.sort_by(|&a, &b| share(&self.pages[a]).total_cmp(&share(&self.pages[b])));
        for src in sparse.into_iter().take(4) {
            if self.compact_page(device, queue, src) > 0 {
                break;
            }
        }
    }

    /// Moves up to `COMPACT_MOVES` chunks out of page `src` into fuller pages. Returns how many moved.
    fn compact_page(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, src: usize) -> u64 {
        let src_used = self.pages[src].ranges.used();
        let movable: Vec<ChunkPos> = self
            .chunks
            .values()
            .filter(|e| e.page == src && e.released && !e.hidden && e.rise == 0 && e.glow == 0)
            .map(|e| e.pos)
            .take(COMPACT_MOVES)
            .collect();
        if movable.is_empty() {
            return 0;
        }
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("pool compact"),
        });
        let mut moved = 0u64;
        for pos in movable {
            let (span, opaque, leaves) = {
                let e = &self.chunks[&pos];
                (e.span, e.slots[OPAQUE].is_some(), e.slots[LEAVES].is_some())
            };
            // First page (lowest index) that is at least as full as the source and has room.
            let Some(dst) = (0..self.pages.len()).find(|&i| {
                i != src
                    && !self.pages[i].ranges.is_retired()
                    && self.pages[i].ranges.used() >= src_used
                    && self.pages[i].fits(span, opaque, leaves)
            }) else {
                continue;
            };
            let Some(first) = self.pages[dst].ranges.alloc(span) else {
                continue;
            };
            let e = self.chunks.get_mut(&pos).unwrap();
            let (old_first, old_pad) = (e.first, e.pad);
            let new_pad = if e.indexed {
                (first + e.ranges.solid).next_multiple_of(4) - (first + e.ranges.solid)
            } else {
                0
            };
            let (a, b) = if src < dst {
                let (l, r) = self.pages.split_at_mut(dst);
                (&mut l[src], &mut r[0])
            } else {
                let (l, r) = self.pages.split_at_mut(src);
                (&mut r[0], &mut l[dst])
            };
            // Vertices: a plain chunk in one copy, an indexed one as its opaque part and its leaf part.
            let vb = VERTEX_BYTES;
            if e.indexed {
                let solid = e.ranges.solid;
                if solid > 0 {
                    enc.copy_buffer_to_buffer(
                        &a.vertices,
                        old_first as u64 * vb,
                        &b.vertices,
                        first as u64 * vb,
                        solid as u64 * vb,
                    );
                }
                let len = span - solid - 2;
                enc.copy_buffer_to_buffer(
                    &a.vertices,
                    (old_first + solid + old_pad) as u64 * vb,
                    &b.vertices,
                    (first + solid + new_pad) as u64 * vb,
                    len as u64 * vb,
                );
            } else {
                enc.copy_buffer_to_buffer(
                    &a.vertices,
                    old_first as u64 * vb,
                    &b.vertices,
                    first as u64 * vb,
                    span as u64 * vb,
                );
            }
            if self.blend {
                enc.copy_buffer_to_buffer(
                    &a.fringe,
                    (old_first / 6) as u64 * 16,
                    &b.fringe,
                    (first / 6) as u64 * 16,
                    (span / 6) as u64 * 16,
                );
            }
            // Records: new slots on the new page, the old ones cleared.
            let mut slots = [None, None];
            for kind in [OPAQUE, LEAVES] {
                let Some(old) = e.slots[kind] else { continue };
                let slot = b.slots[kind].alloc().expect("room checked");
                slots[kind] = Some(slot);
                let rec = make_record(
                    pos,
                    &e.ranges,
                    e.indexed,
                    kind,
                    first,
                    new_pad,
                    false,
                    e.code(),
                );
                let index = kind as u64 * PAGE_SLOTS as u64 + slot as u64;
                queue.write_buffer(&b.records, index * RECORD_BYTES, bytemuck::bytes_of(&rec));
                a.slots[kind].release(old);
                let oi = kind as u64 * PAGE_SLOTS as u64 + old as u64;
                queue.write_buffer(
                    &a.records,
                    oi * RECORD_BYTES,
                    bytemuck::bytes_of(&Record::default()),
                );
            }
            e.coded.set(e.code());
            a.ranges.free(old_first, span);
            e.page = dst;
            e.first = first;
            e.pad = new_pad;
            e.slots = slots;
            moved += 1;
        }
        // The copies must reach the queue before any later write into the freed ranges.
        queue.submit([enc.finish()]);
        if moved > 0 {
            self.compacted += moved;
            log_mark(&format!(
                "pool compact: moved {moved} chunks out of page {src}"
            ));
        }
        moved
    }
}

/// Where a chunk lives in the pool.
pub struct Entry {
    pub pos: ChunkPos,
    pub page: usize,
    pub first: u32,
    /// Vertices taken from the page: `ranges.total` rounded up to whole quads.
    pub span: u32,
    /// The leaf part is stored four vertices a quad and drawn with the shared index buffer (leaf_index.rs).
    pub indexed: bool,
    /// The code last written to this chunk's records (`Pool::sync_codes` rewrites them if `code()` moved on).
    coded: std::cell::Cell<u32>,
    /// Vertices skipped between the opaque and the indexed leaf part (0 to 2), for 4-vertex alignment.
    pub pad: u32,
    pub ranges: Ranges,
    /// World positions of the chunk's lanterns (finest level only). The frame picks the nearest for the light.
    pub lamps: Vec<[f32; 4]>,
    /// Record slots of the opaque and leaf parts, when each part is not empty.
    slots: [Option<u32>; 2],
    /// When this chunk's reveal starts (see `reveal_delay`), the record counts of its opaque and leaf parts,
    /// whether it is still hidden, and how high it still sits (see `rise_at`).
    start: f32,
    counts: [u32; 2],
    pub hidden: bool,
    rise: u32,
    /// The rim glow of a chunk at the front (see `glow_at`), 0 once settled.
    glow: u32,
    /// True once the chunk has revealed. A revealed chunk never reveals again (see `Reveal`).
    released: bool,
    /// Seconds this chunk has been due to reveal but held back by the order (see `advance`).
    blocked: f32,
    /// Its coverage mask (`Pool::cover_mask`), carried in the instance code from `MASK_SHIFT` up.
    mask: u32,
    /// Some octant bit of `mask` is set only because its finer chunk lies outside the finer ring (`Pool::set_rings`
    /// looks at these again when the rings move).
    ruled: bool,
}

impl Entry {
    /// Its coverage mask (`Pool::cover_mask`), as last written.
    pub fn mask_bits(&self) -> u32 {
        self.mask
    }

    /// The instance code the shaders get for this chunk: level, rise, glow and coverage mask.
    fn code(&self) -> u32 {
        instance_code(self.pos.lod as u32, self.rise, self.glow)
            | (self.mask << MASK_SHIFT)
            | if self.ranges.dry { DRY_BIT } else { 0 }
    }
}

/// When a footprint's reveal started, and whether it has been released. Kept for the world's life, so a chunk that
/// is remeshed, changes level or loads again never plays its reveal twice.
#[derive(Clone, Copy)]
struct Reveal {
    start: f32,
    released: bool,
}

/// Seconds a chunk takes to settle into place after it arrives during a seed switch (see `begin_assembly`).
pub const ASSEMBLE_SECS: f32 = 0.9;
/// How far above its place a chunk starts, in blocks. The shader uses the same value (`ASSEMBLE_RISE` in shader.wgsl).
pub const ASSEMBLE_RISE: f32 = 24.0;

/// How high a chunk still sits, quantized to 0..=255, for a chunk `age` seconds old. 255 at arrival, 0 once settled.
pub fn rise_at(age: f32) -> u32 {
    let t = (age / ASSEMBLE_SECS).clamp(0.0, 1.0);
    let eased = 1.0 - (1.0 - t).powi(3);
    ((1.0 - eased) * 255.0).round() as u32
}

/// Seconds after a switch that a chunk at the far edge of `SPREAD_BLOCKS` starts to appear. Chunks nearer the
/// spawn start first, so the new world grows out from the middle whatever order the mesher sends them in.
pub const SPREAD_SECS: f32 = 3.0;
/// Horizontal distance from the spawn, in blocks, at which the spread reaches its full delay.
pub const SPREAD_BLOCKS: f32 = 160.0;

/// When a chunk `dist` blocks (horizontally) from the spawn starts to rise, in seconds after the switch.
pub fn reveal_delay(dist: f32) -> f32 {
    (dist / SPREAD_BLOCKS).clamp(0.0, 1.0) * SPREAD_SECS
}

/// The strict order: a chunk reveals only within this many blocks of the nearest chunk still waiting to reveal (or
/// still queued in the world thread). Chunks in one band of this width reveal together.
pub const GATE_RING_BLOCKS: f32 = 32.0;
/// Longest a due chunk waits on the order before it reveals anyway, so a stuck chunk cannot freeze the front.
pub const GATE_TIMEOUT_SECS: f32 = 0.3;

/// Seconds the glowing rim stays on a chunk after the front reaches it (see `glow_at`).
pub const FRONT_RIM_SECS: f32 = 0.45;
/// Longest a switch's reveal waits for the spawn ground before it goes on (a stuck load must not hide the world).
pub const FRONT_MAX_WAIT: f32 = 8.0;

/// The rim glow for a chunk `age` seconds after the front reached it, 0..=255: full at arrival, 0 once it has faded.
pub fn glow_at(age: f32) -> u32 {
    let t = (age / FRONT_RIM_SECS).clamp(0.0, 1.0);
    ((1.0 - t) * 255.0).round() as u32
}

/// Whether a reveal that comes due over ground already drawn is skipped (the default). `TERRANE_REPLAY_SKIP=off` plays
/// it, for an A/B against the old behaviour.
fn skip_replays() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_REPLAY_SKIP").as_deref() != Ok("off"))
}

/// Revealed footprints kept before far ones are forgotten, and how near to the player they must be to stay.
const MAX_REVEALS: usize = 20_000;
const REVEAL_KEEP_BLOCKS: f32 = 1500.0;

/// How many chunks down `Pool::chunk_gate` looks for the ground under a water-only chunk.
const WATER_GATE_DEPTH: i32 = 4;

/// Coarsest level `Pool::on_screen` looks for.
const MAX_LOD: u8 = 7;

/// The record's and the draw's instance for a chunk: its level of detail in the low four bits, its rise above
/// them in bits 4 to 11, and its rim glow in bits 12 to 19. The shader reads all three (see `vs_main`).
pub fn instance_code(lod: u32, rise: u32, glow: u32) -> u32 {
    lod | (rise << 4) | (glow << 12)
}

/// Every page, and the chunks on them.
#[derive(Default)]
pub struct Pool {
    /// Connected ground on: pages carry real fringe words and chunks write them (`TERRANE_BLEND=1`).
    blend: bool,
    /// The layout of a page's fringe bind group (group 2 of the chunk pipelines). Set by `configured`.
    fringe_layout: Option<wgpu::BindGroupLayout>,
    pub pages: Vec<Page>,
    /// Counts the times a page was given fresh buffers (`trim`, a retired page coming back). Bind groups made on the
    /// old buffers are stale after that, so the GPU culler remakes its own when this changes.
    page_epoch: u32,
    /// Stale code words `sync_codes` has rewritten.
    pub synced: usize,
    verify_prev: HashSet<(ChunkPos, usize, u32)>,
    verify_dropped: HashSet<(ChunkPos, usize, u32)>,
    /// The shared indices of the indexed leaf draw, and how many quads they cover.
    leaf_indices: Option<(wgpu::Buffer, u32)>,
    pub chunks: BTreeMap<ChunkPos, Entry>,
    /// Seconds this pool has run, from `advance`. Used to age the chunks that are assembling.
    clock: f32,
    /// Set when the reveals are off (`instant`, used for captures): chunks then appear at once.
    pub instant: bool,
    /// The latest reveal start given out. A new footprint never starts before it, so reveals run in arrival order.
    last_start: f32,
    /// Chunks still rising into place or glowing at the front. `advance` settles them.
    assembling: Vec<ChunkPos>,
    /// True for a world-space front (`begin_front`): chunks appear without rising, with a rim glow.
    front: bool,
    /// Seconds the switch has waited for the spawn ground (see `advance_held`).
    held: f32,
    /// The spawn, where the reveal starts. Set by `begin_assembly`.
    origin: [f32; 3],
    /// When each chunk footprint (by its block origin) starts to rise in this switch. Kept, so a chunk that is
    /// remeshed or swaps level of detail keeps its place and does not play again.
    reveals: HashMap<[i32; 3], Reveal>,
    /// Drawn chunks by the coarser cells around them (see `shown_index`), for `on_screen`.
    shown: crate::shown_index::ShownIndex,
    /// Reveals that came due over ground already drawn. Skipped unless `TERRANE_REPLAY_SKIP=off`; `expect replays`
    /// counts only the ones that played, so it must stay 0.
    pub replays: u32,
    /// Those skipped (informational).
    pub skipped: u32,
    /// Whether the reveal clock was held on the last `advance_held` (for the chunk log).
    holding: bool,
    /// True after a screen-ring switch: no chunk plays a reveal of its own.
    plain: bool,
    /// Distance in blocks from the player to the nearest chunk the world thread has not sent yet (set by
    /// `set_pending`). Infinite when none is waiting.
    pending: f32,
    /// The order the pages are drawn in, per kind: nearest chunk first for opaque when sorting, else page order.
    /// Set by `write_order`. Leaves keep page order: their holes make some draw orders differ by a few pixels.
    pub page_order: [Vec<usize>; 2],
    /// Pool clock of the last compaction step (see `maintain`).
    last_compact: f32,
    /// Chunks moved by compaction so far (informational, logged).
    pub compacted: u64,
    /// Chunks whose mesh arrived empty (all air, or water only) and have not been dropped. They draw nothing, but
    /// their ground is on screen: a coarser chunk over them must yield there (`cover_mask`).
    empty: HashSet<ChunkPos>,
    /// The ring footprints the shaders draw with (the last `Msg::Rings`), for `cover_mask`.
    rings: Vec<terrane_core::lod::Bounds>,
}

impl Pool {
    /// A pool whose pages bind the fringe table with `layout`. `blend` turns the table's writes on.
    pub fn configured(layout: wgpu::BindGroupLayout, blend: bool) -> Pool {
        let mut p = Pool::new();
        p.blend = blend;
        p.fringe_layout = Some(layout);
        p
    }

    /// An empty pool of the same kind, for a world that is loaded before it is shown: its chunks play no reveal.
    pub(crate) fn parked(&self, origin: [f32; 3]) -> Pool {
        let layout = self
            .fringe_layout
            .clone()
            .expect("Pool::configured sets the fringe layout");
        let mut p = Pool::configured(layout, self.blend);
        p.begin_plain(origin);
        p
    }

    /// Puts a parked pool on screen; the one that was there goes into `other`. The epoch moves past both, so the culler
    /// remakes its bind groups on the new pages.
    pub(crate) fn swap(&mut self, other: &mut Pool) {
        let epoch = self.page_epoch.max(other.page_epoch).wrapping_add(1);
        other.instant = self.instant;
        std::mem::swap(self, other);
        self.page_epoch = epoch;
    }

    pub fn new() -> Pool {
        Pool {
            blend: false,
            fringe_layout: None,
            front: true,
            pending: f32::INFINITY,
            ..Pool::default()
        }
    }

    /// The distance in blocks to the nearest chunk the world thread still has queued (infinite when none).
    pub fn nearest_queued(&self) -> f32 {
        self.pending
    }

    /// True when no chunk is still held back or rising and the world thread has none queued: every reveal is over.
    pub fn reveal_idle(&self) -> bool {
        self.assembling.is_empty() && self.pending.is_infinite()
    }

    /// What keeps `reveal_idle` false, for the scripted report: chunks still revealing, those hidden, the pending distance.
    pub fn reveal_state(&self) -> String {
        let hidden = self.chunks.values().filter(|e| e.hidden).count();
        let first: Vec<String> = self
            .chunks
            .values()
            .filter(|e| e.hidden)
            .take(3)
            .map(|e| {
                format!(
                    "{:?} start {:.2} blocked {:.2} released {}",
                    e.pos, e.start, e.blocked, e.released
                )
            })
            .collect();
        format!(
            "{} assembling, {} hidden, nearest queued {:.0} blocks, clock {:.2}, front {} [{}]",
            self.assembling.len(),
            hidden,
            self.pending,
            self.clock,
            self.front,
            first.join("; ")
        )
    }

    /// The distance to the nearest chunk still queued in the world thread (see `Msg::Pending`).
    pub fn set_pending(&mut self, blocks: f32) {
        self.pending = blocks;
    }

    /// Horizontal distance in blocks from the origin to the centre of a chunk's footprint.
    fn distance(&self, pos: ChunkPos) -> f32 {
        let (ox, _, oz) = pos.origin();
        let half = (CS as i32 * pos.cell()) as f32 * 0.5;
        (ox as f32 + half - self.origin[0]).hypot(oz as f32 + half - self.origin[2])
    }

    /// Every chunk's first reveal is timed from the player: a chunk appears once the front reaches it, with a rim
    /// glow. The timing is set when a footprint first arrives, and kept for the world's life, so a chunk that is
    /// remeshed, changes level, unloads and loads again never plays its reveal twice. Call each frame with the
    /// player's position.
    pub fn set_origin(&mut self, at: [f32; 3]) {
        self.origin = at;
    }

    /// A seed switch: forgets the old world's reveal times, and reveals the new chunks from `origin` in the rising
    /// style (`Assemble`). Call when a new world starts, with the spawn point.
    pub fn begin_assembly(&mut self, origin: [f32; 3]) {
        self.begin_reveals(origin, false);
    }

    /// A seed switch in the world-space front style (`Front`, the default). See `begin_assembly`.
    pub fn begin_front(&mut self, origin: [f32; 3]) {
        self.begin_reveals(origin, true);
    }

    /// A seed switch with no world-space reveal (the screen ring does the show): chunks appear as they arrive.
    pub fn begin_plain(&mut self, origin: [f32; 3]) {
        self.begin_reveals(origin, true);
        self.plain = true;
    }

    fn begin_reveals(&mut self, origin: [f32; 3], front: bool) {
        self.plain = false;
        self.assembling.clear();
        self.pending = f32::INFINITY;
        self.origin = origin;
        self.reveals.clear();
        self.last_start = self.clock;
        self.front = front;
        self.held = 0.0;
    }

    /// `advance`, but the clock holds still while `held` (the spawn is still loading), up to `FRONT_MAX_WAIT`
    /// seconds in all. Then the reveal goes on whether or not the spawn has arrived.
    pub fn advance_held(&mut self, queue: &wgpu::Queue, dt: f32, held: bool) {
        let holding = held && self.held < FRONT_MAX_WAIT;
        if holding != self.holding {
            self.holding = holding;
            log_mark(&format!(
                "reveal clock {} (waited {:.2}s, {} assembling)",
                if holding { "held" } else { "running" },
                self.held,
                self.assembling.len()
            ));
        }
        let dt = if holding {
            self.held += dt;
            0.0
        } else {
            dt
        };
        self.advance(queue, dt);
    }

    /// Moves the pool's clock on by `dt` and settles the chunks that have finished rising. Only the records of
    /// chunks that move are written.
    pub fn advance(&mut self, queue: &wgpu::Queue, dt: f32) {
        self.clock += dt;
        if self.assembling.is_empty() {
            return;
        }
        let now = self.clock;
        // The order: a due chunk reveals only if it is within `GATE_RING_BLOCKS` of the nearest blocker. Blockers are
        // the due chunks still held (that have not waited out the timeout) and the nearest chunk still queued.
        let mut frontier = self.pending;
        for pos in &self.assembling {
            if let Some(e) = self.chunks.get(pos) {
                if !e.released && now >= e.start && e.blocked < GATE_TIMEOUT_SECS {
                    frontier = frontier.min(self.distance(e.pos));
                }
            }
        }
        let mut done = Vec::new();
        let mut shown_now = Vec::new();
        for pos in self.assembling.iter().copied() {
            let dist = self.distance(pos);
            // A chunk that reveals over ground another chunk already draws is a replay.
            let over_seen = self
                .chunks
                .get(&pos)
                .is_some_and(|e| !e.released && now >= e.start)
                && self.on_screen(pos);
            let Some(e) = self.chunks.get_mut(&pos) else {
                done.push(pos);
                continue;
            };
            if !e.released && now >= e.start {
                if dist <= frontier + GATE_RING_BLOCKS || e.blocked >= GATE_TIMEOUT_SECS {
                    let forced = e.blocked >= GATE_TIMEOUT_SECS;
                    log_release(now, pos, dist, frontier, forced);
                    // Ground another chunk already draws (a finer or coarser level of the crossfade band, or a
                    // neighbour that came first): this chunk takes its place without a second reveal.
                    let skip = over_seen && skip_replays();
                    if over_seen {
                        if skip {
                            self.skipped += 1;
                        } else {
                            self.replays += 1;
                        }
                        log_mark(&format!(
                            "REPLAY {},{},{} lod={} {}",
                            pos.x,
                            pos.y,
                            pos.z,
                            pos.lod,
                            if skip { "skipped" } else { "played" }
                        ));
                    }
                    e.released = true;
                    e.start = if skip { now - 100.0 } else { now };
                    let (ox, oy, oz) = pos.origin();
                    self.reveals.insert(
                        [ox, oy, oz],
                        Reveal {
                            start: now,
                            released: true,
                        },
                    );
                } else {
                    e.blocked += dt;
                }
            }
            let hidden = !e.released;
            if e.hidden && !hidden {
                shown_now.push(pos);
            }
            let age = now - e.start;
            let (rise, glow) = if hidden {
                (255, 0)
            } else if self.front {
                (0, glow_at(age))
            } else {
                (rise_at(age), 0)
            };
            if rise != e.rise || hidden != e.hidden || glow != e.glow {
                e.rise = rise;
                e.glow = glow;
                e.hidden = hidden;
                let p = &self.pages[e.page];
                for (kind, slot) in e.slots.iter().enumerate() {
                    let Some(slot) = *slot else { continue };
                    let index = kind as u64 * PAGE_SLOTS as u64 + slot as u64;
                    let base = index * RECORD_BYTES;
                    // The record's count (offset 28): zero hides the part from the culler. Its level-of-detail word
                    // (offset 32) carries the rise and the glow.
                    let count = if hidden { 0 } else { e.counts[kind] };
                    queue.write_buffer(&p.records, base + 28, &count.to_le_bytes());
                    e.coded.set(e.code());
                    let code = e.code()
                        | if kind == LEAVES && e.indexed {
                            INDEXED_BIT
                        } else {
                            0
                        };
                    queue.write_buffer(&p.records, base + 32, &code.to_le_bytes());
                }
            }
            if !hidden && rise == 0 && glow == 0 {
                done.push(pos);
            }
        }
        for pos in shown_now {
            self.shown.add(pos);
            self.refresh_masks(queue, pos);
        }
        self.assembling.retain(|p| !done.contains(p));
    }

    /// The instance code (see `instance_code`) to draw a chunk's water or glass with, or `None` while that chunk is
    /// still hidden. Water and glass are drawn outside the pool, so they must follow the ground's reveal: without
    /// this a hidden chunk's sea sheet shows over missing seabed, and it does not rise with the terrain.
    ///
    /// A chunk with solid faces uses its own entry. A chunk with none (open water or glass only) follows the chunk
    /// below it in the same column, which holds the seabed or floor, and shows at once when ground over it is already
    /// on screen (a level swap). With nothing below it in the pool it shows: there is no ground to wait for.
    pub fn chunk_gate(&self, pos: ChunkPos) -> Option<u32> {
        let mask = self.cover_mask(pos) << MASK_SHIFT;
        let code =
            |e: &Entry| (!e.hidden).then(|| instance_code(pos.lod as u32, e.rise, e.glow) | mask);
        if let Some(e) = self.chunks.get(&pos) {
            return code(e);
        }
        if self.instant || self.plain || self.on_screen(pos) {
            return Some(instance_code(pos.lod as u32, 0, 0) | mask);
        }
        for dy in 1..=WATER_GATE_DEPTH {
            if let Some(e) = self
                .chunks
                .get(&ChunkPos::new(pos.lod, pos.x, pos.y - dy, pos.z))
            {
                return code(e);
            }
        }
        Some(instance_code(pos.lod as u32, 0, 0) | mask)
    }

    /// Whether `p`'s ground is on screen: drawn and not held hidden, or arrived empty. A chunk above the world's top
    /// counts as drawn, since nothing will ever stand there.
    fn drawn(&self, p: ChunkPos) -> bool {
        let size = CS as i32 * p.cell();
        if p.y * size >= terrane_core::BUILD_TOP_Y || (p.y + 1) * size <= terrane_core::BUILD_MIN_Y
        {
            return true;
        }
        self.empty.contains(&p) || self.chunks.get(&p).is_some_and(|e| !e.hidden)
    }

    /// A chunk's coverage mask. Bits 0 to 7, one per octant (bit 0 x, bit 1 y, bit 2 z): the finer level draws that
    /// eighth of it, as the finer chunk there or, one level further down, all eight of that chunk's own children.
    /// Bit 8 (`PARENT_BIT`): the coarser chunk over it is drawn.
    ///
    /// The shaders read it with the ring bounds (`terrane_core::lod::keep_masked`): a coarse chunk yields to the finer
    /// ring only where the finer chunks are really on screen, and a fine chunk fades out across the band only where
    /// the coarse chunk behind it is. So whatever has or has not arrived, the ground is drawn by someone, and the ring
    /// bounds can follow the camera at once instead of waiting for whole levels to load (the old staging held the
    /// finest detail back for seconds in a fast flight). With every chunk loaded the mask is `MASK_ALL` where it
    /// matters, so the picture is the crossfade as before.
    pub fn cover_mask(&self, pos: ChunkPos) -> u32 {
        self.cover_mask_ruled(pos).0
    }

    /// `cover_mask`, and whether some octant bit is set only because its finer chunk lies outside the finer ring.
    /// Such an octant is never inside the finer ring, so the bit cannot make the chunk yield there; it matters for the
    /// geometry a chunk draws past its own footprint (a coarse tree's leaf tufts reach up into the chunk above), which
    /// would otherwise read the bit of an octant below the finer ring and stay drawn over the finer ring's own trees.
    fn cover_mask_ruled(&self, pos: ChunkPos) -> (u32, bool) {
        if !cover_on() {
            return (MASK_ALL, false);
        }
        let mut m = 0;
        let mut ruled = false;
        if pos.lod > 0 {
            for o in 0..8 {
                let c = child(pos, o);
                let covered =
                    self.drawn(c) || (c.lod > 0 && (0..8).all(|o2| self.drawn(child(c, o2))));
                if covered {
                    m |= 1 << o;
                } else if self.outside_finer(c) {
                    m |= 1 << o;
                    ruled = true;
                }
            }
        }
        if pos.lod < MAX_LOD
            && self.drawn(ChunkPos::new(
                pos.lod + 1,
                pos.x >> 1,
                pos.y >> 1,
                pos.z >> 1,
            ))
        {
            m |= PARENT_BIT;
        }
        (m, ruled)
    }

    /// `TERRANE_POOL_DUMP=1`: every chunk whose box lies within `reach` blocks of `eye`, per level: how many, and for
    /// levels above 0 the first few with their coverage mask, rise and whether they are hidden. Shows which levels the
    /// pool really holds around the player (a coarse level that stays here is a selection fault, not a draw fault).
    pub fn dump_near(&self, eye: [f32; 3], reach: f32, max: usize) -> String {
        let mut per: [usize; 8] = [0; 8];
        let mut lines = Vec::new();
        for e in self.chunks.values() {
            let size = (CS as i32 * e.pos.cell()) as f32;
            let o = e.pos.origin();
            let o = [o.0 as f32, o.1 as f32, o.2 as f32];
            let mut d2 = 0.0f32;
            for a in 0..3 {
                let g = (o[a] - eye[a]).max(eye[a] - (o[a] + size)).max(0.0);
                d2 += g * g;
            }
            if d2.sqrt() > reach {
                continue;
            }
            per[(e.pos.lod as usize).min(7)] += 1;
            if e.pos.lod >= 1 {
                lines.push((
                    e.pos.lod,
                    format!(
                        "   L{} {},{},{} mask {:#04x} hidden {} rise {} verts {}",
                        e.pos.lod,
                        e.pos.x,
                        e.pos.y,
                        e.pos.z,
                        e.mask & 0xFF,
                        e.hidden,
                        e.rise,
                        e.ranges.total
                    ),
                ));
            }
        }
        let mut out = format!(
            "pool near {} blocks of {:.0},{:.0},{:.0}: chunks per level {:?}",
            reach, eye[0], eye[1], eye[2], per
        );
        lines.sort_by(|a, b| b.0.cmp(&a.0));
        for (_, l) in lines.into_iter().take(max) {
            out.push('\n');
            out.push_str(&l);
        }
        out
    }

    /// A diagnostic for coarse ground that stays drawn next to the camera (`TERRANE_POOL_DUMP=1`, see `app/frame.rs`):
    /// every coarse chunk within `reach` blocks of `eye` whose coverage mask leaves an octant undrawn by the finer
    /// level, with what each such octant's finer chunk is in the pool: absent, empty, hidden, or drawn. A coarse chunk
    /// that stays on screen over finer ground shows up here with the reason. Up to `max` chunks.
    pub fn dump_uncovered(&self, eye: [f32; 3], reach: f32, max: usize) -> String {
        let mut lines = Vec::new();
        let mut total = 0;
        let state = |c: ChunkPos| -> &'static str {
            if self.empty.contains(&c) {
                "empty"
            } else if let Some(e) = self.chunks.get(&c) {
                if e.hidden {
                    "HIDDEN"
                } else {
                    "drawn"
                }
            } else if c.lod > 0 && (0..8).all(|o| self.drawn(child(c, o))) {
                "drawn-by-children"
            } else if self.outside_finer(c) {
                "outside-ring"
            } else {
                "ABSENT"
            }
        };
        for e in self.chunks.values().filter(|e| e.pos.lod > 0) {
            let size = (CS as i32 * e.pos.cell()) as f32;
            // Distance from the eye to the chunk's box, not its middle: a level 4 or 5 chunk is hundreds of blocks
            // wide, and its middle is far from a player standing on it.
            let lo = [
                e.pos.x as f32 * size,
                e.pos.y as f32 * size,
                e.pos.z as f32 * size,
            ];
            let mut d2 = 0.0f32;
            for a in 0..3 {
                let g = (lo[a] - eye[a]).max(eye[a] - (lo[a] + size)).max(0.0);
                d2 += g * g;
            }
            if d2.sqrt() > reach {
                continue;
            }
            let (m, _) = self.cover_mask_ruled(e.pos);
            if m & 0xFF == 0xFF {
                continue;
            }
            total += 1;
            if lines.len() < max {
                let kids: Vec<String> = (0..8u32)
                    .filter(|o| m & (1 << o) == 0)
                    .map(|o| {
                        let c = child(e.pos, o);
                        format!("o{o}:{}[{},{},{}]={}", c.lod, c.x, c.y, c.z, state(c))
                    })
                    .collect();
                lines.push(format!(
                    "  L{}[{},{},{}] mask {:03x} hidden {} {}",
                    e.pos.lod,
                    e.pos.x,
                    e.pos.y,
                    e.pos.z,
                    m,
                    e.hidden,
                    kids.join(" ")
                ));
            }
        }
        format!(
            "pool dump: {total} coarse chunks within {reach:.0} blocks of {:.0},{:.0},{:.0} leave an octant to the finer level undrawn; rings {}\n{}",
            eye[0],
            eye[1],
            eye[2],
            self.rings.len(),
            lines.join("\n")
        )
    }

    /// A consistency check of the page buffers (`TERRANE_POOL_DUMP=1`): no two chunks may share vertices of a page,
    /// and an indexed leaf part must start on a multiple of four. Returns a line per fault (at most `max`) and the
    /// counts, so a stretched-triangle picture can be told from a draw-order or a coverage fault.
    pub fn check_pages(&self, max: usize) -> String {
        let mut by_page: HashMap<usize, Vec<(u32, u32, ChunkPos)>> = HashMap::new();
        let mut faults = Vec::new();
        for e in self.chunks.values() {
            by_page
                .entry(e.page)
                .or_default()
                .push((e.first, e.span, e.pos));
            if e.indexed {
                let at = e.first + e.ranges.solid + e.pad;
                if at % 4 != 0 && faults.len() < max {
                    faults.push(format!(
                        "  misaligned leaf part: {:?} first {} solid {} pad {} (starts at {})",
                        e.pos, e.first, e.ranges.solid, e.pad, at
                    ));
                }
            }
        }
        let mut overlaps = 0;
        for (page, v) in by_page.iter_mut() {
            v.sort_unstable();
            for w in v.windows(2) {
                if w[0].0 + w[0].1 > w[1].0 {
                    overlaps += 1;
                    if faults.len() < max {
                        faults.push(format!(
                            "  overlap in page {page}: {:?} [{}, {}) and {:?} [{}, {})",
                            w[0].2,
                            w[0].0,
                            w[0].0 + w[0].1,
                            w[1].2,
                            w[1].0,
                            w[1].0 + w[1].1
                        ));
                    }
                }
            }
        }
        format!(
            "pool check: {} chunks on {} pages, {overlaps} overlapping ranges, {} faults listed\n{}",
            self.chunks.len(),
            by_page.len(),
            faults.len(),
            faults.join("\n")
        )
    }

    /// Whether the chunk `c` lies outside the ring of its own level (no rings yet: false).
    fn outside_finer(&self, c: ChunkPos) -> bool {
        let Some(b) = self.rings.get(c.lod as usize) else {
            return false;
        };
        let size = (CS as i32 * c.cell()) as f32;
        let mid = [
            (c.x as f32 + 0.5) * size,
            (c.y as f32 + 0.5) * size,
            (c.z as f32 + 0.5) * size,
        ];
        !(0..3).all(|a| mid[a] >= b.lo[a] && mid[a] < b.hi[a])
    }

    /// Takes the ring footprints the shaders now draw with (`Msg::Rings`) and rewrites the coverage masks that depend
    /// on them: the coarse chunks with an octant not drawn by the finer level. Settled, that is the chunks along each
    /// ring's edge, not the whole view.
    pub fn set_rings(&mut self, queue: &wgpu::Queue, rings: &[terrane_core::lod::Bounds]) {
        if self.rings.as_slice() == rings {
            return;
        }
        self.rings = rings.to_vec();
        if !cover_on() {
            return;
        }
        let due: Vec<ChunkPos> = self
            .chunks
            .values()
            .filter(|e| e.pos.lod > 0 && (e.ruled || e.mask & 0xFF != 0xFF))
            .map(|e| e.pos)
            .collect();
        for q in due {
            let (m, ruled) = self.cover_mask_ruled(q);
            let Some(e) = self.chunks.get_mut(&q) else {
                continue;
            };
            e.ruled = ruled;
            if e.mask != m {
                e.mask = m;
                let e = &self.chunks[&q];
                self.write_code(queue, e);
            }
        }
    }

    /// Writes a chunk's instance code (level, rise, glow, mask) into its records.
    fn write_code(&self, queue: &wgpu::Queue, e: &Entry) {
        let p = &self.pages[e.page];
        let code = e.code();
        e.coded.set(code);
        for (kind, slot) in e.slots.iter().enumerate() {
            let Some(slot) = *slot else { continue };
            let index = kind as u64 * PAGE_SLOTS as u64 + slot as u64;
            let word = code
                | if kind == LEAVES && e.indexed {
                    INDEXED_BIT
                } else {
                    0
                };
            queue.write_buffer(&p.records, index * RECORD_BYTES + 32, &word.to_le_bytes());
        }
    }

    /// `pos` came on screen or left it: the masks that read it (its parent's and grandparent's octants, its children's
    /// parent bit) are worked out again, and rewritten where they changed.
    fn refresh_masks(&mut self, queue: &wgpu::Queue, pos: ChunkPos) {
        if !cover_on() {
            return;
        }
        let mut near: Vec<ChunkPos> = Vec::with_capacity(10);
        if pos.lod < MAX_LOD {
            near.push(ChunkPos::new(
                pos.lod + 1,
                pos.x >> 1,
                pos.y >> 1,
                pos.z >> 1,
            ));
        }
        if pos.lod + 1 < MAX_LOD {
            near.push(ChunkPos::new(
                pos.lod + 2,
                pos.x >> 2,
                pos.y >> 2,
                pos.z >> 2,
            ));
        }
        if pos.lod > 0 {
            near.extend((0..8).map(|o| child(pos, o)));
        }
        for q in near {
            if !self.chunks.contains_key(&q) {
                continue;
            }
            let (m, ruled) = self.cover_mask_ruled(q);
            let Some(e) = self.chunks.get_mut(&q) else {
                continue;
            };
            e.ruled = ruled;
            if e.mask != m {
                e.mask = m;
                let e = &self.chunks[&q];
                self.write_code(queue, e);
            }
        }
    }

    /// True when ground that `pos` covers is already drawn by a revealed chunk of any level: the chunk itself (a
    /// remesh), a coarser chunk that contains it, or finer chunks inside it. Such a chunk only swaps what is on
    /// screen (a level change, a remesh), so it shows at once and never plays a reveal.
    fn on_screen(&self, pos: ChunkPos) -> bool {
        let shown = |p: ChunkPos| self.chunks.get(&p).is_some_and(|e| e.released && !e.hidden);
        if shown(pos) {
            return true;
        }
        for lod in pos.lod + 1..=MAX_LOD {
            let sh = (lod - pos.lod) as u32;
            if shown(ChunkPos::new(lod, pos.x >> sh, pos.y >> sh, pos.z >> sh)) {
                return true;
            }
        }
        if self.shown.finer_inside(pos) {
            return true;
        }
        false
    }

    /// Puts a chunk's vertices into the pool, replacing any copy already there. `vertices` holds
    /// `ranges.total` vertices of `VERTEX_BYTES` each.
    pub fn insert(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        pos: ChunkPos,
        vertices: &[u8],
        ranges: Ranges,
        lamps: Vec<[f32; 4]>,
        fringe: &[u32],
    ) {
        if skip_lod(pos.lod) {
            // `TERRANE_SKIP_LOD=4,5`: diagnostic, these levels are never shown (to find which level a stray slab is).
            self.remove_quiet(queue, pos);
            return;
        }
        if self.reveals.len() > MAX_REVEALS {
            // Footprints far from the player are forgotten: their chunks are long gone, and one that comes back
            // that far away is new ground again.
            let o = self.origin;
            self.reveals.retain(|k, r| {
                !r.released || (k[0] as f32 - o[0]).hypot(k[2] as f32 - o[2]) < REVEAL_KEEP_BLOCKS
            });
        }
        if self.chunks.is_empty() {
            self.shown.clear();
        }
        if pool_dump_on() {
            log_stretched(pos, vertices);
        }
        let seen = self.on_screen(pos);
        self.remove_quiet(queue, pos);
        self.trim(device);
        if ranges.total == 0 {
            // Nothing to draw, but its ground is on screen: the masks around it change as for a drawn chunk.
            self.empty.insert(pos);
            self.refresh_masks(queue, pos);
            return;
        }
        let opaque = ranges.solid > 0;
        let leaves = ranges.total > ranges.solid;
        // The vertices the chunk really holds: fewer than `ranges.total` when its leaf part is stored four a quad
        // (leaf_index.rs). Ranges stay counted in the six-vertex stream, which is the index count of the leaf draw.
        let held = (vertices.len() as u64 / VERTEX_BYTES) as u32;
        let indexed = leaves && held < ranges.total;
        if indexed {
            self.ensure_leaf_indices(device, (ranges.total - ranges.solid) / 6);
        }
        // An indexed leaf part starts on a multiple of 4 vertices (up to 2 are skipped), so the shader's quad number
        // `vertex_index / 4` is the same for the four corners of a card.
        let span = (held + if indexed { 2 } else { 0 }).div_ceil(6) * 6;
        let (page, first) = self.place(device, span, opaque, leaves);
        let pad = if indexed {
            (first + ranges.solid).next_multiple_of(4) - (first + ranges.solid)
        } else {
            0
        };
        let (ox, oy, oz) = pos.origin();
        let footprint = [ox, oy, oz];
        let (start, rise, hidden, glow, released) = if seen && !self.instant {
            // Ground already on screen: no reveal, and the footprint counts as revealed for the world's life.
            self.reveals.insert(
                footprint,
                Reveal {
                    start: self.clock,
                    released: true,
                },
            );
            log_mark(&format!(
                "shown at once (ground on screen) {},{},{} lod={}",
                pos.x, pos.y, pos.z, pos.lod
            ));
            (self.clock, 0, false, 0, true)
        } else if !self.instant && !self.plain && !reveal_hold() {
            // New ground shows the frame it arrives, with the rim glow (front) or the rise (assemble), and counts as
            // revealed for the world's life.
            self.reveals.insert(
                footprint,
                Reveal {
                    start: self.clock,
                    released: true,
                },
            );
            if self.front {
                (self.clock, 0, false, 255, true)
            } else {
                (self.clock, 255, false, 0, true)
            }
        } else if !self.instant && !self.plain {
            let now = self.clock;
            let reveal = match self.reveals.get(&footprint) {
                Some(r) => *r,
                None => {
                    let s = self.last_start.max(now + reveal_delay(self.distance(pos)));
                    self.last_start = s;
                    let r = Reveal {
                        start: s,
                        released: false,
                    };
                    self.reveals.insert(footprint, r);
                    r
                }
            };
            if !reveal.released {
                // Waits here until `advance` releases it, in order.
                (reveal.start, 255, true, 0, false)
            } else {
                // Already revealed once: it shows settled, and never plays again.
                (reveal.start, 0, false, 0, true)
            }
        } else {
            (0.0, 0, false, 0, true)
        };
        log_insert(self.clock, !self.instant, pos, start, rise, hidden);
        let counts = [ranges.solid, ranges.total - ranges.solid];
        let (mask, ruled) = self.cover_mask_ruled(pos);
        let code = instance_code(pos.lod as u32, rise, glow)
            | (mask << MASK_SHIFT)
            | if ranges.dry { DRY_BIT } else { 0 };
        let p = &mut self.pages[page];
        if indexed {
            let split = (ranges.solid as u64 * VERTEX_BYTES) as usize;
            queue.write_buffer(&p.vertices, first as u64 * VERTEX_BYTES, &vertices[..split]);
            queue.write_buffer(
                &p.vertices,
                (first + ranges.solid + pad) as u64 * VERTEX_BYTES,
                &vertices[split..],
            );
        } else {
            queue.write_buffer(&p.vertices, first as u64 * VERTEX_BYTES, vertices);
        }
        if self.blend && !fringe.is_empty() {
            queue.write_buffer(
                &p.fringe,
                (first / 6) as u64 * 16,
                bytemuck::cast_slice(fringe),
            );
        }
        let mut slots = [None, None];
        for (kind, used) in [(OPAQUE, opaque), (LEAVES, leaves)] {
            if !used {
                continue;
            }
            let slot = p.slots[kind].alloc().expect("room checked");
            slots[kind] = Some(slot);
            let record = make_record(pos, &ranges, indexed, kind, first, pad, hidden, code);
            let index = kind as u64 * PAGE_SLOTS as u64 + slot as u64;
            queue.write_buffer(
                &p.records,
                index * RECORD_BYTES,
                bytemuck::bytes_of(&record),
            );
        }
        if !self.instant && (!released || rise > 0 || glow > 0) {
            self.assembling.push(pos);
        }
        if released && !hidden {
            self.shown.add(pos);
        }
        self.chunks.insert(
            pos,
            Entry {
                pos,
                page,
                first,
                span,
                indexed,
                coded: std::cell::Cell::new(code),
                pad,
                ranges,
                lamps,
                slots,
                start,
                counts,
                hidden,
                rise,
                glow,
                released,
                blocked: 0.0,
                mask,
                ruled,
            },
        );
        self.refresh_masks(queue, pos);
    }

    /// Takes a chunk off the pool. Its records are zeroed, so the culler never draws the freed range.
    /// `TERRANE_POOL_TRIM=0` turns it off (on by default since the long-play audit of 12 Dec): a page other than the first that has held no chunk for `TRIM_AFTER`
    /// seconds of pool time gives its vertex and fringe buffers back (about 38 MB), so memory follows the view
    /// after a flight. The page stays in the list as a tiny retired page, and the next page the pool needs reuses it.
    fn trim(&mut self, device: &wgpu::Device) {
        static ON: OnceLock<bool> = OnceLock::new();
        if !*ON.get_or_init(|| std::env::var("TERRANE_POOL_TRIM").as_deref() != Ok("0")) {
            return;
        }
        let Some(layout) = self.fringe_layout.as_ref() else {
            return;
        };
        let clock = self.clock;
        for p in self.pages.iter_mut().skip(1) {
            if !p.ranges.is_empty() {
                p.empty_since = None;
                continue;
            }
            let since = *p.empty_since.get_or_insert(clock);
            if clock - since >= TRIM_AFTER {
                *p = Page::new(device, layout, 6, self.blend);
                self.page_epoch = self.page_epoch.wrapping_add(1);
                p.ranges.retire();
            }
        }
    }

    /// Makes sure the shared leaf index buffer covers `quads` quads (it only grows).
    fn ensure_leaf_indices(&mut self, device: &wgpu::Device, quads: u32) {
        if self.leaf_indices.as_ref().is_some_and(|(_, n)| *n >= quads) {
            return;
        }
        let quads = quads.max(4096).next_power_of_two();
        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("leaf quad indices"),
            contents: bytemuck::cast_slice(&crate::leaf_index::pattern(quads)),
            usage: wgpu::BufferUsages::INDEX,
        });
        self.leaf_indices = Some((buffer, quads));
    }

    pub fn remove(&mut self, queue: &wgpu::Queue, pos: ChunkPos) {
        let had = self.empty.contains(&pos) || self.chunks.contains_key(&pos);
        self.remove_quiet(queue, pos);
        if had {
            self.refresh_masks(queue, pos);
        }
    }

    /// `remove` without the mask update around it (`insert` replaces the chunk and updates them after).
    fn remove_quiet(&mut self, queue: &wgpu::Queue, pos: ChunkPos) {
        self.empty.remove(&pos);
        let Some(e) = self.chunks.remove(&pos) else {
            return;
        };
        if e.released && !e.hidden {
            self.shown.remove(pos);
        }
        let p = &mut self.pages[e.page];
        p.ranges.free(e.first, e.span);
        for (kind, slot) in e.slots.iter().enumerate() {
            let Some(slot) = *slot else { continue };
            p.slots[kind].release(slot);
            let index = kind as u64 * PAGE_SLOTS as u64 + slot as u64;
            queue.write_buffer(
                &p.records,
                index * RECORD_BYTES,
                bytemuck::bytes_of(&Record::default()),
            );
        }
    }

    /// Forgets every chunk. Records are left as they are: slots above the high-water marks are never read.
    /// `TERRANE_POOL_DUMP=1`: reads every page's records and draw arguments back from the GPU and compares them with
    /// what each chunk should have (`make_record`), and the culler's draw arguments with the records. Blocks the frame
    /// for a moment; for diagnosis only. Returns the counts and up to `max` faults.
    pub fn verify_records(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frustum: &Frustum,
        max: usize,
    ) -> String {
        let slots = PAGE_SLOTS as u64;
        let mut faults: Vec<String> = Vec::new();
        let (mut bad_rec, mut bad_args, mut checked, mut persistent) = (0, 0, 0, 0);
        let mut now_bad: HashSet<(ChunkPos, usize, u32)> = HashSet::new();
        let mut now_dropped: HashSet<(ChunkPos, usize, u32)> = HashSet::new();
        let mut persistent_dropped = 0;
        let mut staged = Vec::new();
        let mut enc = device.create_command_encoder(&Default::default());
        for p in &self.pages {
            let rb = 2 * slots * RECORD_BYTES;
            let ab = 2 * slots * 16 + slots * 4;
            let mk = |size: u64| {
                device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("verify"),
                    size,
                    usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                })
            };
            let (r, a) = (mk(rb), mk(ab.min(p.args.size())));
            enc.copy_buffer_to_buffer(&p.records, 0, &r, 0, rb);
            enc.copy_buffer_to_buffer(&p.args, 0, &a, 0, ab.min(p.args.size()));
            staged.push((r, a));
        }
        queue.submit([enc.finish()]);
        let mut maps = Vec::new();
        for (r, a) in &staged {
            for b in [r, a] {
                let (tx, rx) = std::sync::mpsc::channel();
                b.slice(..).map_async(wgpu::MapMode::Read, move |res| {
                    let _ = tx.send(res);
                });
                maps.push(rx);
            }
        }
        let _ = device.poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        });
        for rx in maps {
            let _ = rx.recv();
        }
        let sorted = sort_opaque();
        for e in self.chunks.values() {
            let (r, a) = &staged[e.page];
            let rd = r.slice(..).get_mapped_range().expect("mapped");
            let ad = a.slice(..).get_mapped_range().expect("mapped");
            let recs: &[Record] = bytemuck::cast_slice(&rd);
            let args: &[u32] = bytemuck::cast_slice(&ad);
            for kind in [OPAQUE, LEAVES] {
                let Some(slot) = e.slots[kind] else { continue };
                checked += 1;
                let want = make_record(
                    e.pos,
                    &e.ranges,
                    e.indexed,
                    kind,
                    e.first,
                    e.pad,
                    e.hidden,
                    e.code(),
                );
                let got = recs[(kind as u64 * slots) as usize + slot as usize];
                if got.first != want.first
                    || got.count != want.count
                    || got.lod != want.lod
                    || got.min != want.min
                    || got.max != want.max
                {
                    bad_rec += 1;
                    if faults.len() < max {
                        faults.push(format!(
                            "record chunk {},{},{} lod {} kind {kind} slot {slot}: first {}/{} count {}/{} code {:#x}/{:#x} (got/want)",
                            e.pos.x, e.pos.y, e.pos.z, e.pos.lod, got.first, want.first,
                            got.count, want.count, got.lod, want.lod
                        ));
                    }
                }
                // Draw arguments, identity order. A plain draw is 4 words (count, 1, first, instance) at the slot; an
                // indexed leaf draw is 5 (count, 1, 0, base vertex, instance) after the opaque half.
                if !sorted && got.count > 0 {
                    let indexed_leaf = kind == LEAVES && crate::leaf_index::enabled();
                    let (at, first_at, inst_at) = if indexed_leaf {
                        let at = (slots * 4) as usize + slot as usize * 5;
                        (at, at + 3, at + 4)
                    } else {
                        let at = (kind as u64 * slots * 4) as usize + slot as usize * 4;
                        (at, at + 2, at + 3)
                    };
                    if inst_at < args.len() {
                        let in_view = frustum
                            .contains_box(glam::Vec3::from(got.min), glam::Vec3::from(got.max));
                        let dropped = in_view && args[at] == 0;
                        if dropped {
                            now_dropped.insert((e.pos, kind, got.first));
                        }
                        let dropped_twice =
                            dropped && self.verify_dropped.contains(&(e.pos, kind, got.first));
                        if dropped_twice {
                            persistent_dropped += 1;
                            if faults.len() < max {
                                faults.push(format!(
                                    "CULLED IN VIEW chunk {},{},{} lod {} kind {kind} slot {slot}: record count {} args count 0",
                                    e.pos.x, e.pos.y, e.pos.z, e.pos.lod, got.count
                                ));
                            }
                        }
                        if args[first_at] != got.first || args[inst_at] != got.lod {
                            bad_args += 1;
                            now_bad.insert((e.pos, kind, got.first));
                            if self.verify_prev.contains(&(e.pos, kind, got.first)) {
                                persistent += 1;
                                if faults.len() < max {
                                    faults.push(format!(
                                        "PERSISTENT args chunk {},{},{} lod {} kind {kind}: first {}/{} inst {:#x}/{:#x}",
                                        e.pos.x, e.pos.y, e.pos.z, e.pos.lod, args[first_at],
                                        got.first, args[inst_at], got.lod
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }
        for (r, a) in &staged {
            r.unmap();
            a.unmap();
        }
        self.verify_prev = now_bad;
        self.verify_dropped = now_dropped;
        let mut out = format!(
            "pool verify: {checked} parts, {bad_rec} bad records, {bad_args} bad draw args, {persistent} of them also bad 5 s ago, {persistent_dropped} in view but culled twice"
        );
        for f in faults {
            out.push_str("\n   ");
            out.push_str(&f);
        }
        out
    }

    /// Safety net: rewrites the code word of any chunk whose records disagree with `code()` (a mask or rise change that
    /// missed its write). The GPU culler draws with the record's code, the CPU path with a fresh one, so a stale word
    /// shows only on the GPU path. Logs how many it fixed (`TERRANE_CHUNK_LOG`). `TERRANE_POOL_SYNC=0` turns it off.
    pub fn sync_codes(&mut self, queue: &wgpu::Queue) {
        static ON: OnceLock<bool> = OnceLock::new();
        if !*ON.get_or_init(|| std::env::var("TERRANE_POOL_SYNC").as_deref() != Ok("0")) {
            return;
        }
        let mut fixed = 0;
        for e in self.chunks.values() {
            if e.code() != e.coded.get() {
                self.write_code(queue, e);
                fixed += 1;
            }
        }
        if fixed > 0 {
            self.synced += fixed;
            log_mark(&format!("pool sync: rewrote {fixed} stale code words"));
        }
    }

    /// See `page_epoch`.
    pub fn page_epoch(&self) -> u32 {
        self.page_epoch
    }

    pub fn clear(&mut self) {
        self.shown.clear();
        self.empty.clear();
        // A big map is freed on another thread: dropping tens of thousands of entries cost the main thread milliseconds.
        let old = std::mem::take(&mut self.chunks);
        if old.len() > 256 {
            let _ = std::thread::Builder::new()
                .name("pool-free".into())
                .spawn(move || drop(old));
        }
        for p in &mut self.pages {
            p.ranges.reset();
            for s in &mut p.slots {
                s.reset();
            }
        }
    }

    /// Finds room for `vertices` and the record slots needed: the first page that has both, else a new page.
    fn place(
        &mut self,
        device: &wgpu::Device,
        vertices: u32,
        opaque: bool,
        leaves: bool,
    ) -> (usize, u32) {
        for (i, p) in self.pages.iter_mut().enumerate() {
            if p.fits(vertices, opaque, leaves) {
                if let Some(first) = p.ranges.alloc(vertices) {
                    return (i, first);
                }
            }
        }
        let layout = self
            .fringe_layout
            .as_ref()
            .expect("Pool::configured sets the fringe layout");
        // A page whose big buffers were given back (`trim`) is the first to come back.
        if let Some(i) = self.pages.iter().position(|p| p.ranges.is_retired()) {
            self.pages[i] = Page::new(device, layout, PAGE_VERTICES.max(vertices), self.blend);
            self.page_epoch = self.page_epoch.wrapping_add(1);
            let first = self.pages[i]
                .ranges
                .alloc(vertices)
                .expect("a new page fits the chunk");
            return (i, first);
        }
        self.pages.push(Page::new(
            device,
            layout,
            PAGE_VERTICES.max(vertices),
            self.blend,
        ));
        let i = self.pages.len() - 1;
        let first = self.pages[i]
            .ranges
            .alloc(vertices)
            .expect("a new page fits the chunk");
        (i, first)
    }

    /// Chunks drawn on the CPU path: all of them (`frustum` None), or those whose box is in the frustum.
    /// Sets this frame's draw order: each page's record order for the culler (`Page::order`) and the order of the
    /// pages. Call once per frame before the culling pass and the draws.
    /// With sorting off the record order is the identity, which `Page::new` writes once, so nothing is written here.
    pub fn write_order(&mut self, queue: &wgpu::Queue, cam: [f32; 3]) {
        let sort = sort_opaque();
        let kinds = 2;
        let slots = PAGE_SLOTS as usize;
        let mut opaque: Vec<usize> = (0..self.pages.len()).collect();
        if sort {
            let mut dist = vec![f32::INFINITY; self.pages.len() * kinds * slots];
            let mut page_dist = vec![f32::INFINITY; self.pages.len()];
            for e in self.chunks.values() {
                let d = chunk_dist2(&e.pos, cam);
                for (k, slot) in e.slots.iter().enumerate() {
                    if let Some(s) = *slot {
                        dist[(e.page * kinds + k) * slots + s as usize] = d;
                    }
                }
                if e.slots[OPAQUE].is_some() {
                    page_dist[e.page] = page_dist[e.page].min(d);
                }
            }
            for (pi, page) in self.pages.iter().enumerate() {
                let mut ranks = Vec::with_capacity(kinds * slots);
                for k in 0..kinds {
                    let d = &dist[(pi * kinds + k) * slots..(pi * kinds + k + 1) * slots];
                    ranks.extend(draw_rank(d, page.high_water(k) as usize, k == OPAQUE));
                }
                queue.write_buffer(&page.order, 0, bytemuck::cast_slice(&ranks));
            }
            opaque.sort_by(|&a, &b| page_dist[a].total_cmp(&page_dist[b]));
        }
        self.page_order = [opaque, (0..self.pages.len()).collect()];
    }

    pub fn visible<'a>(
        &'a self,
        frustum: Option<&'a Frustum>,
    ) -> impl Iterator<Item = &'a Entry> + 'a {
        self.chunks
            .values()
            .filter(move |e| frustum.is_none_or(|f| f.contains_chunk(&e.pos)))
    }

    /// Triangles in the chunks `visible` returns, after the leaf-range trim (`leaf_count`), so a bench sees what
    /// is actually drawn.
    pub fn triangles(&self, frustum: Option<&Frustum>, eye: [f32; 3]) -> u32 {
        self.visible(frustum)
            .map(|e| (e.ranges.solid + leaf_count(e, eye)) / 3)
            .sum()
    }

    /// One chunk in the shadow pass: its opaque part and the leaf faces (`ranges.shadow`), bound to the page already.
    pub fn draw_shadow(&self, pass: &mut wgpu::RenderPass<'_>, e: &Entry) {
        match (&self.leaf_indices, e.indexed) {
            (Some((indices, _)), true) => {
                if e.ranges.solid > 0 {
                    pass.draw(e.first..e.first + e.ranges.solid, 0..1);
                }
                if e.ranges.shadow > e.ranges.solid {
                    pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
                    let at = (e.first + e.ranges.solid + e.pad) as i32;
                    pass.draw_indexed(0..e.ranges.shadow - e.ranges.solid, at, 0..1);
                }
            }
            _ => pass.draw(e.first..e.first + e.ranges.shadow, 0..1),
        }
    }

    /// CPU path: one direct draw per visible chunk, of its opaque part or its leaf part. Returns the
    /// number of draw calls.
    pub fn draw_visible(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        frustum: Option<&Frustum>,
        kind: usize,
        cam: [f32; 3],
    ) -> u32 {
        let mut calls = 0;
        let mut list: Vec<&Entry> = self.visible(frustum).collect();
        if kind == OPAQUE && sort_opaque() {
            list.sort_by(|a, b| chunk_dist2(&a.pos, cam).total_cmp(&chunk_dist2(&b.pos, cam)));
        }
        for e in list {
            let (first, count) = if kind == OPAQUE {
                (e.first, e.ranges.solid)
            } else {
                (e.first + e.ranges.solid + e.pad, leaf_count(e, cam))
            };
            if count == 0 {
                continue;
            }
            pass.set_vertex_buffer(0, self.pages[e.page].vertices.slice(..));
            // The world pipeline reads the page's fringe group at index 2. draw_indirect binds it per page,
            // and this CPU path must too, or TERRANE_AB_NO_INDIRECT=1 panics on the first frame.
            pass.set_bind_group(2, &self.pages[e.page].fringe_bind, &[]);
            if e.hidden {
                continue;
            }
            // The instance carries the level of detail (for the shaders' ring crossfade), the chunk's rise and its rim glow.
            let inst = e.code();
            match (&self.leaf_indices, kind == LEAVES && e.indexed) {
                (Some((indices, _)), true) => {
                    // Four vertices a quad from `first`; the index count is the six-vertex count, so the trim
                    // (a prefix of whole quads) works as before.
                    pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
                    // Bit 20 of the instance tells vs_main to take the quad number as vertex_index / 4.
                    let inst = inst | INDEXED_BIT;
                    pass.draw_indexed(0..count, first as i32, inst..inst + 1);
                }
                _ => pass.draw(first..first + count, inst..inst + 1),
            }
            calls += 1;
        }
        calls
    }

    /// GPU path with indexed leaves on: the leaf parts the mesher could not compact (rare), drawn directly.
    pub fn draw_plain_leaves(&self, pass: &mut wgpu::RenderPass<'_>, cam: [f32; 3]) -> u32 {
        if !crate::leaf_index::enabled() {
            return 0;
        }
        let mut calls = 0;
        for e in self.chunks.values().filter(|e| !e.indexed && !e.hidden) {
            let count = leaf_count(e, cam);
            if count == 0 {
                continue;
            }
            let first = e.first + e.ranges.solid;
            let inst = e.code();
            pass.set_vertex_buffer(0, self.pages[e.page].vertices.slice(..));
            pass.set_bind_group(2, &self.pages[e.page].fringe_bind, &[]);
            pass.draw(first..first + count, inst..inst + 1);
            calls += 1;
        }
        calls
    }

    /// GPU path: one multi-draw per page for `kind`, reading the arguments the culler wrote.
    /// Returns the number of draw calls.
    pub fn draw_indirect(&self, pass: &mut wgpu::RenderPass<'_>, kind: usize) -> u32 {
        let mut calls = 0;
        for &pi in &self.page_order[kind] {
            let page = &self.pages[pi];
            let n = page.high_water(kind);
            if n == 0 {
                continue;
            }
            pass.set_vertex_buffer(0, page.vertices.slice(..));
            pass.set_bind_group(2, &page.fringe_bind, &[]);
            let at = kind as u64 * PAGE_SLOTS as u64 * 16;
            match (
                &self.leaf_indices,
                kind == LEAVES && crate::leaf_index::enabled(),
            ) {
                (Some((indices, _)), true) => {
                    pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
                    pass.multi_draw_indexed_indirect(&page.args, at, n);
                }
                (None, true) => continue,
                _ => pass.multi_draw_indirect(&page.args, at, n),
            }
            calls += 1;
        }
        calls
    }
}

/// Squared distance from `cam` to the centre of a chunk, in blocks.
/// Leaf vertices a chunk draws with the leaf-range trim (the CPU mirror of gpu_cull.wgsl): faces only past
/// `CARD_RANGE`, faces and cards past `INNER_RANGE`, else the whole range. Distance from the eye to the chunk box.
pub fn leaf_count(e: &Entry, eye: [f32; 3]) -> u32 {
    let all = e.ranges.total - e.ranges.solid;
    if !crate::gpu_cull::leaf_trim() {
        return all;
    }
    let (ox, oy, oz) = e.pos.origin();
    let size = CS as f32 * e.pos.cell() as f32;
    let mut d2 = 0.0;
    for (o, c) in [(ox, eye[0]), (oy, eye[1]), (oz, eye[2])] {
        let (lo, hi) = (o as f32, o as f32 + size);
        let g = (lo - c).max(c - hi).max(0.0);
        d2 += g * g;
    }
    let d = d2.sqrt();
    if d > crate::gpu_cull::CARD_RANGE {
        e.ranges.far - e.ranges.solid
    } else if d > crate::gpu_cull::INNER_RANGE {
        e.ranges.mid - e.ranges.solid
    } else {
        all
    }
}

pub fn chunk_dist2(pos: &ChunkPos, cam: [f32; 3]) -> f32 {
    let (ox, oy, oz) = pos.origin();
    let half = CS as f32 * pos.cell() as f32 * 0.5;
    let d = [
        ox as f32 + half - cam[0],
        oy as f32 + half - cam[1],
        oz as f32 + half - cam[2],
    ];
    d[0] * d[0] + d[1] * d[1] + d[2] * d[2]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown_entry(pos: ChunkPos, released: bool, hidden: bool) -> Entry {
        Entry {
            pos,
            page: 0,
            first: 0,
            span: 0,
            indexed: false,
            coded: std::cell::Cell::new(0),
            pad: 0,
            ranges: Ranges {
                solid: 0,
                shadow: 0,
                total: 0,
                far: 0,
                mid: 0,
                dry: false,
            },
            lamps: Vec::new(),
            slots: [None, None],
            start: 0.0,
            counts: [0, 0],
            hidden,
            rise: 0,
            glow: 0,
            released,
            blocked: 0.0,
            mask: MASK_ALL,
            ruled: false,
        }
    }

    #[test]
    fn ground_already_on_screen_is_not_revealed_again() {
        let mut pool = Pool::new();
        // A revealed level-1 chunk stands for eight level-0 chunks, and a hidden one for nothing.
        pool.chunks.insert(
            ChunkPos::new(1, 2, 0, 3),
            shown_entry(ChunkPos::new(1, 2, 0, 3), true, false),
        );
        pool.shown.add(ChunkPos::new(1, 2, 0, 3));
        pool.chunks.insert(
            ChunkPos::new(1, 9, 0, 9),
            shown_entry(ChunkPos::new(1, 9, 0, 9), false, true),
        );
        assert!(pool.on_screen(ChunkPos::new(0, 5, 1, 7))); // inside the coarse chunk
        assert!(pool.on_screen(ChunkPos::new(2, 1, 0, 1))); // a coarser chunk over it
        assert!(pool.on_screen(ChunkPos::new(1, 2, 0, 3))); // a remesh of itself
        assert!(!pool.on_screen(ChunkPos::new(0, 6, 0, 7))); // beside it
        assert!(!pool.on_screen(ChunkPos::new(0, 18, 1, 19))); // over a chunk that is still hidden
    }

    #[test]
    fn a_coarse_chunk_over_any_shown_finer_chunk_is_not_revealed_again() {
        // Level-0 chunk at the corner of a level-2 cell, where the old spot check of the middle cells never looked.
        let mut pool = Pool::new();
        let fine = ChunkPos::new(0, 3, 3, 0);
        pool.chunks.insert(fine, shown_entry(fine, true, false));
        pool.shown.add(fine);
        assert!(pool.on_screen(ChunkPos::new(2, 0, 0, 0)));
        assert!(!pool.on_screen(ChunkPos::new(2, 1, 0, 0)));
    }

    #[test]
    fn water_and_glass_follow_the_ground_they_sit_on() {
        let mut pool = Pool::new();
        let hidden = ChunkPos::new(0, 4, 0, 4);
        let shown = ChunkPos::new(0, 8, 0, 8);
        pool.chunks.insert(hidden, shown_entry(hidden, false, true));
        pool.chunks.insert(shown, shown_entry(shown, true, false));
        // A chunk with solid faces uses its own state.
        assert_eq!(pool.chunk_gate(hidden), None);
        assert!(pool.chunk_gate(shown).is_some());
        // A water-only chunk above hidden seabed waits; above revealed seabed it shows.
        assert_eq!(pool.chunk_gate(ChunkPos::new(0, 4, 1, 4)), None);
        assert!(pool.chunk_gate(ChunkPos::new(0, 8, 2, 8)).is_some());
        // With no ground under it in the pool there is nothing to wait for.
        assert!(pool.chunk_gate(ChunkPos::new(0, 30, 1, 30)).is_some());
    }

    #[test]
    fn the_reveal_grows_outwards_from_the_spawn() {
        assert_eq!(reveal_delay(0.0), 0.0);
        assert!((reveal_delay(SPREAD_BLOCKS * 5.0) - SPREAD_SECS).abs() < 1e-6);
        let mut last = -1.0;
        for d in 0..=20 {
            let t = reveal_delay(d as f32 * 10.0);
            assert!(t >= last, "nearer chunks never start later");
            last = t;
        }
    }

    #[test]
    fn a_rising_chunk_starts_high_and_settles_at_zero() {
        assert_eq!(rise_at(0.0), 255);
        assert_eq!(rise_at(ASSEMBLE_SECS), 0);
        assert_eq!(rise_at(ASSEMBLE_SECS * 3.0), 0);
        let mut last = 255;
        for i in 1..=20 {
            let r = rise_at(ASSEMBLE_SECS * i as f32 / 20.0);
            assert!(r <= last, "the rise only falls");
            last = r;
        }
    }

    #[test]
    fn the_instance_keeps_lod_rise_and_glow_apart() {
        for lod in 0..6u32 {
            for rise in [0u32, 1, 128, 255] {
                for glow in [0u32, 1, 128, 255] {
                    let code = instance_code(lod, rise, glow);
                    assert_eq!(code & 15, lod);
                    assert_eq!((code >> 4) & 255, rise);
                    assert_eq!(code >> 12, glow);
                }
            }
        }
    }

    #[test]
    fn the_rim_is_full_at_arrival_and_gone_once_it_has_faded() {
        assert_eq!(glow_at(0.0), 255);
        assert!(glow_at(FRONT_RIM_SECS / 2.0) > 0);
        assert!(glow_at(FRONT_RIM_SECS / 2.0) < 255);
        assert_eq!(glow_at(FRONT_RIM_SECS), 0);
        assert_eq!(glow_at(FRONT_RIM_SECS * 3.0), 0);
    }

    #[test]
    fn draw_rank_is_a_permutation_nearest_first() {
        let mut dist = vec![f32::INFINITY; PAGE_SLOTS as usize];
        dist[0] = 9.0;
        dist[1] = 1.0;
        dist[2] = 4.0;
        let rank = draw_rank(&dist, 3, true);
        // Slot 1 is nearest, so it is drawn first; slot 0 is farthest of the three.
        assert_eq!(rank[1], 0);
        assert_eq!(rank[2], 1);
        assert_eq!(rank[0], 2);
        let mut seen = rank.clone();
        seen.sort_unstable();
        assert_eq!(seen, (0..PAGE_SLOTS).collect::<Vec<_>>());
        // Sorting off keeps slot order.
        assert_eq!(draw_rank(&dist, 3, false)[..4], [0, 1, 2, 3]);
    }

    #[test]
    fn identity_order_is_what_an_unsorted_frame_would_write() {
        // Whatever the used count, an unsorted frame writes the identity for each kind, so the buffer written once
        // at page creation is the one every unsorted frame would have written.
        let free = vec![f32::INFINITY; PAGE_SLOTS as usize];
        for high in [0usize, 1, 17, PAGE_SLOTS as usize] {
            // `write_order` builds an unsorted frame as the opaque ranks then the leaf ranks.
            let mut frame = draw_rank(&free, high, false);
            frame.extend(draw_rank(&free, high, false));
            assert_eq!(frame, identity_order(), "high {high}");
        }
    }

    #[test]
    fn ranges_are_first_fit_and_join_when_freed() {
        let mut a = RangeAlloc::new(100);
        let x = a.alloc(30).unwrap();
        let y = a.alloc(30).unwrap();
        let z = a.alloc(30).unwrap();
        assert_eq!((x, y, z), (0, 30, 60));
        assert_eq!(a.free_total(), 10);
        assert!(a.alloc(20).is_none());
        // Freeing the middle leaves a hole; freeing its neighbours joins everything back up.
        a.free(y, 30);
        assert_eq!(a.alloc(30), Some(30));
        a.free(x, 30);
        a.free(30, 30);
        a.free(z, 30);
        assert_eq!(a.free_total(), 100);
        assert_eq!(a.alloc(100), Some(0));
    }

    #[test]
    fn a_page_is_empty_only_when_every_range_is_back_and_retired_pages_take_nothing() {
        let mut r = RangeAlloc::new(60);
        assert!(r.is_empty());
        let a = r.alloc(12).unwrap();
        assert!(!r.is_empty());
        r.free(a, 12);
        assert!(r.is_empty());
        r.retire();
        assert!(r.is_retired() && !r.is_empty());
        assert!(r.alloc(6).is_none());
    }

    #[test]
    fn reset_gives_the_whole_page_back() {
        let mut a = RangeAlloc::new(64);
        a.alloc(64).unwrap();
        a.reset();
        assert_eq!(a.alloc(64), Some(0));
    }

    #[test]
    fn slots_are_reused_before_new_ones_open() {
        let mut s = SlotAlloc::new(2);
        assert_eq!(s.alloc(), Some(0));
        assert_eq!(s.alloc(), Some(1));
        assert!(!s.has_room());
        s.release(0);
        assert!(s.has_room());
        assert_eq!(s.alloc(), Some(0));
        assert_eq!(s.high_water(), 2);
        s.reset();
        assert_eq!(s.high_water(), 0);
        assert_eq!(s.alloc(), Some(0));
    }

    #[test]
    fn record_is_the_wgsl_layout() {
        // WGSL: vec3 at 0, u32 at 12, vec3 at 16 (vec3 aligns to 16), u32 at 28, stride 32.
        assert_eq!(std::mem::size_of::<Record>() as u64, RECORD_BYTES);
    }
}

/// The per-chunk insert log, off unless `TERRANE_CHUNK_LOG` names a file. One line per chunk insert, whatever the
/// switch mode: the pool clock, whether the assemble window is open, the chunk, the chunk, its reveal start, its rise and whether it
/// its reveal start, its rise and whether it was hidden. In assemble mode a chunk inserted again after it settled shows
/// a rise above 0 with the same start, which is a replay.
fn chunk_log() -> Option<&'static std::fs::File> {
    static LOG: OnceLock<Option<std::fs::File>> = OnceLock::new();
    LOG.get_or_init(|| {
        let path = std::env::var("TERRANE_CHUNK_LOG").ok()?;
        std::fs::File::create(&path).ok()
    })
    .as_ref()
}

fn log_insert(now: f32, window: bool, pos: ChunkPos, start: f32, rise: u32, hidden: bool) {
    if let Some(mut f) = chunk_log() {
        let _ = writeln!(
            f,
            "t={now:.3} window={window} chunk={},{},{} lod={} start={start:.3} rise={rise} hidden={hidden}",
            pos.x, pos.y, pos.z, pos.lod
        );
    }
}

/// Writes a marker line to the chunk log (see `TERRANE_CHUNK_LOG`), so a seed switch can be found in the log.
pub(crate) fn log_mark(text: &str) {
    if let Some(mut f) = chunk_log() {
        let _ = writeln!(f, "-- {text}");
    }
}

/// One line per release in the gate: the chunk, its distance, the nearest blocker's distance, and whether the
/// timeout released it. Used with `TERRANE_CHUNK_LOG` to check the order.
fn log_release(now: f32, pos: ChunkPos, dist: f32, frontier: f32, forced: bool) {
    if let Some(mut f) = chunk_log() {
        let _ = writeln!(
            f,
            "rel t={now:.3} chunk={},{},{} lod={} dist={dist:.1} frontier={frontier:.1} forced={forced}",
            pos.x, pos.y, pos.z, pos.lod
        );
    }
}

/// `TERRANE_POOL_DUMP=1`: the pool's diagnostics (see `Pool::dump_uncovered`, `Pool::check_pages`, `log_stretched`).
pub(crate) fn pool_dump_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("TERRANE_POOL_DUMP").is_some())
}

/// Logs a chunk whose mesh holds a vertex more than four cells outside its own box: such a vertex draws a stretched
/// triangle across the world. Runs on every insert while `TERRANE_POOL_DUMP=1`.
fn log_stretched(pos: ChunkPos, vertices: &[u8]) {
    let Ok(verts) = bytemuck::try_cast_slice::<u8, crate::mesh::Vertex>(vertices) else {
        return;
    };
    let size = (CS as i32 * pos.cell()) as f32;
    let (ox, oy, oz) = pos.origin();
    // Leaf tufts, cards and seam walls reach a little past the box; 4 cells of the level is generous.
    let m = 4.0 * pos.cell() as f32;
    let lo = [ox as f32 - m, oy as f32 - m, oz as f32 - m];
    let hi = [
        ox as f32 + size + m,
        oy as f32 + size + m,
        oz as f32 + size + m,
    ];
    let mut bad = 0;
    let mut first = None;
    for v in verts {
        let p = v.pos;
        let out = !(0..3).all(|a| p[a].is_finite() && p[a] >= lo[a] && p[a] < hi[a]);
        if out {
            bad += 1;
            first.get_or_insert(p);
        }
    }
    if bad > 0 {
        log_mark(&format!(
            "STRETCHED chunk {},{},{} lod={}: {bad} of {} vertices outside its box by more than 4 cells, first at {:?}",
            pos.x,
            pos.y,
            pos.z,
            pos.lod,
            verts.len(),
            first.unwrap_or_default()
        ));
    }
}
