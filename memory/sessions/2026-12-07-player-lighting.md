# Session: player and held-item lighting (7 Dec 2026)

## Made
- Figures, the first-person hand and held items (`actor.wgsl`, `fs_actor`) took sun and sky ambient only. Terrain
  (`shader.wgsl` `shade`) also takes the per-pixel lantern term `lamp_light`. The actor now adds the same term, so a
  hand or dwarf beside a lantern takes its warm light, as the walls do. It is never black: the ambient floor stays.
- Capture presets for the repro: `night_indoor_block`, `night_door_block` (cottage, night), and a `+night` part on
  any preset (sets 23:00 in `sky.rs`, full night in `capture.rs` `night_of`). `hand_hold_block+night` is the plaza
  repro with the held cobble.
- `app/frame.rs`: `night_*_block` presets hold a cobble block, as `hand_hold_block` does.

## Verified (and how)
- Headless capture on Xvfb with lavapipe (software Vulkan), seed 7, `TERRANE_CAPTURE=preset:hand_hold_block+night`:
  before and after saved in /mnt/project-files/player-lighting/ (before_hand_block_night.png, after_hand_block_night.png).
  The arm is slightly brighter after, but that spot has no lantern near it, so the change is small there.
- `cargo fmt --all -- --check` clean; `cargo test --release -p terrane_core`: 328 passed, 0 failed.

## Not verified
- The lantern-lit indoor case (the reported bug) is not shown in a capture: the hand did not draw in the cottage
  presets on lavapipe, and no dwarf stands in those views. The fix is by code reading. Needs a PC look.
- The held cobble block was not visible in the night captures (before or after). Not explained yet.
- Nothing seen on a real GPU. Headless captures only.
- Sound and gameplay were not touched.

## Next
- A night indoor capture with a visible hand and a dwarf beside a lantern, before and after.
- Find why the held block is not drawn at night.
