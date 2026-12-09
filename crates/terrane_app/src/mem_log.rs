//! The memory breakdown log. With `TERRANE_MEM_LOG=<path>`, one line goes to that file about every two seconds,
//! splitting the app's memory into its parts: the process's resident memory, the chunks the world keeps, the
//! generator's caches, and the chunk pool's GPU buffers (the meshes). Nothing is changed by logging; it only reads.
//!
//! The GPU figures are what the app allocated, not what the driver reports. wgpu has no VRAM query, so "pool_gpu"
//! is the size of the buffers the pool created (they live until the app exits) and "pool_used" is the part of them
//! that holds live chunk meshes. Read the two together: a large gap is free space inside the pages.

use crate::pool::{Pool, VERTEX_BYTES};
use crate::worker::WorldStats;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::time::{Duration, Instant};

const EVERY: Duration = Duration::from_secs(2);
const MIB: f64 = (1 << 20) as f64;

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
}

/// Sums the pool's buffers and the vertex ranges its chunks hold. The buffer sizes come from wgpu, so the numbers
/// match what the device was asked for.
pub fn pool_bytes(pool: &Pool) -> PoolBytes {
    let gpu = pool
        .pages
        .iter()
        .map(|p| p.vertices.size() + p.records.size() + p.args.size() + p.order.size())
        .sum();
    let used = pool
        .chunks
        .values()
        .map(|e| e.ranges.total as u64 * VERTEX_BYTES)
        .sum();
    PoolBytes {
        pages: pool.pages.len(),
        gpu,
        used,
        entries: pool.chunks.len(),
    }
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
    pub(crate) fn tick(&mut self, now: Instant, pool: &Pool, world: &WorldStats) {
        if self.last.is_some_and(|t| now.duration_since(t) < EVERY) {
            return;
        }
        self.last = Some(now);
        let line = line(
            now.duration_since(self.started).as_secs_f32(),
            &pool_bytes(pool),
            world,
        );
        let _ = self.file.write_all(line.as_bytes());
    }
}

/// One log line. Megabytes are MiB. `caches` is the generator's column sets and tree cells; their bytes are an
/// estimate (entry count times the size of one entry, without the map's own overhead).
fn line(t: f32, pool: &PoolBytes, world: &WorldStats) -> String {
    let c = world.caches;
    let column_mb = (c.column_sets * c.columns_per_set * c.column_bytes) as f64 / MIB;
    let tree_mb = (c.tree_cells * (8 + c.column_bytes)) as f64 / MIB;
    format!(
        "t={t:.1} rss_mb={:.0} chunks={} chunk_mb={:.1} queued={} pool_pages={} pool_entries={} pool_gpu_mb={:.1} pool_used_mb={:.1} col_sets={} col_mb={:.1} tree_cells={} tree_mb={:.1}\n",
        world.ram.process as f64 / MIB,
        world.chunks,
        world.memory as f64 / MIB,
        world.queued,
        pool.pages,
        pool.entries,
        pool.gpu as f64 / MIB,
        pool.used as f64 / MIB,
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
        let text = line(3.0, &pool, &world);
        assert!(
            text.starts_with("t=3.0 rss_mb=1024 chunks=40 chunk_mb=16.0"),
            "{text}"
        );
        assert!(text.contains("pool_gpu_mb=64.0 pool_used_mb=8.0"), "{text}");
        assert!(text.ends_with("\n"));
    }
}
