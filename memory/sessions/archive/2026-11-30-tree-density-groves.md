# Trees: more of them, thick woods, groves and open glades

## Made
- `terrain.rs`: tree density now comes from two slow noise fields. `wood` (thick woods) and `grove` (scattered groves in meadow).
  - Forest: 0.60 + 0.35 x wood.
  - Autumn: 0.20 + 0.65 x wood, so open glades show between thick woods (Nathan wanted contrast).
  - Pine forest: 0.80 + 0.15 x wood.
  - Meadow: 0.12 + 0.40 x grove. Snow: 0.20.
- `MAX_TREE_DENSITY` (0.95) is now the planting gate in `gen.rs`, replacing the hard 0.85.
- Far leaf carpet (levels 3+) now respects the landmark clearing (`tree_allowed`), as near trees already did.
  Without this the denser pine woods reached the spawn paving at level 3.

## Verified
- `cargo test --release -p terrane_core`: 12 pass in `core.rs`, including `spawn_view_is_clear_and_the_paving_shows_at_every_level`.
- `cargo build --release -p terrane_app` builds.
- Mean tree density over a 2048x2048 area (seeds 7, 42, 2026), before to after: 0.217 to 0.257, 0.105 to 0.179, 0.233 to 0.259.
- Bench, seed 7: generation 1.02 s on main, 0.94 s here (noise run to noise). Meshing about 6% slower (more leaves).
- `villagesheet` seed 7: spawn clearing intact; trees thin past the clearing edge.

## Not verified
- Not seen running in the game. The contrast between woods, groves and glades is judged on the offline village render only.
- Foam is not touched: it lives in `water.wgsl` and belongs to the water thread.

## Next
1. Nathan looks at woods vs glades in the game once the capture mode is on main.
