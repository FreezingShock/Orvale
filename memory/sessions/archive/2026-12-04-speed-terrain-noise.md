# Speed up terrain noise (4 Dec 2026)

## Made
- `crates/terrane_core/src/terrain.rs`: the shore-height memo (`SHORE_HEIGHTS`, keyed by (x, z, seed)) hashes its keys with a
  small multiply-and-mix hasher (`MemoHasher`) instead of the standard library's SipHash. Same map, same clear-when-full
  rule, same values. Only the lookup cost changes.
- Nothing else changed. The noise functions in `noise.rs` are untouched.

## Verified
- `cargo run --release -p orvale --bin digest` before and after: seeds 7, 2026 and 1 give identical lines (checked on
  the base commit 3ec1eeb of main).
- `cargo test --release -p terrane_core`: 228 tests pass, including the boundary guard. `cargo fmt --all -- --check` clean.
- A scratch golden digest (not committed) over `value`, `fbm`, `perlin` on a 600 x 600 grid for six seeds, plus
  `Generator::columns` at levels 0 to 2 for seven by seven chunk sets on seeds 7, 2026 and 1, was identical before and after
  every experiment, including the ones that were dropped.
- Timing, `parbench 7 1` on the 4-core Linux container (noisy, two runs each): prepare 1.58 and 1.61 s before, 1.40 and
  1.55 s after, about 5 to 8 percent. Not measured on the PC or with more threads. Clippy shows the same warnings as main,
  all in `anim.rs`.

## Measured (scratch tools, not in the repo)
- Callgrind on level-0 generation of a 9 x 9 chunk area at all heights, seed 7 (instruction counts, inclusive):
  - `Generator::columns` 51%. Inside it, `Terrain::column_with` 32%, `Terrain::shape` 28%, `noise::value` 28%.
  - `base_parts` (the continents, hills and warp) 15%.
  - `Generator::build` self time 18%: the dense block fill, landmark cells and tree planting, not noise.
  - `Chunk::from_dense` 11%. The shore memo's SipHash was 6% on its own before this change.
- `noise::value` is bound by 64-bit multiplies: each call hashes four lattice corners and each hash does two 64-bit
  multiplies, so about 16 per call. That is the floor for a bit-identical result with this hash.
- Per-thread corner cache (1024 direct-mapped slots, about 95% hits on a column set): bit-identical, but no faster, with
  or without a cold miss path. Dropped. Lookup overhead matched the hashes it saved.
- Constant-corner experiment (timing only, wrong output): `columns` fell from about 1.06 to 0.59 ms per 32 x 32 set. That
  bounds what removing the hashing could give, roughly 40 percent, and a cache would not reach it.

## Not verified
- Windows and macOS builds: CI checks them. No visual change, so no captures.
- The PC's `parbench` run with the 22-thread numbers.

## Next
- The real noise lever is to compute each lattice corner once per 34 x 34 column set and pass the grid down through
  `Terrain::height`, `shape`, `base_parts` and `column_with`. Lattice cells at the low frequencies (0.0011 to 0.02) cover the
  whole set, so most calls would reuse one. Expect 25 to 35 percent of column time, not more. It touches `terrain.rs`
  heavily, so it needs its own thread and a freeze window.
- `perlin` (seabed) takes a `cos` and `sin` per lattice corner. Cache the gradient per cell, the same way.
- `Generator::build` and `Chunk::from_dense` cost more than noise. Their self time is outside this thread's files
  (`chunk.rs` and the dense fill in `gen.rs`); the next thread for generation should take them.
