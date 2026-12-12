# Beds and wool

Beds work the way Minecraft players expect, so nobody has to learn them twice. Code: `terrane_core/src/bed.rs` (rules,
no game words), `orvale_core/src/beds.rs` (table, art, placement, lab), `bed_edits.rs` (world edits), `sleep.rs`
(sleep rules and pose), `save/bed_spawn.rs` (respawn file).

## Blocks

- 16 wool cubes (`white_wool` ... `pink_wool`), pattern `Wool` (knitted stitches, fluff flecks, seams toward
  blue-purple, never black). Hardness 0.8, Plant material (fast by hand, cloth sounds via the sound lane's name match).
- 16 beds, each 8 model states: facing (4) x half (foot, head). `<colour>_bed` is the item and the foot facing north.
  Fine-voxel models on the 16 grid: oak frame and legs, headboard with posts, pillow, quilted blanket with a turned-down
  band in the bed's colour. 9/16 tall, the body walks over them like a slab.

## Placing and breaking

- The foot goes in the clicked cell, the head one cell further in the direction the player looks (dominant axis).
- Both cells must be open (air or replaceable plants), have a floor and not overlap the player; otherwise nothing happens.
- Breaking either half removes the other in the same step and drops one bed item.

## Sleeping

- Right-click either half. Order of checks: too far (feet more than 3.5 blocks across or 2 up from both halves), obstructed (a solid
  block in or over the bed), not night (daylight above 0.30). Each refusal is a chat line.
- Every right-click that is not too far or obstructed sets the respawn point, also by day; "Respawn point set" shows when the point changes.
- Night: the camera eases down onto the pillow facing the foot, a slow breathing bob, "Move to get up". After 3 s of
  dozing the screen fades to deep blue-purple, the clock jumps to morning (first 5-minute step with daylight 0.55 or more
  before noon), and the sleeper stands beside the head half, facing away from the bed. Moving at any time before the
  fade finishes gets up early with no time skip.
- Wake cell: first open cell with a floor among head sides, foot sides, past the foot, past the head. None open: stand on
  the blanket.
- Death respawns at the bed's stand point. Breaking the bed clears `bed.txt`; the next death goes to the plaza.

## Recipes and sources

- Bed: 3 wool of one colour + 3 planks (Carpentry). Wool: 4 `orvale:wool` (fibre) -> white wool. Coloured wool: white
  wool + the colour's pigments (flowers, lapis, coal, gravel, dirt, saplings; table `recipe_sets::DYES`).
- `orvale:wool` comes from sheep: shears give 1 to 3 (it grows back as they graze), a kill drops 1 to 2 (`docs/game/CREATURES.md`). Bushes no longer drop it.

## Not yet

- Sheep and shearing, dye items, monsters stopping sleep, other players, beds in villages.

Sounds: lying down plays `BedLieDown`, waking plays `BedWake` (sound lane, #1051); wool and beds use the Cloth surface
by name.
