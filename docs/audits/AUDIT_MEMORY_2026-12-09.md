# Memory audit, 9 Dec 2026

Scope: RAM and GPU memory of the game (lane: memory and leaks). This page records what was measured and what is still
unmeasured. It does not describe the current state after later merges.

## What was measured

Tool: `TERRANE_MEM_LOG=<path>` (new in `crates/terrane_app/src/mem_log.rs`). One line about every two seconds with:
process resident memory, chunks in the world and their bytes, the mesh queue, chunk-pool pages and entries, the pool's
GPU buffer bytes and the part holding live meshes, and the generator's column-set and tree-cell caches.

Headless run on the cloud box (4 cores, lavapipe software GPU, `TERRANE_MEMORY_MB=4096`, `preset:fps_ram`), last line:

| Part | Value |
| --- | --- |
| Process resident memory | 1244 MB |
| Chunks held by the world (CPU) | 3644 chunks, 22.2 MB |
| Generator column sets | 1239 sets, 38.7 MB (estimate) |
| Generator tree cells | 63,671 cells, 2.4 MB (estimate) |
| Chunk pool GPU buffers | 8 pages, 260.2 MB |
| Chunk pool live meshes | 1315 entries, 253.6 MB of vertex ranges |

Read: about 97% of the pool's buffers hold live meshes, so the pool is not wasting space right now. The meshes
(vertex data, 16 bytes a vertex) are the largest known part. Chunk data and caches together are about 63 MB. About
900 MB of the resident figure is not in any counted part. On this box that is most likely lavapipe and the driver,
which are not in the game's own allocations; this is not yet confirmed.

## Candidates, in order of size

1. **Vertex data in the pool (about 250 MB here).** Each page is 2^21 vertices at 16 bytes (32 MB). Pages are never
   freed, so memory only grows to the peak. Biggest lever: a smaller vertex format, which is a render change and needs
   a GPU check. Leaves are the biggest share of quads (see `AUDIT_RENDER_2026-12-08.md`, `rendering-perf.md`).
2. **Unexplained resident memory (about 900 MB here).** Needs the same log on Nate's PC (private bytes). Do not cut
   anything on this until that number is in.
3. **Column-set cache (about 39 MB at the cap of 2048 sets).** Capped, so not a leak. A smaller `Column` would cut it.
4. **Chunk data (about 22 MB).** Small. Not worth cutting.
5. **Tree cells (about 2 MB at the 65,536 cap).** Small.

## Not a leak

No growth without bound was seen in the 17-second run. Column sets and tree cells sit under their caps, and chunk
bytes follow the view. A longer flight on the PC is needed to confirm the plateau (the coordinator's note: about
1.7 GB private bytes over a 335 s flight).

## Not verified

- Nothing on Nate's PC yet. Every number above is from the Linux cloud box with a software GPU. Not GPU-only.
- The 335 s flight plateau on the PC is not reproduced here.
- The effect of any cut is not measured yet.

## Next

- PC run with `TERRANE_MEM_LOG` on main (through the coordinator's queue), same flight script, same seed, to split the
  1.7 GB into pool, chunk, cache and the rest.
- Then pick one cut from the list above, measured before and after in its PR.

## PC run of #789 (coordinator, 9 Dec, seed 7, about 345 s flight, 4096 MB budget)

Last log line: rss 1,302 MB, 8,652 chunks, chunk memory 35.3 MB, pool 292.8 MB of GPU buffers (107.2 MB live),
column sets 63.8 MB, tree 2.0 MB. Private bytes 5 MB at start, 1,486 MB at 30 s, 1,697 MB at 170 s, 1,743 MB at 331 s.
Whole-GPU memory rose from 1,677 to about 2,080 MiB and then held.

Reading: the counted parts on the PC add up to about 440 MB (pool buffers, chunks, caches). About 1.3 GB of resident
memory is not counted. The app creates only three textures (depth, shadow map and the seed-reveal backdrop) and 19
buffer sites in total, and all of them are small at this resolution. So the uncounted memory is not GPU resources the
app creates directly.

Candidates, not yet proven:
- Heap memory freed but not returned to the OS. On the Linux box, `MALLOC_MMAP_THRESHOLD_=131072` with
  `MALLOC_TRIM_THRESHOLD_=65536` lowered resident memory from 1,233 MB to 1,022 MB on the same capture (one run each,
  so noisy). `MALLOC_ARENA_MAX=1` gave 1,184 MB. This is a Linux result; Windows allocates differently.
- Driver and wgpu staging memory for `queue.write_buffer` (one copy per uploaded chunk).
- CPU copies of mesh data in flight between the mesher and the pool.

Tried and dropped: halving the pool page to 16 MB (2^20 vertices). On the headless run it gave the same live use
(253.6 MB) with more pages (264.5 MB allocated), so it is not a cut. The slack on the PC (107 of 293 MB live) is more
likely holes between chunks inside pages than unused tails of pages; that is not yet measured.

Next experiment: log the allocator's in-use bytes next to resident bytes (glibc `mallinfo2` on Linux; no equivalent
yet on Windows), then run the PC once with the same flight. If in-use is near the counted total, the rest is retained
allocator memory, and the cut is in how large per-frame buffers are reused.

## Heap counter (added after the PC run)

`TERRANE_MEM_LOG` now reports the program's own heap: `heap_live_mb` (bytes the program holds now) and
`heap_peak_mb` (the most it has held), from a counting global allocator (`mem_log.rs`). It counts on every OS.
On Windows the line also gives `os_private_mb` (committed private bytes, Task Manager's "Commit") and `os_working_mb`
(the working set), from `K32GetProcessMemoryInfo`.

Headless run (Linux, same capture as above, 12 s): rss 1,062 MB; heap live 252 MB; heap peak 457 MB; pool GPU 260 MB.

Reading: heap live is about 252 MB, so about 200 MB of the resident figure is heap the program has freed but not
returned to the OS (peak minus live, from transient spikes), and the rest is driver memory on this software GPU.
The 252 MB of live heap is not yet broken down; it is larger than the chunk data (22 MB) and the caches (39 MB), so
something else holds it: candidates are the mesh batches being built, the sprite and icon bake, and the world's
region data. That breakdown is the next measurement.

Windows: the code path type-checks for `x86_64-pc-windows-gnu` (`cargo check`). It is not linked or run there.
The counter test checks the counts on Linux only. Overhead of the counter (two atomic adds per allocation) is not
measured.

## PC run 2 (coordinator, 9 Dec, #789 at 2ab2cdb, 345 s flight)

Last line: rss 1,333 MB, os private 1,774 MB, working set 1,333 MB, heap live 893.9 MB, heap peak 924.4 MB,
pool 292.8 MB of GPU buffers (107.3 MB live), column sets 63.8 MB, tree 2.0 MB, chunk memory 35.3 MB.
Private bytes climbed 5 MB, 1,711 MB at 165 s, 1,774 MB at 330 s.

Reading: the heap is the big part. About 894 MB is live heap, and only about 100 MB of it is in a counted part.
Outside the heap there is about 880 MB of private memory (driver and GPU mappings), which is harder to cut from our side.

## Named heap: dhat run (headless, Linux)

Built with `cargo build --release -p orvale_game --features heap-profile` (dhat, opt-in; the default build is unchanged).
dhat writes `dhat-heap.json` when the game quits. Bytes alive at the peak, by allocation site (headless, capture preset):

| Bytes at peak | Site |
| --- | --- |
| 221 MB | `mesh::expand` (mesher output: 16-byte vertices, 6 per quad), inside `mesher::build_one` |
| 45 MB | `GenCache::put_columns` (column sets kept in memory) |
| 23 MB | `Chunk::from_dense` (chunk data) |
| 21 MB | `Generator::columns` (column sets) |
| 18 MB | `region::encode` (encoded chunks for the cache) |
| 13 MB | `water::water_vertices` (water verts) |
| 13 MB | `mesher::build_one` (other mesh data) |
| 13 MB | `rivernet::cell` (river data) |
| 6 MB each | map tile images (`MapStore::put`), hash tables for rivers and heights |

Reading: the largest single item is the expanded mesh held before upload. The world thread sends meshed chunks to the
app over an unbounded `mpsc::channel` (`worker.rs`, `world_tx`/`from_world`). The app takes a limited number of
messages a frame (48 minimum), so meshes can wait in that channel holding their full vertex data. That is the first
cut to test: give the mesh results a bound (the world waits for the app to take the previous batch), measured before
and after. It changes when chunks appear, so it needs the streaming checks and a PC GPU check.

Also counted: map images are capped (192 + 256 + 160 tiles, 256 KB each, so up to about 160 MB with GPU copies).

## Not verified

- The dhat numbers are headless (software GPU, 4 cores). The PC heap has to be named by a PC `heap-profile` run.
- The channel backlog is the likely cause of the 221 MB, not yet proven by a log of the channel's length.

## Named next: the generation cache (headless, dhat)

Two of the named sites come from `gencache.rs`, the disk cache of generated chunks and column sets:
- `GenCache::put_columns` (45 MB at peak) and `region::encode` (18 MB) hold the encoded column sets and chunks of the
  regions kept in memory.
- Memory is capped by region count (`LOADED_CAP = 48`), not by bytes. A region holds up to 64 chunk records plus its
  column records, so the cap can allow tens of megabytes whatever the sizes are.

Candidate cut: cap the loaded regions by bytes. A miss reloads the region from disk, so output does not change; the
cost is more disk reads, so it must be benched before and after on the PC (the load times) before it lands. Not done
yet.

## 11 Dec: what holds the pool (cloud box, 4 cores, lavapipe, seed 7, `preset:fps_ram`, `TERRANE_MEMORY_MB=4096`)

New log fields `pool_leaf_mb` and `pool_lod_mb`; `pool_gpu_mb` now counts each page's fringe buffer too.
Last line: rss 1,562 MB, heap live 211 MB (peak 275), chunks 24 MB, columns 39 MB, 15 pool pages, 1,368 entries,
pool buffers 568 MB (the 9 Dec figure of 260 MB left the fringe buffers out and was before the leaf and blend work),
live meshes 480 MB.

- **Leaves are 382 of the 480 MB (80%).** Level 0 is 354 MB; levels 1 to 4 together are only 125 MB.
- The fringe buffer (blend on) adds about 5.6 MB per page, 85 MB here, sized for every vertex of the page.
- Counted CPU heap is now small (211 MB live); the 9 Dec 221 MB `mesh::expand` peak is bounded by `MESH_BACKLOG`.
- On a Mac the pool is unified memory, so these ~570 MB count against the 8 GB.

Not done: the cuts that matter are the leaf vertex data (6 vertices a quad; 4 plus an index buffer would save a third,
about 160 MB here, but touches the mesher, culler and shaders and needs a GPU check) and fewer leaf quads at level 0.
Page release after a flight is not measurable here (the software renderer barely moves). Not seen on a GPU.
