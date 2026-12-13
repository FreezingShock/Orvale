# Lantern light: fade in/out and far range (2026-12-07)

## Made
- `mesh.rs`: `lamp_far_on()` (TERRANE_LAMP_FAR, default on). `lamp_points` keeps lanterns from coarse LODs at cell centres.
- `render/mod.rs`: `LampFade`, a per-lantern fade keyed by rounded position. `pack_lamps` now takes the fade state and dt.
  Fade time 0.6 s, toggle TERRANE_LAMP_FADE (default on).
- `app/mod.rs`, `app/frame.rs`: `lamp_fade` field, passed `dt` on each frame.
- `shader.wgsl` (lamp_light) and `terrane_props/src/fine.wgsl` (prop_lamps): scale by the fade, stop at weight 0 not 0.5.
- Tests: four `lamp_fade_tests` in render/mod.rs. One bug found and fixed in the fade (a lantern already on was dimming each frame).

## Verified (how)
- `cargo test --release -p terrane_core`: 220 pass, 2 ignored.
- `cargo test --release -p terrane_app --no-default-features --lib`: 239 pass, 4 ignored (including the 4 new tests).
- `cargo check -p orvale_game -p orvale_launcher --locked` passes (after installing libasound2-dev on this box).
- `cargo fmt --all` applied.
- Lamp pack cost, CPU, 4000 lanterns, 200 frames, cloud Linux box (4 cores, release): 0.2 ms per frame. Not a before/after
  bench: the old pack had no fade state, so there is no same-machine old number yet.

## Not verified
- No GPU run and no capture. Headless here has no GPU, so the look of the fade, the far glow and whether far lanterns
  pop in visibly are unseen. This is the main gap.
- Far lanterns sit at cell centres (up to half a cell off); a far pool may sit slightly off its lantern.
- Fade key is the lantern's position rounded to a block. A lantern whose chunk changes LOD gets a fade out and a fade in
  rather than a carry-over; the crossfade is not seen.
- When more than 16 lanterns are in play, a fading-out lantern can lose its slot and snap.
- Clippy: `terrane_app` has warnings in mesh.rs (pre-existing lines, not mine); none on the new lines.
- Baked block light (TERRANE_BLOCK_LIGHT) does not fade or extend. Only per-pixel lantern light changed.

## Next
- PC GPU check: the existing lantern presets (lantern_lab, village_tavern, village_lamppost) and a night walk to a village
  from 60+ blocks away with TERRANE_LAMP_FAR on and off. Watch for pops at the 16-slot limit.
- Bench the old vs new pack on the same box (TERRANE_LAMP_FADE=0 is not the old code path; check out main for the old number).
- Extend the fade to the baked block light, and per-chunk light cache (block-light-bake next list).
