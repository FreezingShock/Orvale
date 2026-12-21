# Flowers, dyes, dyed wool and carpets (13 Dec 2026)

Code: `orvale_core/src/dyes.rs` (the tables), `blocks::FLOWER_DEFS` and `CARPET_DEFS` (last ids), `gameplay/recipe_sets.rs`
(recipes), `sprites::bluebell` and `carpet_sprites`, `item_look` (dye pile model, plant sprites), `ground::plant_block`.

- Every wild flower is its own block and item now (before, five sprites broke as `flower_yellow`, six as `flower_blue`).
  `flower_yellow` is shown as Buttercup and `flower_blue` as Cornflower (`recipe::BLOCK_NAMES`); their ids are frozen.
- New flower: bluebell (forest and marsh flower patches). Biome flower mixes are otherwise unchanged.
- 16 dyes, `orvale:<colour>_dye`, one per wool colour. One flower makes 2 dyes (`dyes::FLOWER_YIELD`).
  - Direct: daisy_white white, yarrow light gray, daisy_pink pink, poppy and rose red, poppy_orange and marigold orange,
    buttercup and sunflower yellow, cornflower blue, aster and lavender purple, heather and foxglove magenta,
    clover lime, bluebell light blue, cactus green, coal black, mushroom brown.
  - Mixed (2 dyes made from 1 + 1): gray = black + white, light blue = blue + white, cyan = blue + green,
    purple = blue + red, magenta = purple + pink, orange = red + yellow.
- Wool: 1 white wool + 1 dye. Carpet: 2 wool -> 3 carpets (a flat walk-through mat, 1/10 block, woven pattern).
- Carpets are plant-type blocks (like the moss carpet): no collision, break at once, drop themselves.
- Old pigment recipes (gravel, dirt, lapis, saplings) are gone. Saves are not migrated (Nate, 8 Dec).
- Dye items are corked glass bottles full of the colour (`item_look::DYE_CONTAINER`; Nate picked bottles over pouches on
  13 Dec; the pouch model stays in `dye_container` as the other `DyeContainer`). The bluebell has five separate bells.
