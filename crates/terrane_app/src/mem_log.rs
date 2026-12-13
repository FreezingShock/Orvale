//! The memory breakdown log. With `TERRANE_MEM_LOG=<path>`, one line goes to that file about every two seconds,
//! splitting the app's memory into its parts: the process's memory from the OS, the heap the program holds, the
//! chunks the world keeps, the generator's caches, and the chunk pool's GPU buffers (the meshes). Logging only reads.
//!
//! Heap: `CountingAlloc` is the global allocator. It adds and subtracts the bytes the program asks for, so `heap_live`
//! is what the program holds now and `heap_peak` is the most it has held. It counts on every OS and costs two atomic
//! adds per allocation whether or not the log is on; that cost is not measured yet.
//!
//! OS memory: on Windows, `PrivateUsage` (committed private bytes, what Task Manager calls "Commit") and `WorkingSet`
//! (resident). Elsewhere the resident figure from `ram.rs` stands in.
//!
//! GPU: wgpu has no VRAM query. "pool_gpu" is the size of the buffers the pool created (they live until the app exits)
//! and "pool_used" is the part of them that holds live chunk meshes.

use crate::pool::{Pool, VERTEX_BYTES};
use crate::worker::WorldStats;
use std::alloc::{GlobalAlloc, Layout, System};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const EVERY: Duration = Duration::from_secs(2);
const MIB: f64 = (1 << 20) as f64;

#[cfg(not(feature = "heap-profile"))]
static HEAP_LIVE: AtomicUsize = AtomicUsize::new(0);
#[cfg(not(feature = "heap-profile"))]
static HEAP_PEAK: AtomicUsize = AtomicUsize::new(0);

/// The system allocator, counting the bytes it hands out and takes back. Only atomics are used inside, so it never
/// allocates itself.
#[cfg(not(feature = "heap-profile"))]
pub struct CountingAlloc;

#[cfg(not(feature = "heap-profile"))]
// SAFETY: every call is forwarded to the system allocator unchanged; the counters are separate atomics.
unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = System.alloc(layout);
        if !p.is_null() {
            add(layout.size());
        }
        p
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let p = System.alloc_zeroed(layout);
        if !p.is_null() {
            add(layout.size());
        }
        p
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout);
        HEAP_LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let p = System.realloc(ptr, layout, new_size);
        if !p.is_null() {
            HEAP_LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
            add(new_size);
        }
        p
    }
}

#[cfg(not(feature = "heap-profile"))]
fn add(bytes: usize) {
    let live = HEAP_LIVE.fetch_add(bytes, Ordering::Relaxed) + bytes;
    HEAP_PEAK.fetch_max(live, Ordering::Relaxed);
}

#[cfg(not(feature = "heap-profile"))]
#[global_allocator]
static GLOBAL: CountingAlloc = CountingAlloc;

/// With `heap-profile`, dhat counts and records every allocation site instead (see the Cargo feature).
#[cfg(feature = "heap-profile")]
#[global_allocator]
static GLOBAL: dhat::Alloc = dhat::Alloc;

/// (live, peak) heap bytes the program has requested and not yet freed. Zero under `heap-profile`, where dhat keeps
/// the numbers instead.
#[cfg(feature = "heap-profile")]
pub fn heap_bytes() -> (u64, u64) {
    (0, 0)
}

/// (live, peak) heap bytes the program has requested and not yet freed.
#[cfg(not(feature = "heap-profile"))]
pub fn heap_bytes() -> (u64, u64) {
    (
        HEAP_LIVE.load(Ordering::Relaxed) as u64,
        HEAP_PEAK.load(Ordering::Relaxed) as u64,
    )
}

/// Windows: (PrivateUsage, WorkingSetSize) of this process in bytes, from `K32GetProcessMemoryInfo`. Elsewhere (0, 0).
#[cfg(windows)]
pub fn os_bytes() -> (u64, u64) {
    #[repr(C)]
    #[allow(non_snake_case)]
    struct Counters {
        cb: u32,
        PageFaultCount: u32,
        PeakWorkingSetSize: usize,
        WorkingSetSize: usize,
        QuotaPeakPagedPoolUsage: usize,
        QuotaPagedPoolUsage: usize,
        QuotaPeakNonPagedPoolUsage: usize,
        QuotaNonPagedPoolUsage: usize,
        PagefileUsage: usize,
        PeakPagefileUsage: usize,
        PrivateUsage: usize,
    }
    extern "system" {
        fn GetCurrentProcess() -> isize;
        fn K32GetProcessMemoryInfo(process: isize, counters: *mut Counters, cb: u32) -> i32;
    }
    // SAFETY: the struct is the Windows PROCESS_MEMORY_COUNTERS_EX layout and `cb` is its size, as the call requires.
    unsafe {
        let mut c = Counters {
            cb: std::mem::size_of::<Counters>() as u32,
            PageFaultCount: 0,
            PeakWorkingSetSize: 0,
            WorkingSetSize: 0,
            QuotaPeakPagedPoolUsage: 0,
            QuotaPagedPoolUsage: 0,
            QuotaPeakNonPagedPoolUsage: 0,
            QuotaNonPagedPoolUsage: 0,
            PagefileUsage: 0,
            PeakPagefileUsage: 0,
            PrivateUsage: 0,
        };
        if K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) == 0 {
            return (0, 0);
        }
        (c.PrivateUsage as u64, c.WorkingSetSize as u64)
    }
}

#[cfg(not(windows))]
pub fn os_bytes() -> (u64, u64) {
    (0, 0)
}

/// The chunk pool's memory, split into what was allocated and what holds live meshes.
#[derive(Debug, Default, PartialEq)]
pub struct PoolBytes {
    /// Pages created so far (each one is a vertex buffer plus its record, argument and order buffers).
    pub pages: usize,
    /// Bytes of every page's buffers.
    pub gpu: u64,
    /// Bytes of the vertex ranges that hold live chunks.
    pub used: u64,
    /// Chunks in the pool.
    pub entries: usize,
    /// Of `used`, the bytes in leaf ranges (the rest is opaque).
    pub leaf: u64,
    /// Of `used`, the bytes per level of detail (the last slot also takes any finer-numbered level).
    pub lod: [u64; 6],
}

/// Sums the pool's buffers and the vertex ranges its chunks hold. The buffer sizes come from wgpu, so the numbers
/// match what the device was asked for.
pub fn pool_bytes(pool: &Pool) -> PoolBytes {
    let gpu = pool
        .pages
        .iter()
        .map(|p| {
            p.vertices.size() + p.records.size() + p.args.size() + p.order.size() + p.fringe.size()
        })
        .sum();
    let mut leaf = 0u64;
    let mut lod = [0u64; 6];
    for e in pool.chunks.values() {
        let held = e.span as u64 * VERTEX_BYTES;
        leaf += held.saturating_sub(e.ranges.solid as u64 * VERTEX_BYTES);
        let i = (e.pos.lod as usize).min(lod.len() - 1);
        lod[i] += held;
    }
    let used = pool
        .chunks
        .values()
        .map(|e| e.span as u64 * VERTEX_BYTES)
        .sum();
    PoolBytes {
        pages: pool.pages.len(),
        gpu,
        used,
        entries: pool.chunks.len(),
        leaf,
        lod,
    }
}

/// What one line reports besides the pool and the world: the heap (live, peak) and the OS figures (private, working set).
pub struct Process {
    pub heap: (u64, u64),
    pub os: (u64, u64),
}

pub struct MemLog {
    file: File,
    started: Instant,
    last: Option<Instant>,
}

impl MemLog {
    /// None unless TERRANE_MEM_LOG is set. A file that cannot be opened turns the log off, with a note on stderr.
    pub fn from_env() -> Option<MemLog> {
        let path = std::env::var("TERRANE_MEM_LOG").ok()?;
        match OpenOptions::new()
            .create(true)
            .append(true)
            .open(Path::new(&path))
        {
            Ok(file) => Some(MemLog {
                file,
                started: Instant::now(),
                last: None,
            }),
            Err(e) => {
                eprintln!("TERRANE_MEM_LOG: cannot open {path}: {e}");
                None
            }
        }
    }

    /// Call once per drawn frame. Writes a line at most every `EVERY`.
    pub(crate) fn tick(
        &mut self,
        now: Instant,
        pool: &Pool,
        world: &WorldStats,
        device: &wgpu::Device,
    ) {
        if self.last.is_some_and(|t| now.duration_since(t) < EVERY) {
            return;
        }
        self.last = Some(now);
        let process = Process {
            heap: heap_bytes(),
            os: os_bytes(),
        };
        let t = now.duration_since(self.started).as_secs_f32();
        let mut line = line(t, &pool_bytes(pool), world, &process);
        // The GPU allocator's own account of every buffer and texture (Vulkan and DX12; None on Metal), so memory
        // outside the chunk pool shows up: water, glass, shadow maps, scene copies. `gpu_top` is the five largest
        // allocation names with their summed sizes in MiB.
        if let Some(report) = device.generate_allocator_report() {
            let mut by_name: std::collections::HashMap<&str, u64> =
                std::collections::HashMap::new();
            for a in &report.allocations {
                *by_name.entry(a.name.as_str()).or_default() += a.size;
            }
            let mut top: Vec<_> = by_name.into_iter().collect();
            top.sort_by(|a, b| b.1.cmp(&a.1));
            let top: Vec<String> = top
                .iter()
                .take(5)
                .map(|(n, b)| format!("{}:{:.0}", n.replace(' ', "_"), *b as f64 / MIB))
                .collect();
            line.pop();
            line.push_str(&format!(
                " gpu_alloc_mb={:.0} gpu_reserved_mb={:.0} gpu_top={}\n",
                report.total_allocated_bytes as f64 / MIB,
                report.total_reserved_bytes as f64 / MIB,
                top.join("/"),
            ));
        }
        let _ = self.file.write_all(line.as_bytes());
    }
}

/// One log line. Megabytes are MiB. `caches` is the generator's column sets and tree cells; their bytes are an
/// estimate (entry count times the size of one entry, without the map's own overhead).
fn line(t: f32, pool: &PoolBytes, world: &WorldStats, process: &Process) -> String {
    let c = world.caches;
    let column_mb = (c.column_sets * c.columns_per_set * c.column_bytes) as f64 / MIB;
    let tree_mb = (c.tree_cells * (8 + c.column_bytes)) as f64 / MIB;
    format!(
        "t={t:.1} rss_mb={:.0} os_private_mb={:.0} os_working_mb={:.0} heap_live_mb={:.1} heap_peak_mb={:.1} chunks={} chunk_mb={:.1} queued={} pool_pages={} pool_entries={} pool_gpu_mb={:.1} pool_used_mb={:.1} pool_leaf_mb={:.1} pool_lod_mb={} col_sets={} col_mb={:.1} tree_cells={} tree_mb={:.1}\n",
        world.ram.process as f64 / MIB,
        process.os.0 as f64 / MIB,
        process.os.1 as f64 / MIB,
        process.heap.0 as f64 / MIB,
        process.heap.1 as f64 / MIB,
        world.chunks,
        world.memory as f64 / MIB,
        world.queued,
        pool.pages,
        pool.entries,
        pool.gpu as f64 / MIB,
        pool.used as f64 / MIB,
        pool.leaf as f64 / MIB,
        pool.lod.map(|b| format!("{:.0}", b as f64 / MIB)).join("/"),
        c.column_sets,
        column_mb,
        c.tree_cells,
        tree_mb,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_carries_each_part_in_mib() {
        let pool = PoolBytes {
            pages: 2,
            gpu: 64 << 20,
            used: 8 << 20,
            entries: 300,
            leaf: 3 << 20,
            lod: [5 << 20, 3 << 20, 0, 0, 0, 0],
        };
        let world = WorldStats {
            memory: 16 << 20,
            chunks: 40,
            ram: crate::ram::RamUse {
                process: 1024 << 20,
                total: 0,
            },
            ..Default::default()
        };
        let process = Process {
            heap: (2 << 20, 5 << 20),
            os: (1500 << 20, 1100 << 20),
        };
        let text = line(3.0, &pool, &world, &process);
        assert!(text.starts_with("t=3.0 rss_mb=1024 os_private_mb=1500 os_working_mb=1100 heap_live_mb=2.0 heap_peak_mb=5.0 chunks=40 chunk_mb=16.0"), "{text}");
        assert!(
            text.contains(
                "pool_gpu_mb=64.0 pool_used_mb=8.0 pool_leaf_mb=3.0 pool_lod_mb=5/3/0/0/0/0"
            ),
            "{text}"
        );
        assert!(text.ends_with("\n"));
    }

    /// Other tests run on other threads and allocate and free at the same time, so only what cannot be undone by
    /// them is asserted: the peak never falls, and it is at least the vector's size once the vector exists.
    #[test]
    fn the_counter_follows_a_vector_and_its_peak_stays() {
        let v: Vec<u8> = vec![7; 4 << 20];
        let (_, peak1) = heap_bytes();
        assert!(peak1 >= (4 << 20), "peak {peak1} below the vector");
        drop(v);
        let (_, peak2) = heap_bytes();
        assert!(peak2 >= peak1, "peak fell from {peak1} to {peak2}");
    }
}
