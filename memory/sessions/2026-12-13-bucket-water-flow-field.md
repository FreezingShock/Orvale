# 2026-12-13 Bucket water and flow field

## Made
- Poured water (bucket) is a body of its own: `mesh::pour_water` marks it (`POURED_BIT`), gives it Minecraft-style corner
  heights and a per-corner way down the water-level gradient; the shader drops the contact line and cascade on it and keeps
  at least about three blocks of water optical depth. Scooping takes sources only.
- Flow streaks follow one field: per-corner angle (red byte) blended by the GPU, lanes snapped to 32 world-space directions,
  so they are parallel within a direction and never cross. Generated rivers use it too.
- Toggles: `TERRANE_WATER_FIELD=off` (old look, both parts), `TERRANE_WATER_POUR=off` (shapes only). Capture aid
  `TERRANE_CAPTURE_POUR`, presets `pour_*`, input script `water_pour_field.input`. Docs: WATER.md "Poured water and the flow field".
- Three mesher tests (marked and own levels, one direction of flow, plain sources untouched).

## Verified (and how)
- `cargo test -p terrane_core` passes (347 tests + the new ones), release build of orvale_game on Linux.
- Lavapipe captures before/after (toggle off vs on, same binary) in /mnt/project-files/water-pour-field/: the old bucket
  look is a milky white blob, the new one is blue water with streaks running outward from the source; the river pose shows
  consistent streaks.

## Not verified
- Not on a real GPU (PC or Mac). No bench: lavapipe timings mean nothing for the shader. The mesher pass runs only on
  finest-level chunks that hold a flow block; the shader adds one lane evaluation per flowing pixel (two inside a 3 degree
  band between lane directions). Needs a PC bench of water_mouth, shelf_high and a pour with FIELD on and off.
- No true "lowest point" rule change: fluid.rs already runs toward drops within 4 cells; infinite-source (two sources make a
  third) is not built.
- Moving water over several levels (a pour down a slope) was not captured; heights come from the same column rule.

## Next
- PC bench and look check; Mac check.
- Decide on infinite-source rule and bucket-from-flow behaviour (now: source only).
- Streak width close up is chunky (1/8 block lanes); thinner near the eye if Nate wants.
