# 2026-11-30: bench render budget counters, roadmap S2 (thread `claude/project-thread-nqdv4e`)

## Made
- `crates/terrane_core/src/bin/bench.rs`: after the timed meshing, prints quads per list (solid, cutout, glass,
  water), vertices (6 per quad) and bytes (16 per vertex, as `expand` writes), for the whole view, the per-chunk
  mean and the five heaviest chunks. The timed paths are unchanged.
- `crates/terrane_core/tests/budget.rs`: fails if any foliage sprite template, at full or half detail, has more
  than 6,000 vertices. Two tints are checked.
- `cutout` and `glass` print 0: `Mesh` has no such lists until S1 and S3. When they merge, add the two fields to
  the `Counts` fill in `bench.rs`.

## Verified
- `cargo test --release -p terrane_core`: all pass, including the new test.
- `cargo fmt --all` clean; no clippy warnings from the two new files.
- `cargo run --release -p terrane_core --bin bench -- 7` (Linux container, so timings are not the PC's):
  ```
  generate (no cache)       2744 chunks  1.531 s
  mesh_seams                2744 chunks  3.632 s
  view total  solid 835627  cutout 0  glass 0  water 74331 | 909958 quads  5459748 vertices  83.31 MiB
  mean per chunk            solid 304 water 27 | 331 quads  1986 vertices  0.03 MiB
  heaviest chunk (L1 -4,1,7) 3199 quads  19194 vertices  0.29 MiB
  ```

## Not verified
- Not run on the PC or Mac. `terrane_app` untouched, so not built here.
- The budget test covers foliage sprites only: they are the only fine-voxel templates in `terrane_core`. Props in
  `terrane_props` or `crates/orvale` need the same check when they exist (S6).
