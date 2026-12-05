# One recipe list for the grid, the crafting window and the Recipe Book (2026-12-04)

Status: Decided. Thread "Make crafting recipes work", Nathan's pick 2 from the coordinator's list.

- **One list.** `gameplay/recipe.rs` is the only place a recipe is read. Gear recipes are each `ItemDef.recipe`
  (unchanged); item recipes are `data::BLOCK_RECIPES`. `recipe::all()` joins them. The Pack's 2 by 2 grid
  (`recipe::from_grid`), the crafting window (`recipe::matching`) and the Hearthbook's Recipe Book all read it.
- **Item recipes make a block or a material** (`Makes::Items`). Gear keeps `Makes::Gear`. A craft is all or nothing:
  the ingredients come out, the result goes in, and a full bag leaves everything as it was.
- **Starter item recipes:** Plank (1 oak log to 4 planks), Stick (2 planks to 4 sticks; `stick` is a new material,
  Oak family, Common), Glass (2 sand to 2), Brick (4 clay to 4), Chiselled Stone (2 stone to 2), Lantern (1 glass and
  2 sticks to 1). These are placeholders for the balance pass.
- **Sap and gem dust now drop in play.** Before this, nothing in the world gave either, so the oak axe, the cloak,
  the charm and every reforge were uncraftable without the demo bag. `loot::bonus_for_block` adds a second drop:
  a trunk gives sap one break in four, and glow stone gives gem dust one in three. Both are chosen from the cell,
  so the same block always gives the same answer. The main drop (log, or the block itself) is unchanged.
- **Tools are not defined here.** The tools thread owns tool items. Any `ItemDef` with a non-empty `recipe` appears
  in the Pack, the window and the Recipe Book with no further change. Ids in use: `stick`, `plank`.
- **Block items get a name in tooltips.** `tip::content` returned nothing for a block stack (only materials had
  rows), so a crafted plank showed no tooltip. A block now shows its name, from `recipe::kind_name`.
- **The crafting window scrolls.** Nine recipes do not fit its 380 point height, so the list scrolls with the wheel
  and is clipped to its box. Rows outside the box are not clickable.

## Why
- A recipe is only real if its ingredients can be got. The gear chain was written before its sap and gem dust had
  a source, so the one path the player could take to a craft did not exist.

## Revisit when
- The balance pass sets the sap and gem dust rates, the recipe counts and the sprites (chiselled stone and glass
  use stand-in icons).
- Stations: the Workbench and a furnace for brick and glass are not built, so every recipe is available anywhere.
