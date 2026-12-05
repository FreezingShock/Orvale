# Tree LODs: canopies stay solid, trunks stay under the crown

## Made
- `crates/terrane_core/src/gen.rs` `plant_trees`: coarse cells (level 1 and 2) get a per-chunk `over` layer.
  A leaf takes a cell over wood in it; wood only where no leaf reaches. The layer merges into air at the end.
  Level 0 path unchanged. See `memory/decisions/2026/2026-11-30-coarse-canopy-leaves-win.md`.
- `cargo fmt` clean.

## Verified
- `cargo test --release -p terrane_core`: all suites pass (18 in the lib, 16 in `core.rs`, including
  `far_levels_draw_the_near_canopy`).
- `cargo build --release -p terrane_core --bins`: builds. Offline renders on seed 7, forest patch at chunk x 2,
  z -6, before and after from a clean worktree of the pre-change commit (`treesheet`, `lodsheet` at level 2 with
  half-width 200).
  - Level 1 (`treesheet_forest_lod1.png`): fewer dark trunk spots in the canopy. Some remain at the canopy base
    and at the front edge, and pale birch trunks still show. The canopy is fuller, but not perfectly solid.
  - Level 2 (`lodsheet` seed 7): the dark and pale speckles inside the autumn and green canopies are mostly gone.
  - Level 0 is byte-identical before and after.
- Correction: an earlier note in this log said the level 1 canopy matched level 0 after the change. That render was
  made by a stale binary and was really the pre-change output. The comparison above replaces it.
- Probe (temporary test, not committed), 6x6 chunks at levels 0 to 2, seeds 7, 42, 2026. Wood cells at level 1 /
  level 2 for seed 7: 16859 / 23027 before, 4820 / 2441 after. Leaf cells: 6963 / 9655 before, 7531 / 11781 after.
  Wood with a leaf above and below and air beside it (trunk seen through the canopy): seed 7 level 1 6 before,
  1 after; level 2 19 before, 0 after; seed 42 level 2 5 before, 0 after; seed 2026 level 2 5 before, 0 after.
- Bench, seed 7 (same machine, two runs each side): generate 7.07 s before-vs-after 6.86 s, i.e. noise. Mesh
  9.46 s vs 9.25 s. Total quads 826k after vs 837k before.

## Not verified
- Not seen in the game. No GPU in this container, so no capture-mode PNG from the app. The check is the offline
  `treesheet` and `lodsheet` render and the probe above.
- No new capture preset. A pose for the seed 7 forest at chunk (2, -6) could not be checked without a GPU.
  The PC should run `far_view` and look at the forest rings.
- Water was not touched. The far-water fix belongs to the other thread. Nathan's note that water unrenders and sand shows
  below it is not fixed here.

## Next
1. PC: capture `far_view` and a forest close-up at mid distance; confirm the canopy is solid at levels 1 and 2.
2. If the canopy now looks too round at level 2, try an "any leaf" threshold only at level 2 (it is a one-line change).
3. Add a capture preset for the forest at level 1 once its pose is checked on the PC.
