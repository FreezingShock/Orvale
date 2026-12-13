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

- Right-click either half. Order of checks: too far (feet more than 3.5 blocks across or 2 up from both halves),
  obstructed (a solid block in or over the bed), not night (daylight above 0.30). Each refusal is a chat line.
- Every right-click that is not too far or obstructed sets the respawn point, also by day; "Respawn point set" shows
  when the point changes.
- Night (Nate, 12 Dec: seamless, the dwarf shown and animated, the camera orbiting): the dwarf hops in and turns about
  its middle onto its back, head on the pillow (1 s), and the bed's quilt pulls up to its chin. It breathes, its head
  rolls slowly, its eyes shut. The camera pulls out from the player's view on an arc round the bed (never through the
  sleeper) and circles it at 0.22 rad/s, looking down, pulled in by walls. After 3.5 s of circling the screen fades to
  blue-purple (2 s), holds, the clock jumps to morning, the dark lifts on the dwarf still asleep (1.4 s), and it climbs
  out to stand beside the head half, facing away from the bed, while the camera glides back onto the player's own view.
- No teleport: when the climb out starts, the (unseen) body is already put on the wake cell and the figure and camera
  blend onto it, so control comes back exactly where the picture is. Moving at any time gets up at once (0.6 s);
  before the morning the night is unchanged and the view stays as it was.
- Wake cell: first open cell with a floor among head sides, foot sides, past the foot, past the head. None open: stand on
  the blanket.
- Death respawns at the bed's stand point. Breaking the bed clears `bed.txt`; the next death goes to the plaza.
- Code: timeline and figure `orvale_core::sleep` (`Sleep::figure`), quilt `beds::quilt`, camera
  `terrane_app/src/app/rest_cam.rs`, drawing `character.rs` (`sleeping_pose`, `draw_quilt`).

## Recipes and sources

- Bed: 3 wool of one colour + 3 planks (Carpentry). Wool: 4 `orvale:wool` (fibre) -> white wool. Coloured wool: white
  wool + the colour's pigments (flowers, lapis, coal, gravel, dirt, saplings; table `recipe_sets::DYES`).
- `orvale:wool` comes from sheep: shears give 1 to 3 (it grows back as they graze), a kill drops 1 to 2 (`docs/game/CREATURES.md`). Bushes no longer drop it.

## Not yet

- Sheep and shearing, dye items, monsters stopping sleep, other players, beds in villages.

Sounds: lying down plays `BedLieDown`, waking plays `BedWake` (sound lane, #1051); wool and beds use the Cloth surface
by name.
