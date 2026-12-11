# Session: make stairs walkable up (11 Dec 2026)

## Made
- Found why a body could not climb a stair from rest: `step_up` in `crates/terrane_core/src/player.rs` required the
  horizontal gain to exceed 1e-4 in squared distance. One frame's gain from rest is about 5 mm, so it failed. The gate is
  now 1e-9. Walking into a stair from a standstill now climbs it.
- Stair collision was already per state: `orvale_core::stairs::collision_rule` builds the boxes from the same `boxes()` the
  voxels use. Added tests that all 8 states give two boxes (slab plus step) and that the straight, diagonal and inner
  corner climbs reach the top.
- Added `docs/workflow/input-scripts/stairs_walk_up.input` (stair lab, walk into a west-facing stair).
- Updated `docs/game/STAIRS.md`.

## Verified (and how)
- `cargo test --release -p terrane_core`: 284 passed, 0 failed (includes the existing step-up tests).
- `cargo test --release -p orvale_core --test stair_walk`: 4 passed. The straight-stair test fails with the old gate
  (body stops at x 5.7, y 11) and passes with the fix.
- `cargo build --release -p orvale_game -p orvale_launcher --locked` on Linux: passes (after `sh tools/setup_linux.sh`).
- `cargo fmt --all` applied.

## Not verified
- The scripted check `stairs_walk_up.input` has not passed. Under xvfb on this cloud box the game ran at about 2 fps, and
  the body's walk distance differed between runs (1.4 and 11 blocks), so the PASS/FAIL result means nothing yet.
- No GPU or Mac run. Corner stairs were tested in the engine only, not in the game's stair lab.
- Stair look and feel in play: not seen.

## Next
- Run `stairs_walk_up.input` on the PC (through the GPU queue thread, one job at a time) and record PASS or FAIL.
- Walk-down and corner shapes in the stair lab (outer corners at z 6..8) need their own script lines.
- Step-up for other landing shapes (slabs, fences) was not touched.
