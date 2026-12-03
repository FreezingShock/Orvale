# Refine terrane_core: clippy, a corrupt-file abort, generation speed

## Made
- **Corrupt save/cache header no longer aborts.** `region::decode` pre-allocated `Vec::with_capacity(words)` from a
  4-byte header, so a damaged file asked for up to 32 GB and killed the process. It now refuses a header whose
  word count the remaining bytes cannot hold (each 10-byte run holds at most 65535 words). Valid data is unaffected.
- **Clippy on terrane_core: 2 warnings to 0.** `plan.rs` `map_or(true, ..)` became `is_none_or`; `bench.rs` had a
  needless `..Counts::default()`. PITFALLS.md said 23 warnings in gen.rs, plan.rs, lod.rs; that was stale.
- **Generation about 30% faster, output unchanged.**
  - `noise.rs`: `floor` on the default x86-64 target is a software libm call (about 15% of generation). `floor_split`
    uses a truncating cast for |x| < 2^23 and the library call otherwise. Same values, including NaN and huge inputs.
  - `terrain.rs`: the sea-floor relief noise is skipped where its fade is exactly 0 (above sea + 7); the tree stand
    noise (`wood`, `grove`) is computed only in biomes that plant trees, and not at all for ocean.
  - `plan.rs`: `trail_distance_within(x, z, 12)` skips the wander noise for points more than 12 + 44 blocks from every
    trail. The wander moves a point at most 42.4 blocks, so `shape` gets the same answer (it only compares below 12).
- **Duplication removed in gen.rs:** `window_low` (the 3x3 minimum, written twice), `put_columns` (cache insert,
  written twice), `in_chunk` (bounds check written twice in `plant_trees`). Fixed a doc comment that sat on the wrong fn.
- **New tests** (in `tests/`, not in `src/`, so the chunk cache key is not touched):
  - `salt.rs`: every `pub const` in `src/salt.rs` is unique. Parses the source, so new salts are covered automatically.
  - `noise.rs`: value, fbm, perlin stay in 0..=1; hash is deterministic; seeds differ; smoothstep clamps.
  - `codec.rs`: every truncation of a chunk decodes to None or a full chunk; a corrupt header is refused; tiny inputs refused.

## Verified
- `cargo test --release -p terrane_core`: all pass (before and after).
- `cargo test --release --workspace`: all pass, exit 0 (terrane_app, orvale, terrane_ui and the rest).
- `cargo check --release -p terrane_app`: builds. Only warning in the workspace is a dead-code `blade` in
  `crates/orvale/src/sprites.rs`, not terrane_core and not touched here.
- `cargo clippy --release -p terrane_core --all-targets`: 0 warnings (was 2).
- `cargo fmt -p terrane_core -- --check`: clean.
- Determinism fingerprint (scratch crate outside the repo, not committed). For seeds 7, 2026, 2, 8, 21 and two camera
  positions (5145 chunks each): the generated blocks, every column's height/low/top/biome/tree density/grass, and every
  mesh list (quads, cutout, inner, glass, water, water corners, faces). Original and changed code give the same
  combined hash, `53376610f188cb75`.
- Bench, seed 7, same machine (4 cores, noisy): `generate` 2.751 s before, 1.855 s and 1.917 s after.
  `mesh_seams` 4.637 s before, 4.458 s and 3.953 s after. Mesh time falls only because it also generates neighbours.
- Corrupt header probe: the old code aborts with a capacity-overflow allocation failure; the new code returns None.

## Not verified
- Not run on Windows or macOS. CI does that. Not run as a window; this change has no visual effect and the fingerprint
  shows the world is identical, so no capture preset is needed.
- Not profiled after the change. Callgrind on the old code (generation) says `fbm` is about 42% of generation, with
  `floor` next. The mesher (`mesh_padded_opts`) is about 25% of meshing time and was not changed.

## Next
- The mesher. `mesh_padded_opts` zeroes four 1024-entry mask arrays for every voxel, and calls `pidx` for six neighbours.
  Rewriting it is a separate PR, and the fingerprint above is the check for it.
- `shore_height` memo uses the default SipHash. A cheap hasher would save a few percent. Not done.
- `cell_is_dry` is called per palm block; it could be cached per column.
