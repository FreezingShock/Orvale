# Map: tall trees in the half-tilt view (2026-12-07)

## Made
- `LEAF_RISE` (10 blocks): foliage columns lift at most this far, instead of the full `MAX_RISE` (48).
- Foliage columns draw no south face, so a canopy's underside is open air, not a leaf-coloured wall.
- Unit test `a_tall_canopy_lifts_a_little_and_draws_no_wall` in `crates/terrane_core/src/map.rs`.

## Verified (and how)
- `cargo test --release -p terrane_core --lib map`: 14 passed, including the new test.
- `cargo fmt --all` clean. Clippy: one warning in `plan.rs`, already present on main, not touched.

## Not verified
- No screenshot of a real tall tree after the change. Headless xvfb capture of a seed with a tall tree is still to do.
- Stacked-disc look on the PC/Mac is not confirmed. The fix is from reading the raster code and the reported screenshot.
- Trunks are not separate columns (the cell holds the top solid block only), so a tree reads as its canopy in the map.

## Next
- Screenshot a tall-tree preset (headless) before and after and attach it to the PR.
- Chunk-latency on the map is a separate PR (worker.rs feed path). Coordinate with the streaming thread first.
