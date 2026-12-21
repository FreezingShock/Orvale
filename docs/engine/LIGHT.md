# Light sources and block light

How light sources light the world (light overhaul, 17 Dec 2026). Sun, moon, sky, fog and the post pass are in
`docs/kb/rendering/pipeline.md`; this page is the light that blocks give off.

## Registering a light source

One call, in `terrane_core::block`:

- `mark_light(id, level)`: block `id` gives off `level`, 1 (a faint glow) to 15 (the brightest). 0 makes it dark again.
  Each state of a model block is its own id, so a candle with one wick and one with four are two ids with two levels.
- `light_level(id)`: the level, 0 for most blocks. `is_lamp(id)` is `light_level(id) > 0` (a bit per id, for fast scans).
- `mark_lamp_block(id)` is kept for old callers: it is `mark_light(id, 14)`, the lantern's level.

A game that keeps a block table with a light column (`registry::BlockDef::light`) marks every entry with a level in one
loop at start-up, so a new light source needs only its table line.

Levels in use: glow stone 15, lantern 14, lit furnace 13. Lit candles (1 to 4 wicks) are 6, 8, 10 and 12 (`orvale_core::candles::light_level`, marked in `candles::groups`).

## How the light spreads: the flood fill

`terrane_core::light::flood_n` spreads each source's level through a window of blocks: one level less per step into air,
water or glass, `LEAF_COST` (2) per step into leaves, and nothing through an opaque block. So:

- **Any number of sources** light the world: the cost is per chunk with a source in reach, not per source on screen.
- **Walls stop light.** A lantern behind a wall lights nothing on the far side; light goes round corners through gaps.
- **Sources close together do not add up.** Each cell keeps the brightest level that reaches it, so a table of 64
  lanterns is as bright as one lantern next to you, and a crowd of candles can never wash a room out.
- **Deterministic.** The fill depends only on the blocks, never on load order.

The finest level floods a window of the chunk plus `REACH` (14) cells of each of its 26 neighbours
(`World::wide_padded`), so light crosses chunk borders. A chunk with no source in the 27 chunks gets no light array at
all (`None`) and costs what it did before block light. Coarse levels flood their own padding with each step costing
`cell()` levels (`flood_step`), so a pool keeps its size in blocks.

## From levels to pixels

- The mesher bakes the level at each face corner (the mean of the four air cells touching it) into the vertex: art-mode
  vertices in green's bits 1-4, tint-mode (biome ground, leaf cards) in red's bits 0-1 and green's bits 1-2
  (`mesh::by_id`, `mesh::tinted_lit`).
- Greedy-merged faces only carry four corners, so `mesh::split_lit` splits a merged face into cells where its light is not
  the same everywhere. Faces with even light stay merged.
- The shader adds the light (`atmosphere.wgsl` `block_light`): warm, never a tint. Colour by level, from a deep ember at the
  edge of a pool through flame orange to a golden core; 0.85 of the light is left per block. `g.env.x` scales it by
  time of day (1 at night, 0.4 by day, `app/frame.rs`).
- A slow, gentle flicker (`light_flicker`, about 4%) snapped to the 1/16 texel grid. `TERRANE_LIGHT_FLICKER=0` turns it off.
- Props (fine voxels) take the level at their cell (`terrane_props::tag`); a light source's own model takes 5 levels less,
  so a lantern's frame reads as metal beside its flame. Water takes the level in four steps.
- Figures (players, creatures, the hand, chest lids) have no baked light: they take 16 light sources per pixel
  (`shader.wgsl` `lamp_light`), each at its own level (a candle 6, a lantern 14), with the same level curve and colours,
  so they match the ground they stand on. The 16 are the strongest at the camera: level less distance.

## Edits

Placing or breaking a block can change the light around it. Each finest lit chunk carries a light signature
(`mesher.rs` `light_sig`): one hash per 8x8x8 box of every cell's step cost and emission. The world thread keeps the last
signature of each chunk (`worker.rs` `note_light_sig`). An edit meshes only the chunks that draw the block, as before;
when that mesh comes back with a box whose hash changed (a wall built or opened, a source placed, broken or lit), the
chunks within `REACH` of that box mesh again on the next pass. Edits the light cannot see (a crop growing, a block
swapped for one that passes light the same way) relight nothing. The first version relit every chunk around any edit
near a source, and a busy village re-meshed its ~20 lit chunks hundreds of times in two minutes.

## Switches and checks

- `TERRANE_BLOCK_LIGHT=0`: the per-pixel lantern path of the 16 nearest lanterns lights the terrain instead (no baked
  pools outside authored zones). For an A/B.
- `TERRANE_LIGHT_FLICKER=0`: no flicker.
- Capture: `TERRANE_LANTERN_LAB=stress` with preset `lantern_lab_stress` (a 256-lantern field, 64 packed lanterns,
  glow stone, a closed cabin with a hearth), next to the lantern lab (`lantern_lab`).
