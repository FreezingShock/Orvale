# 2026-11-30: grass tufts across the block, merged-face vertex counts (thread `claude/project-thread-dhnibq`)

## Made
- Grass (tall, short, dry) rebuilt as a 3 x 3 spread of jittered tufts, each a fan of blades leaning outward, plus a
  few lone blades, over the whole 10 x 10 face. Blades use three colour bands (dark foot, mid, light tip) instead of a
  per-voxel gradient. Wheat is a 48% field of stalks in two bands with a gold ear and awn.
- `Canvas::flat()`: no brightness jitter for these plants, so runs of one colour merge in `fine::mesh_greedy`.
- The budget test and the sheet renderer now count `mesh_greedy`, the mesh `Library` actually stores. `names.txt` lists
  full and half vertex counts per sprite.
- Result: tall grass 3,174 / 648, short 2,148 / 342, dry 2,748 / 570, wheat 2,940 / 504 vertices (full / half).

## Verified
- `cargo test --release -p orvale`: 18 pass. Looked at the sheet.

## Not verified
- Not seen in the game. No before and after count on the old 62%-wheat, which broke the naive budget (6,444).
- Not done: skipping the ground-facing faces (it would change `fine::mesh` counts that `tests/fine.rs` asserts),
  indexed quads, packed vertices and a far-detail stalk thinning. The last three are `terrane_props` or `Library` work.

## Next
- Props thread: indexed quads, 8-byte vertices, half the stalks in the far band.
