# Far forest: cheap tests before the beach check (levels 3 and 4)

Thread: "Speed up launch, menus and play" (performance audit, first PR). Start: main c9f59b6.

## Made
- `gen.rs` `far_carpet`: the beach check (`cell_is_dry`, cell x cell height samples) now runs after the
  tree-roll, sea-level and landmark tests instead of before them. Every test is a pure function of
  (seed, x, z), so the answer is the same; only the number of height calls changes.
- Why: a level-4 chunk spent 58% of its generation in `noise::value`, and almost all of that came from
  `cell_is_dry`, which was asked for every beach column even when the column could never hold a far tree.

## Verified
- Digest (FNV over every chunk's dense blocks, `profgen` scratch tool, the view of radius 6 and 5 levels,
  player camera at origin): seeds 7, 2026 and 1 identical before and after (bd5e1e76e008a6ae,
  cd2ed40c96dfb1a5, 59d35c83b9914085).
- `cargo test --release -p terrane_core`: all pass (152 unit tests plus integration). `--test boundaries` passes.
- `cargo fmt --all -- --check`: clean.
- Clippy: 4 warnings, all in `anim.rs` and present before this change (see PITFALLS).
- Generation per chunk, cold cache, Linux box, 4 cores, seed 7 (`profgen`, single thread):
  level 3 1.29 to 0.71 ms, level 4 5.17 to 1.28 ms (before/after, same run of the tool).
- `parbench 7 1,2,4`, seed 7, 3,056 chunks, 4 logical cores, Linux box (not the PC):
  1 thread total 3.398 s to 2.693 s (prepare 2.437 to 1.648 s), 4 threads 0.934 s to 0.723 s.
  The mesh column moved 0.96 to 1.04 s with no mesh code changed, so the run-to-run noise is about 10%.
- `bench 7` per-level build cost (generate and mesh, one thread): level 4 5.67 to 1.90 ms per chunk.

## Not verified
- Not run on the PC. The PC's `parbench` (22 to 24 threads) and a settled frame log on a plant preset are
  still needed. This box has 4 cores, so the thread numbers above say nothing about 16 or 22 threads.
- Not seen running. No window was opened, so no capture was checked.

## Found, not done (next)
- Level 4 is still about 1.3 ms of generation per chunk. The remaining cost is `Generator::columns` (1156 height
  calls per footprint, 1.2 ms a column set) and `Terrain::shape` inside `trail_distance_within`.
- Clippy warnings in `anim.rs` (lines 461 and 651) are still open.
