# Recipes: the one table, the grid, the Recipe Book and the viewer

Status: as of `main` at c7b50cf (10 Dec 2026). Facts checked by reading the code. Not seen on a GPU or a Mac.

Every recipe lives in one table. The Pack's 2 by 2 grid, the Workbench (the crafting window), the Hearthbook's Recipe Book
and its recipe viewer all read that table, so a recipe that works in one works in all of them.

## One table

- **The table:** `crates/orvale_core/src/gameplay/recipe.rs`, `all()`. Built once on first use, then kept.
  Order: gear recipes first (item order, from `data::ITEMS`), then the hand-written item recipes (`data::BLOCK_RECIPES`),
  then the families from `recipe_sets.rs`.
- **Keys are unique.** A test panics if two recipes take the same ingredient set (`recipe.rs`, around line 510). So two
  recipes can never be indistinguishable in the grid.
- **Every craft is all or nothing.** A short recipe, or a full bag, leaves the bag as it was. A craft takes exactly the
  recipe's counts and leaves the rest. Shift-click on the output crafts the most it can.
- **Readers:** the Pack grid (`crates/terrane_app/src/hud/craft.rs`, `hud/pack.rs`), the Workbench, the Recipe Book
  (`crates/orvale_core/src/hub/recipes.rs`) and the recipe viewer (see below).

## Recipe families: `recipe_sets.rs`

Families are built from the block tables, the way modded games fill out a block set:

- Every slab in `blocks::SLABS`, and a recipe that turns a slab back into its block.
- Every stair in `STAIR_BASES`.
- Every door in `DOORS`, and the fences in `FENCES`.
- Every plank makes sticks and a chest.
- Every log in `OTHER_LOGS` (six entries) makes the wood pickaxe, axe and shovel. Holding a log unlocks them, and every log
  drops sap (PR #883).

A new wood or stone added to those tables gets its recipes with no other change. A hand-written recipe with the same key
wins (the oak slab, for example). Retired blocks (`ids::RETIRED_BLOCKS`) get none.

## Unlocks

- A recipe unlocks when a material it uses is held or collected (`recipe::sync_unlocks`). Creative shows every recipe.
- Collection tiers can also unlock recipes (`Reward::Recipe`, see `COLLECTIONS_AND_CALENDAR.md`). No recipe reward is
  authored yet.
- The Recipe Book shows a locked recipe as "Unknown" with a line saying what reveals it (`hub/recipes.rs`).

## The grid: 13 cells

- `crates/orvale_core/src/gameplay/slots.rs`: `PACK_CELLS` = 4 (the Pack's 2 by 2 grid) and `BENCH_CELLS` = 9 (the
  Workbench's 3 by 3). `CELLS` = 13 in all.
- `slots::pack_cells` and `pack_cells_mut` give the 4 Pack cells. The grid cells are real slots: items leave the bag and
  return when the Pack closes.
- **Clicking a Recipe Book entry** fills the grid (shift fills the most): `fill_pack` in `hud/craft.rs` (around line 337).

## The Recipe Book (Hearthbook)

- **Data:** `crates/orvale_core/src/hub/recipes.rs`. Sorts `recipe::all()` by skill: Combat, Mining, Foraging, Farming,
  Fishing and Carpentry, plus General. A tool goes with the skill its action trains. Fishing has no recipe yet.
- **Ingredient sources:** each recipe says where each ingredient comes from (`source`). A test makes sure every ingredient
  has a source.
- **Drawing:** `crates/orvale_game/src/menu/book/`. The Recipe Book tile opens a search page.

## The recipe viewer (#869, #881)

- **Item pages** have Made, Used and Raw tabs. Ingredients are clickable. There is a trail with Back, stars
  (favourites are stored in the player file as `favourite <key>`), and a "To the Workbench" hand-off.
- **Left column:** the item card (a big icon, rarity pips, a skill chip and a generated summary). There is no per-item
  description text in the game, so the summary is generated.
- **Right-click in the Pack's book** opens the item's Hearthbook page (`Hud::book_jump`, set in `hud/craft.rs` around
  line 322).
- **Options search:** typing an item name lists recipes under "Recipes". Enter opens the book on that item
  (`crates/orvale_game/src/menu/recipe_hits.rs`, `Act::OpenBook`). Not offered on the title screen.
- **Survival lists only the items the player has met.** Recipes unlock once the Pack has synced them, so open the Pack
  once in a scripted run before you expect the recipe page to list anything.
- **Code:** `crates/orvale_core/src/hub/viewer.rs` (data) and `crates/orvale_game/src/menu/book/viewer.rs` (drawing).

## Checks

- `cargo test --release -p orvale_core` runs the recipe tests (including the same-ingredients test and the source test).
- Capture presets: `hud_book_recipes` and `hud_book_item_<name>`, with `+q=`, `+stars`, `+tab=` and `+card=`. Scripts:
  `recipe_viewer.input` and `options_search_recipe.input` (see `docs/workflow/scripted-input.md`).
- A recipe ingredient needs a drop or source before the recipe ships (`docs/kb/game/items-recipes-loot.md`).

## Not verified

- Ingots and alloys: a memory note says they come from a "metal forge" grid. I did not find that in code. `iron_bars` appears
  in the recipes in `data.rs`. Check before you write it down as fact.
- The furnace: `containers/mod.rs` has a Furnace block menu (see `FACES_AND_BLOCK_MENUS.md`). I did not check whether any
  recipe is made through it.
- Smelted materials that are not registered (for example `iron_ingot`) may hide their cards in the viewer. A note from the
  10 Dec session says so; not checked here.

## Next improvements

- Author the first recipe reward, or remove the variant until one exists.
- Check the viewer on the PC (GPU) and the Mac: the pages and the card animation.
- A real-mouse wheel test on the Hearthbook pages (the scripted wheel is an injected egui event, not a real one).
- Decide where ingots and alloys are made, then show that in the Recipe Book's sources.
