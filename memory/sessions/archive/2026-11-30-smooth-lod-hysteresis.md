# 2026-11-30: LOD hysteresis (thread "Smooth LOD pop-in and pop-out")

Made
- `lod::Hold`: ring centres are kept until the camera is half a chunk of that level past the ring's edge.
  Centres stay even, so the nesting in `lod::rings` is unchanged. `lod::select` is the same as before
  (it now calls the shared `snapped` and `rings` functions).
- `main.rs` worker: `hold.select(...)` replaces `lod::select(...)` in the dirty path (2 lines, the only app change).
- `lod.rs` tests: `hold_matches_select_on_its_first_frame`, `jitter_across_a_boundary_keeps_the_rings`,
  `ring_moves_once_the_camera_leaves_the_band`, `hold_keeps_rings_nested_on_a_random_walk`.
- `memory/decisions/2026/2026-11-30-lod-transitions.md`: geomorphing rejected for voxels; dither crossfade chosen and assigned here.

Verified
- `cargo test --release -p terrane_core`: all pass (22 unit tests in lod and the rest, including `lod_rings_nest_without_overlap_or_gaps`).
- `cargo fmt --all -- --check`: clean. `cargo clippy --release -p terrane_core --all-targets`: no warnings in lod.rs.
- `cargo build --release -p terrane_app` on Linux: builds.

Not verified
- Not run on a GPU, not seen in the game. No visual change is intended, so no capture preset is added. Ring timing changes only.
- Not measured: how many fewer ring rebuilds happen while walking across a boundary. The jitter test checks that the rings do not move, not the bench time.
- Hysteresis reduces churn at boundaries. It does not remove the visible pop when a ring does change; that is the dither crossfade, still to do.

Next
- Dither crossfade (appear and unload) after the main.rs split merges: fade value per chunk, complementary screen-door mask in `shader.wgsl`, coarse ring drawn under the fine ring across the band in `lod::select`. Owned by this thread.
