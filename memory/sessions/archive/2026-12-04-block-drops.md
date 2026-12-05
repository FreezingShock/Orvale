# Breaking drops the block, items fly to the player

## Made
- `gameplay::loot::material_for_block`: a trunk still gives a log and a leaf still gives a sapling (its loot table,
  now by the leaf material, so every leaf kind gives it). Any other block that can be put down drops itself, in its own
  name. Air and water drop nothing.
- `hud::Hud::pick_up`: a drop within `ATTRACT_RANGE` (2.5 blocks across, 2 up or down) starts a flight after its
  0.6 s delay. The flight takes `FLY_TIME` (0.35 s) on a curve that speeds up into the player's centre and arcs
  0.7 blocks high. The item goes into the bag on arrival. A full bag turns it away, and it waits 1 s before it flies
  again. `PICKUP_RANGE` is gone.
- `hud::model::colour`: a block item is drawn in its block's colour, not iron grey.
- Tests: breaking stone drops stone; a drop two blocks away flies on an arc and is taken on arrival; a full bag turns a
  flying drop away.

## Verified
- `cargo test --release -p orvale`: all pass (162).
- `cargo test --release -p terrane_app`: all pass (122).
- `cargo test --release -p terrane_core`: all pass. `--test boundaries`: passes.
- `cargo fmt --all -- --check`: clean. Clippy: 45 warnings, same as before, none in the files this touches.

## Not verified
- Not seen running. Flight, arc and colour have not been looked at in a window or on the PC's GPU.
- The attraction range, flight time and arc height are my picks, not tuned by eye.
- Depends on PR #240 (placing), which has not merged at the time of writing. Its commit is in this branch's history.

## Next
- Look at the flight in the game: range, time and arc height may need tuning.
- Leaves now give the sapling table for every leaf kind, not just the five legacy ones. Check that the new leaf blocks
  are meant to drop saplings.
