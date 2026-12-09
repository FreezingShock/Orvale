# Map summary edge smoothing (9 Dec 2026)

## Made
- `raster` now calls `raster_scaled(.., k)`: every pixel size (cell, lift, shade band) scales with k. Output at k=1 is unchanged.
- `raster_smooth`: draws at 2x (512 px) and averages 2 x 2 down to the 256 px tile. Used for coarse summaries only: `raster_summaries` (core), the app's summary branches (`image`, prefetch) and the stress harness.
- Level-0 tiles and `TERRANE_MAP_SUMMARY` default (off) are unchanged.
- Test `smooth_keeps_the_picture_and_is_opaque`; `tile_timings` bench prints the smoothed cost.

## Verified (and how)
- `cargo test -p terrane_core`: 264 passed, 2 ignored (boundary guard included).
- `cargo fmt --all -- --check` passes.
- Bench (release, cloud box, 4 cores, synthetic terrain, 144 level-0 tiles): raster 3.03 ms per tile; raster_smooth 8.85 ms per tile (2.9x). Coarse summaries cost about 2.9x more to draw cold. Summaries are off by default.
- `summary_pictures` ran and wrote /tmp/summary_L1..L3.png. Synthetic terrain is noisy, so this shows no real edge quality.

## Not verified
- Whether the smoothed summary looks better than the stair-stepped one at zoom 2 and 3: needs the PC by-eye check (summary on vs off, after this and #790 are on main).
- The 2.9x cost is on the cloud box only. Measure on the PC with TERRANE_MAP_LOG.

## Next
- PC: summary on vs off at zoom 2 and 3. If it looks right, flip TERRANE_MAP_SUMMARY's default in a small separate change.
