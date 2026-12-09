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
