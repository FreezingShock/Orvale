# Chunk fill and word packing (4 Dec 2026)

## Made
- `crates/terrane_core/src/gen.rs` (`Generator::build`): the block fill now runs one layer (one height) at a time, and
  reads the per-column values from flat arrays, so the inner loop is plain selects. Before, it did a branchy chain per
  block with a strided write for each block. The blocks are the same: each block depends only on its column and its height.
- `crates/terrane_core/src/chunk.rs` (`Chunk::from_dense`): packs one 64-bit word at a time. The old loop did a run-time
  division (`i / per`) for every block. The bits land in the same places.

## Verified
- `cargo run --release -p orvale --bin digest` (seeds 7, 2026 and 1) is identical to the base.
- `cargo test --release -p terrane_core`: 232 pass, boundary guard included. `cargo fmt --all -- --check` clean. Clippy
  shows the same warnings as main, all in `anim.rs`.
- Instruction count (callgrind, not wall time) on level-0 generation of a 9 by 9 chunk area at every height, seed 7:
  2.124 billion before this change, 1.848 billion after (-13 percent). Packing alone was -1.3 percent; the fill was the rest.
- Wall time, the same run, four repeats each: median 0.151 s before the fill change, 0.134 s after (about 11 percent),
  on a noisy 4-core Linux container. Not measured on the PC.

## Tried and reverted (not in the repo)
- A lattice window per column set: each noise field read by a column set was worked out once over the set's footprint, and
  `value` read its four corners from it. Output was bit-identical (golden digests of noise and of level 0 to 2 columns).
  Coverage was good: 3.76 million reads from the window, 252 misses. Instruction count did not fall (2.130 billion
  against 2.124). A read costs about as much as the four hashes it replaces, because index arithmetic and bounds checks
  take the saving back. Lesson: reusing lattice corners does not pay in this code. The per-call work around the hash is
  as large as the hash.
- Constant-corner experiment (timing only, wrong output): removing the hashing cut instructions by 17 percent. That is the
  ceiling for any corner reuse.
- A per-column cache of the village road wobble (`crates/orvale/src/village.rs`, `path_edge`): measured at 13,924 calls over
  9,090 distinct columns on the same run. Not worth a PR. An earlier note here blamed the village for about 600,000 direct
  noise calls. That was wrong: those calls are the terrain's own noise (each `value` call is direct when no window is
  used).

## Not verified
- The PC's timing.
- Windows and macOS builds beyond CI.

## Next
- `Generator::build` still has landmark cell loops and tree planting (`plant_trees`). Those are the next non-noise costs.
- `perlin` (seabed) takes a `cos` and `sin` per corner. A table per cell would remove them.
- libm `sin`, `cos` and `atan2` together take about 4 percent. Find their callers before touching them.
