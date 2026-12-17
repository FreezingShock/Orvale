# Info sidebar rework (17 Dec 2026)

## Made
- Section titles are the tooltips' centred `[ WORLD ]` divider (`hud_tip_bar::heading_divider`), replacing the left title and fading line.
- Value face: `ValueFace` in `info_side.rs` (Chakra Petch SemiBold default; Chakra, Spectral SemiBold, Spectral, Marcellus, Micro 5).
  Preset suffix `+font_<key>` or `ORVALE_SIDE_FONT=<key>`. All faces already bundled (SIL OFL), no new font files.
- Nate's answers: no new sections; roomy rows but narrower (plate fixed 196 wide, was the minimap column's width);
  word labels kept; "Sunset in" row removed; the season row reads the current season ("Autumn") with a season glyph
  (E09A bud, E09F sun, E09C leaf, E09E snowflake from the unused weather range) in the season colour and "N days left";
  one active quest.
- Quest bar: carved track, quarter ticks, moss-to-green gradient fill, bevel, bright leading edge, a light sweep when
  the count changes, gold when full. One mesh.
- Faster: counts ease in 0.3 s (was 0.7), quest read cached 0.25 s (was 0.5).
- Perf: settled rows are no longer cloned into the map each frame; `sprite::draw_mono` merges runs of same-colour cells
  (`TERRANE_SPRITE_RUNS=0` reverts); `heading_divider` draws its fading rule as one mesh (`TERRANE_DIVIDER_MESH=0` reverts).

## Verified (and how)
- Bench `cargo test --release -p orvale_game info_side_bench -- --ignored --nocapture` (headless egui, demo plate, 600 frames,
  cloud container): before 47.1 us run + 20.8 us tessellate, 9288 vertices; after ~39 us + ~14 us, 3148 vertices.
  The before plate had the sunset row, so it is not like for like; most of the vertex drop is the glyph runs.
- Captures of all six faces on lavapipe (`hud_info_side+font_<key>`), sheet in /mnt/project-files/info-sidebar/.
- `cargo test --release -p orvale_game info_side`: 7 pass.

## Not verified
- Real GPU look. Whether the run-merged glyphs are pixel-identical was judged by eye on lavapipe only.
- The season glyphs are a reading of unused glyphs; Nate has not confirmed them.

## Next
- Nate picks the value face; make it the default and drop the others if he wants.
- Pitfall: the game binary `terrane_app` is built by `-p orvale_game`, not `-p terrane_app`.
