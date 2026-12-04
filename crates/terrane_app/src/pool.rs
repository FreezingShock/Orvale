//! Chunk geometry in pooled buffers. A page is one vertex buffer that many chunks share. A chunk takes
//! a range of vertices inside a page, laid out as the mesher's `Ranges`: opaque first, then leaves. Each
//! part gets one record in the page's record list, so the culler (gpu_cull.rs) can test it on the GPU.
//!
//! The range and slot bookkeeping is plain Rust with no GPU types, so it is tested by `cargo test`.

use crate::cull::Frustum;
use std::collections::BTreeMap;
use terrane_core::{ChunkPos, CS};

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
    pub _pad: [u32; 3],
}

/// Where a chunk's vertices split, as the mesher reports them: `[0, solid)` opaque, `[solid, total)` leaves.
/// `shadow` is the part that casts shadows, `[0, shadow)`.
#[derive(Clone, Copy)]
pub struct Ranges {
    pub solid: u32,
    pub shadow: u32,
    pub total: u32,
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

/// One vertex buffer shared by many chunks, with the records the culler reads.
pub struct Page {
    pub vertices: wgpu::Buffer,
    /// Records for both kinds: opaque at `0..PAGE_SLOTS`, leaves at `PAGE_SLOTS..2 * PAGE_SLOTS`.
    pub records: wgpu::Buffer,
    /// DrawIndirect entries, same indexing as `records`, written by the culling pass.
    pub args: wgpu::Buffer,
    ranges: RangeAlloc,
    slots: [SlotAlloc; 2],
}

impl Page {
    fn new(device: &wgpu::Device, vertices: u32) -> Page {
        let buffer = |label: &str, size: u64, usage: wgpu::BufferUsages| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage,
                mapped_at_creation: false,
            })
        };
        let records = 2 * PAGE_SLOTS as u64;
        let storage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST;
        let indirect = wgpu::BufferUsages::INDIRECT
            | wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_SRC;
        Page {
            vertices: buffer(
                "chunk pool",
                vertices as u64 * VERTEX_BYTES,
                wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            ),
            records: buffer("chunk records", records * RECORD_BYTES, storage),
            args: buffer("chunk args", records * 16, indirect),
            ranges: RangeAlloc::new(vertices),
            slots: [SlotAlloc::new(PAGE_SLOTS), SlotAlloc::new(PAGE_SLOTS)],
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

/// Where a chunk lives in the pool.
pub struct Entry {
    pub pos: ChunkPos,
    pub page: usize,
    pub first: u32,
    pub ranges: Ranges,
    /// World positions of the chunk's lanterns (finest level only). The frame picks the nearest for the light.
    pub lamps: Vec<[f32; 3]>,
    /// Record slots of the opaque and leaf parts, when each part is not empty.
    slots: [Option<u32>; 2],
}

/// Every page, and the chunks on them.
#[derive(Default)]
pub struct Pool {
    pub pages: Vec<Page>,
    pub chunks: BTreeMap<ChunkPos, Entry>,
}

impl Pool {
    pub fn new() -> Pool {
        Pool::default()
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
        lamps: Vec<[f32; 3]>,
    ) {
        self.remove(queue, pos);
        if ranges.total == 0 {
            return;
        }
        let opaque = ranges.solid > 0;
        let leaves = ranges.total > ranges.solid;
        let (page, first) = self.place(device, ranges.total, opaque, leaves);
        let (ox, oy, oz) = pos.origin();
        let size = (CS as i32 * pos.cell()) as f32;
        let min = [ox as f32, oy as f32, oz as f32];
        let max = [min[0] + size, min[1] + size, min[2] + size];
        let p = &mut self.pages[page];
        queue.write_buffer(&p.vertices, first as u64 * VERTEX_BYTES, vertices);
        let mut slots = [None, None];
        let parts = [
            (OPAQUE, opaque, first, ranges.solid),
            (
                LEAVES,
                leaves,
                first + ranges.solid,
                ranges.total - ranges.solid,
            ),
        ];
        for (kind, used, part_first, count) in parts {
            if !used {
                continue;
            }
            let slot = p.slots[kind].alloc().expect("room checked");
            slots[kind] = Some(slot);
            let record = Record {
                min,
                first: part_first,
                max,
                count,
                lod: pos.lod as u32,
                _pad: [0; 3],
            };
            let index = kind as u64 * PAGE_SLOTS as u64 + slot as u64;
            queue.write_buffer(
                &p.records,
                index * RECORD_BYTES,
                bytemuck::bytes_of(&record),
            );
        }
        self.chunks.insert(
            pos,
            Entry {
                pos,
                page,
                first,
                ranges,
                lamps,
                slots,
            },
        );
    }

    /// Takes a chunk off the pool. Its records are zeroed, so the culler never draws the freed range.
    pub fn remove(&mut self, queue: &wgpu::Queue, pos: ChunkPos) {
        let Some(e) = self.chunks.remove(&pos) else {
            return;
        };
        let p = &mut self.pages[e.page];
        p.ranges.free(e.first, e.ranges.total);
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
    pub fn clear(&mut self) {
        self.chunks.clear();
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
        self.pages
            .push(Page::new(device, PAGE_VERTICES.max(vertices)));
        let i = self.pages.len() - 1;
        let first = self.pages[i]
            .ranges
            .alloc(vertices)
            .expect("a new page fits the chunk");
        (i, first)
    }

    /// Chunks drawn on the CPU path: all of them (`frustum` None), or those whose box is in the frustum.
    pub fn visible<'a>(
        &'a self,
        frustum: Option<&'a Frustum>,
    ) -> impl Iterator<Item = &'a Entry> + 'a {
        self.chunks
            .values()
            .filter(move |e| frustum.is_none_or(|f| f.contains_chunk(&e.pos)))
    }

    /// Triangles in the chunks `visible` returns.
    pub fn triangles(&self, frustum: Option<&Frustum>) -> u32 {
        self.visible(frustum).map(|e| e.ranges.total / 3).sum()
    }

    /// CPU path: one direct draw per visible chunk, of its opaque part or its leaf part. Returns the
    /// number of draw calls.
    pub fn draw_visible(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        frustum: Option<&Frustum>,
        kind: usize,
    ) -> u32 {
        let mut calls = 0;
        for e in self.visible(frustum) {
            let (first, count) = if kind == OPAQUE {
                (e.first, e.ranges.solid)
            } else {
                (e.first + e.ranges.solid, e.ranges.total - e.ranges.solid)
            };
            if count == 0 {
                continue;
            }
            pass.set_vertex_buffer(0, self.pages[e.page].vertices.slice(..));
            // The instance is the level of detail, so the shaders know which ring drew the fragment.
            let lod = e.pos.lod as u32;
            pass.draw(first..first + count, lod..lod + 1);
            calls += 1;
        }
        calls
    }

    /// GPU path: one multi-draw per page for `kind`, reading the arguments the culler wrote.
    /// Returns the number of draw calls.
    pub fn draw_indirect(&self, pass: &mut wgpu::RenderPass<'_>, kind: usize) -> u32 {
        let mut calls = 0;
        for page in &self.pages {
            let n = page.high_water(kind);
            if n == 0 {
                continue;
            }
            pass.set_vertex_buffer(0, page.vertices.slice(..));
            pass.multi_draw_indirect(&page.args, kind as u64 * PAGE_SLOTS as u64 * 16, n);
            calls += 1;
        }
        calls
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
