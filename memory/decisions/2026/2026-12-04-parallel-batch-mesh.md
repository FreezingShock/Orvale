# Decision: chunks are meshed in batches on several threads, from one shared prepared world

Status: Decided (4 Dec 2026, thread "Speed up world loading").

## Decisions
- **The world thread keeps its role.** It still owns the save file, the disk cache and the edits. Each batch of
  up to 32 chunks is prepared on the world thread, then meshed in parallel, then sent in order.
- **No per-thread worlds.** One `Generator` (it is `Sync`) serves every thread, so columns are not computed
  once per thread. Threads read through `Shared`, which holds references only.
- **Edits are read from the world's memory map**, loaded by `prepare`, never from the save file on a worker.
- **Reads are prepared once per batch.** Each chunk and its neighbours are in memory or generated once per batch,
  so there is no duplicate generation across threads.
- **Thread count = logical cores - 2, clamped to 1..6.** Chosen by reading; not measured on the PC.
- **Output is order-independent of threads.** Checked: 1, 2 and 4 threads give the same faces, and a tiny budget
  (everything re-made) gives the same meshes.

**Why:** generation and meshing were one thread. On four cores this gives 3.5x on the core bench.
**How to apply:** new per-chunk work (sprite props, glass) goes in `mesher::build_one`, reads through `Shared`,
and returns its data in `Built`. Anything that writes to the world or the cache stays on the world thread.
