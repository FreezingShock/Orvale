# Light sources and night lighting overhaul (17 Dec 2026)

Thread "Overhaul light sources and night lighting" (Opus 5.5). Decision: `memory/decisions/2026/2026-12-17-baked-light-sources.md`.
Engine doc: `docs/engine/LIGHT.md`.

## Made

- Light levels per block: `terrane_core::block::mark_light(id, level)` (1 to 15), `light_level`, `MAX_LIGHT_LEVEL`,
  `LANTERN_LIGHT_LEVEL` (14). `mark_lamp_block` is now `mark_light(id, 14)`. `orvale_core::models::register_lights`
  marks every block table entry with a `light` value. Glow stone 15, lantern 14, lit furnace 13; lit candles 6/8/10/12
  (`candles::groups` now calls `mark_light` with `candles::light_level`).
- Baked flood-fill block light is the default (`TERRANE_BLOCK_LIGHT=0` for the old per-pixel path). The flood uses each
  source's own level; coarse rings use `light::flood_step` so a pool keeps its size in blocks. `World::wide_padded`
  returns `None` when no source lies inside the window, so dark chunks skip the flood.
- Greedy merged faces are split where the light varies (`mesh::split_lit`), then re-merged where four corners agree.
- Tinted vertices carry the level too (`mesh::tinted_lit`), so plain-colour faces get pools.
- Shading: `atmosphere.wgsl` `block_light` (ember, flame and core colours by level, additive, 0.85 a block, flicker
  `TERRANE_LIGHT_FLICKER`), used by terrain, water and props. Per-pixel `lamp_light` and `prop_lamps` use the same
  curve. Look bits BAKED 64 and FLICKER 128. Light strength 0.4 by day (was 0.2), 1 at night. Night ambient ~9% darker.
- Relight on edits: each finest lit chunk carries a light signature (`mesher::light_sig`, 64 hashes of cost and
  emission); the world thread relights neighbours only when a box of it changes (`worker::note_light_sig`).
- Stress lab: `TERRANE_LANTERN_LAB=stress`, preset `lantern_lab_stress` (256-lantern field, 64 packed lanterns, glow
  stone pillars, a closed cabin).

## Verified (and how)

- `cargo test --release -p terrane_core` (incl. boundaries), `-p terrane_app --no-default-features` (405 passed),
  `-p orvale_core` (1259 passed).
- Load bench, cloud box 4 cores, lavapipe, seed 7, preset spawn, two runs each: all_done 60.5/55.4 s per-pixel vs
  52.5/52.4 s baked; mesh span sums 15.0/15.2 s vs 14.0/13.2 s. Before the signature fix the baked path was +25-40%
  (the ~20 lit village chunks were re-meshed ~565 times in 100 s by the old "any edit near a source" relight).
- Quads over a spawn load: +6.2% with baked light (pool splits), 0 elsewhere.
- Captures (lavapipe): `/mnt/project-files/light-overhaul/` night and day before/after, stress A/B, candle lab.

## Not verified

- Real GPU cost (the +6% quads against the removed 16-lantern loop per pixel) and the look on a real monitor: PC GPU
  check after merge.
- Flicker in motion (captures are stills).

## Next

- PC GPU check: `lantern_lab_stress+h=22`, `lantern_lab+h=22`, `candle_lab+h=22` with `TERRANE_GPU_TIME=1`, A/B with
  `TERRANE_BLOCK_LIGHT=0`.
- Torches have no block yet: give one a `light: 14` table entry and it is a source.
- Coloured light (a tint per source) is not built; levels only.
