# 2026-12-07 flat blocks: roses, wheat and glass get art

## Made
- Listed every block whose art entry is flat. Leaves, water and the plant ids 58-65 already have their own drawing;
  rose and wheat were plain cubes, glass was a plain tinted pane.
- Rose and wheat are now `plant(...)` entries (cross shape, walk-through, instabreak), so they draw as fine-voxel
  sprites through the prop layer. New `rose` sprite: a small bush, three stems, paired leaves, two layered blooms and
  a bud. Wheat uses the existing `wheat` sprite.
- Glass: `fs_glass` draws a pale 1-pixel rim per block and two diagonal glints on the 16-per-block grid, faded by
  pixel size.
- Capture preset `village_flowers` (close on the south-east flower bed, seed 7).

## Verified (and how)
- cargo test terrane_core and orvale_core pass (sprite count 50 -> 51, catalogue `rose` shared block/prop).
- Headless captures (software renderer), seed 7: `village_flowers` shows the rose bushes; `village_windows` before/after
  shows the glass rim and glints; `spawn_top` shows the pink cubes gone from the plaza ring.

## Not verified
- Real GPU look and perf (PC GPU check after merge). Roses vanish beyond the finest ring like other ground plants.

- Follow-up: flower beds moved to (5..7, 15..16) and (-18..-16, 1..2), open grass for seeds 0-39 (the old spots lay
  across a winding road); roses grow only in turf; the cairn planter's ring inside the kerb is a turf strip.
  Test `roses_stand_in_grass_only` (24 seeds).

## Next
- Nothing open from this pass.
