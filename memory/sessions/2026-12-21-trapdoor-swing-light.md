# 2026-12-21 Turning trapdoor went dark at night

## Made
- Cause: a swinging door, gate or trapdoor (`app/swings.rs` -> `actor.wgsl` PROP kind) was lit with `lamp_light` only: the 16 nearest lanterns, one wall test from the cell centre. The standing shape is a prop in terrane_props and takes the BAKED block light of its cell (fine.wgsl `blight`). So beside a candle, glow stone or a lantern past the 16 slots, or with a wall in the way, the turning trapdoor went dark for the turn, then jumped back.
- Fix: `Swing.light` (terrane_core) per cell row, filled in `door_edits::take_swings` with the same flood fill the mesher runs (`light::flood_n` over a 33-cell window). It rides in the PROP kind above the sides (`actor.rs prop_kind`, 64 * (level+1)), and `actor.wgsl` uses `block_light` when it is baked and LOOK_BAKED is on, else the old lantern path.
- Script: docs/workflow/input-scripts/trapdoor_swing_light.input.

## Verified
- terrane_core tests and `cargo build --release -p terrane_app` on Linux.

## Not verified
- Real GPU look (see the PR for the PC run).

## Next
- PC check: mid-swing shots match rest shots at night beside a lantern; doors and gates too.

## Follow-up (script)
- The lab script now stands the lantern 2 cells from the trapdoor (x 510 and 512) and views both from (511.5, 181, 504.8), pitch -0.5. The PC retry with pitch -1.2 saw only sky; a pose copied from lantern_place.input places on the floor. Not run yet: confirm `trapdoor_light_1_rest_closed` shows both on the platform floor before reading the swing shots.

## Follow-up (barn script)
- `trapdoor_swing_light_barn.input`: Garden great barn south porch at night, shutter trapdoors beside the window and a hanging lantern (Nate's screenshots). Pose found with `DIM=garden VIEW=3 tools/snap.sh`; ran headless here (software GL, 1 s a frame, so its 60/120/200 ms shots are NOT timed): entry passes, `expect dimension 1` passes, framing matches Nate's shot and the aim hits an oak trapdoor. Final GPU look still needs the PC run.
- Wall vs floor: both go through `door_edits::take_swings` and the same `Swing.light` path; the old lantern-only path was the same for both, so no separate wall bug found.
