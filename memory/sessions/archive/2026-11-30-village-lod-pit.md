# 2026-11-30: village LOD glitch and sunken plaza (branch `claude/project-thread-ncf6fo`)

Made
- `Kind::blend_flat` (spawn plaza 1.4, others 1.0) and `terrain` blend: the plaza is exactly its height out to 56
  blocks, then bends back over the ramp.
- `terrain::village_top`: the paving covers that circle, not a square of 48 blocks.
- `gen::landmark_cell`: the spawn plaza's coarse cells take the topmost village block in their cube, so walls, roofs
  and paving survive at levels 1 to 3. Level 0 is unchanged.
- `village::HEIGHT` (20): the tallest village block is 18 above ground; the coarse scan stops there.
- Tests in `tests/core.rs`: `spawn_pad_is_flat_inside_its_circle`, `village_survives_every_level_of_detail`,
  `village_has_no_block_above_its_height_bound`. The paving test now checks cells that hold only paving.
- `bin/lodsheet.rs`: per-level oblique render from generator chunks (`[seed] [folder] [level] [half-width]`).
- `docs/game/VILLAGE.md` and `PITFALLS.md` updated.

Verified
- Probe before the fix: inside the old square, seed 2 had 922 of 9409 columns more than 2 blocks off the plaza
  height, seed 2026 had 271. After: all five seeds are exactly flat inside the circle (test).
- `cargo test -p terrane_core`: all pass. `cargo fmt --all -- --check`: clean.
- `cargo clippy -p terrane_core --all-targets -D warnings`: clean except the pre-existing `map_or` in `plan.rs`
  (`unnecessary_map_or`), which is not from this change.
- `lodsheet` renders at levels 0, 2 and 3 on seeds 2 and 2026: houses, roofs and the well show; no square pit.

Not verified
- The user's screenshot was not reproduced on its own seed (not known). Real renderer not run: no window, no GPU.
- `terrane_app` was not built here. The change does not touch its API.
- Village trees and hedges are still off (far-level rule still needed).
- Seed 2 spawns on a snow biome, so the plaza is white, not autumn. Not changed here.
