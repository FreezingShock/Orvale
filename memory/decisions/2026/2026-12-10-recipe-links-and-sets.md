# Recipe links, recipe families and the forge

Status: decided (10 Dec 2026, thread "Connect recipe book to crafting and add recipes"; Nate asked to connect the
recipe book and the craftable list and to add many more recipes, modded style).

## Decisions

- **One list, built once.** `recipe::list()` is built on first use (`OnceLock`): gear recipes, then
  `data::BLOCK_RECIPES`, then the families from `gameplay/recipe_sets.rs`. `recipe::all()` copies it. The Pack's
  Recipe Book, the Workbench, the Hearthbook Recipe Book and the recipe viewer all read it.
- **Families from the block tables.** Every slab (3 blocks to 6), every slab back to its block (2 to 1), every stair
  (6 to 4), every door (6 planks and a stick to 3), and sticks and a chest from every plank come from `SLABS`,
  `TERRAIN_SLABS`, `TERRAIN2_SLABS`, `STAIR_BASES`, `DOORS` and `FENCES`. A new wood or stone in those tables gets its
  recipes with no other change. A hand-written recipe with the same key or the same ingredients wins.
- **Every log makes the wood tools** (Nate, 10 Dec). The wood pickaxe, axe and shovel each have a second recipe per
  log (birch, spruce, maple, acacia, willow, palm) with that log in place of oak. Holding the log unlocks them
  (`sync_unlocks`). Every log, standing or lying, gives sap one break in four, as the oak trunk did. Sword and hoe
  already take sticks, which every plank makes.
- **No two recipes take the same ingredients.** The grid is shapeless, so identical sets can never be told apart
  (wood sword and wood shovel were identical, and so were each pickaxe and hoe). Swords and hoes now take sticks where
  they took logs. A test guards it.
- **The forge.** Iron Ingot and Gold Ingot are registered. There is no furnace menu yet, so every metal of the ore chain
  is also made at the grid with its fuel as an ingredient: bars + coal to an ingot, then the alloys in the plan's order
  (`docs/plans/ore-progression.md`). The furnace tables in `smelting.rs` now use real keys (bars, lapis lazuli, gem
  dust, coal) and a test checks every key is registered. When the furnace menu lands, the grid versions can go.
- **Iron tier stays on Iron Bars.** Iron tools asked for the `iron_ore` block, which nothing drops (ore gives bars), so
  they could not be made. They take `orvale:iron_bars`, as iron armour and the bucket do.
- **Links.** Right-click a recipe in the Pack's Recipe Book: the Pack turns to the Hearthbook on that item's page
  (`Hud::book_jump`). A crafting card in the viewer has "Fill Pack grid" beside "To the Workbench": it fills the Pack's
  2 by 2 grid (shift: the most), opens the crafting window and turns back to the gear face
  (`terrane_app::hud::craft::fill_pack`, shared with the window's own click).
