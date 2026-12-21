# Stones, sands and walls

Status: 15 Dec 2026 (thread "Expand and refine stone families"). Compiled and unit-tested; the pixel art was painted
with the CPU twin (`terrane_core::art_paint`) and checked in mockups, **not yet seen on a GPU**.

## Families

| Family | Blocks (each has slab, stair, wall unless noted) |
| --- | --- |
| Stone | stone, cobble, mossy cobble, dark stone (reworked), stone brick (bevelled), mossy stone brick (new), chiselled stone |
| Granite | granite (now reddish), polished granite |
| Andesite | andesite, polished andesite |
| Diorite | diorite, polished diorite |
| Basalt (new) | basalt (columns), smooth basalt |
| Deepslate (new) | deepslate (strata), smooth deepslate, deepslate tiles, deepslate bricks |
| Tuff (new) | tuff, polished tuff, tuff bricks |
| Gravel (new) | gravel (no slab/stair/wall as before), gravel bricks |
| Sand | sand (new dune pattern, no stairs), sandstone, smooth sandstone, sandstone tiles, sandstone bricks |
| Red sand (new) | red sand (slab only, like sand), red sandstone, smooth red sandstone, red sandstone tiles, red sandstone bricks |
| Others | slate (reworked plates), calcite, brick, dark brick, tile |

Chain: stone brick + mossy cobble -> 2 mossy stone brick. Deepslate -> smooth deepslate -> deepslate bricks -> deepslate tiles, four for four. Same for sandstone and tuff
(tuff -> polished tuff -> tuff bricks; red sandstone -> smooth -> bricks -> tiles), basalt -> smooth basalt, gravel -> gravel bricks. Slab 3 -> 6, stair 6 -> 4,
wall 5 -> 6 as before (`gameplay/recipe_sets.rs`).

## Patterns added (art.rs, art_paint.rs, shader.wgsl; numbers 36-50)

Polished (outline, lit bevel, three-scale blotches, veins, flecks), Tile (8x8 tiles), TileSmall (4x4, deepslate tiles),
Columns (basalt), Strata (deepslate sides), Crag (dark stone, deepslate top), Slate, PebbleBrick (gravel bricks),
Dune (sand), SandTop (sandstone top: carved rim), Tuff, PolishedTuff (inner carved panel), Granite, BevelBrick and
MossyBrick (16x8 bevelled bricks; on a side the upper course is one big brick and the lower course two). Test `shader_has_every_pattern`
checks the numbers; the CPU and shader code must be changed together.

## Walls

A wall has a post only at an end, a corner, a junction or a diagonal. In a straight run (two opposite arms, nothing
stacked above) there is no post and the arms run through the cell as one wall (`carpentry::post_prop`). Post 8 voxels
wide with a 10-wide cap, a bevelled top (lit rim, groove, panel) and a plinth foot; arms 6 wide with a capstone whose top
has the same rim, groove and a joint every eight voxels, and a plinth; ashlar courses (8 long, 4 tall, running bond).
Arm colours follow position in the cell, so arms either side of a post-less cell paint identical voxels.

## Not done / open

- Basalt, deepslate and tuff are not generated in the world yet (underground is parked); they are creative-menu items
  and the Hearthbook says so.
- Red sand is not generated in the world either (no mesa biome).
- Preview: `TERRANE_STONE_LAB=1` with preset `stone_lab` (row0 to row5); `bin/stonesheet` dumps painted faces for mockups.
- Wall collision is the old 0.6 x 1.5 box.
