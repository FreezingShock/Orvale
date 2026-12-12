# Items, recipes, loot, rarity and item models (game rules)

## Purpose

What the player holds and makes: materials (what blocks turn into), gear (tools, armour, accessories) with prefixes, the
recipes that turn bag contents into more items, what a broken block gives, how an item is named, coloured and modelled.
Everything here is pure data and rules in `crates/orvale_core/src/gameplay/` plus `item_look.rs`. The app draws it.

## Key files and entry points

- `gameplay/item.rs`: `Material` (a material with its family, its name key, its rarity), gear layers (tools, armour,
  accessories), `Stack` as used by recipes (`("orvale:oak_log", 8)`).
- `gameplay/data.rs`: the starter content as `const` tables: `MATERIALS`, the stats, the items, the reforge prefixes and the
  yields. Adding a row is enough for a new item that uses an effect that exists (module doc).
- `gameplay/recipe.rs`: `Recipe` (`output`, `ready(bag)`), `all()`, `gear()`, `matching(query)` (the crafting window's
  search), `from_grid(cells, bag)` (what the Pack's 2 by 2 grid makes), `craft(recipe, inventory)` (takes the ingredients,
  puts the output in the bag; `Result` error if short), `kind_name`. The Pack, the crafting window and the Hearthbook's
  Recipe Book read the same list.
- `gameplay/recipe_sets.rs`: the recipe families built from the block tables (slabs, slab to block, stairs, doors, sticks and
  chests for every plank). `recipe::list()` builds gear + `BLOCK_RECIPES` + these once. No two recipes may share an
  ingredient set (the grid is shapeless). Decision 2026-12-10-recipe-links-and-sets.
- `gameplay/smelting.rs`: furnace smelts, alloys and fuels. There is no furnace menu in play yet (10 Dec), so the recipe
  viewer shows these as Furnace cards and the grid makes the same metals with coal (`BLOCK_RECIPES`, "The forge").
- `gameplay/loot.rs`: `material_for_block(block, cell)`, `bonus_for_block(block, cell)` (a second, rarer drop). Any block
  that can be put down and has no table drops itself, as an item in its own name. A trunk gives a log, leaves may give
  a sapling.
- `gameplay/inventory.rs`: the bag and hotbar (`Stack`, `Inventory`, the nine hotbar keys, `Hotbar`). The bag is 36 slots:
  hotbar keys 0 to 8, then storage 9 to 35 (project notes; confirm in `inventory.rs`).
- `gameplay/slots.rs`: the rules for moving a stack between slots (bag, hotbar, gear slots, the 2 by 2 grid, whose cells
  are real slots that hold items). `apply`, `pick`, `place_held`, `shift_move` (Minecraft's shift-click), `return_grid`.
  Pure; the HUD asks what a drop may do. Crafting from the grid: `recipe::craft_cells`; the Recipe Book fills it with
  `recipe::fill_cells`; recipes unlock through `recipe::sync_unlocks` (decision 2026-12-08-real-crafting-grid).
- `gameplay/rarity.rs`: `MATERIAL_RARITY` (a row for every material, checked by a test), the name colour and glow.
- `gameplay/tip.rs`: the tooltip text. `gameplay/kind.rs`: the caps footer (a material is a BLOCK, a tool names its job,
  armour its piece, an accessory is a CHARM).
- `gameplay/reforge.rs`: prefixes. A reforge pays a cost and rerolls the one prefix by weight.
- `gameplay/enchant.rs`: enchants (`ENCHANTS`), the table (`table_rows`, `apply`), the anvil (`combine`), the Enchanting
  skill's XP (`Enchanting`, on `Profile`) and the tooltip lines. Gear holds them in `Gear::enchants`. Design: `docs/game/ENCHANTING.md`.
- `gameplay/rng.rs`: `Rng`, SplitMix64. Seeded, cloneable, so a drop or a reforge replays exactly.
- `gameplay/effect.rs`: what a numeric effect changes. A new kind of effect needs a variant here and a line in `Modifiers::apply`.
- `item_look.rs` (about 1,150 lines): one model per item (flat-coloured boxes on a grid), used for the icon, the drop, and
  the held item. Blocks, armour and trinkets are drawn here.
- `item_forge.rs`: the forge style for tools, swords and materials. Pixel patterns per tier, eight metal swatches, and
  material shapes (ingots, bars, gems, lumps, dust piles), all fine voxels a sixteenth of a unit. `item_look` calls it.
  Style rules: `memory/decisions/2026/2026-12-07-item-forge-style.md`.
- `catalog.rs`: every named thing in one list with its kind and an `orvale:<name>` id.

## Data flow

Break a block (`breaking`, see `breaking-modes-mining.md`) -> `loot` picks the drop -> `Stack` into the bag (or a dropped
`Drop` on the ground, from the HUD). Craft: a recipe's ingredients are checked against the bag (`ready`), taken out
(`craft`), and the output goes in. Equip: `Profile::equip` moves a gear stack into a slot; `pipeline::derive` reads the gear.

## Invariants and gotchas

- A recipe is only real if each ingredient has a drop source in `loot.rs` or a press. Check before adding one, and check it
  in a real run (`docs/pitfalls/items-and-recipes.md`, 4 Dec).
- Ids are namespaced (`orvale:`). Saves and recipes use the same keys (decision 2026-12-05 literal rename).
- Rarity: every material needs a `MATERIAL_RARITY` row; a test fails without one.
- Stacks do not show a count in the tooltip. Counts are in the slot.
- Item models: the icon, the drop and the held model come from one model. A change to `item_look.rs` changes all three.
- Recipes and the Recipe Book must agree. One list, read in three places.
- The "Allow cheats" setting gates the chat commands that create items (project notes; confirm in `commands.rs`).
- The `gameplay` module doc refers to the stat-gear loop doc (removed with PR #95), which is not in the repository. The stat and gear
  design now lives in `memory/decisions/2026/2026-12-05-skill-stat-model.md`.

## Performance mechanisms and toggles

- Tables are `const` slices. Lookups by key are small scans; the bag is 36 slots.
- Item models are built once per item and shared; `drop_mesh` returns an `Rc` (app side).
- Random rolls are seeded and cheap (SplitMix64).

## How to test

- `cargo test --release -p orvale_core` runs the item, recipe, rarity, tip, loot and slot tests (find them with
  `grep -rn "#\[test\]" crates/orvale_core/src/gameplay`).
- Look: the presets `hud_chat_box`, `hud_drops_close`, `hud_tip_tool`, `hand_hold_axe` and `dwarf_hold`. Check every new
  item in its icon, its drop and its hand.

## Related decisions

- `memory/decisions/2026/2026-12-03-gameplay-core-model.md`: the data model and interpretations.
- `memory/decisions/2026/2026-12-04-block-items.md`: blocks are items in the bag.
- `memory/decisions/2026/2026-12-04-crafting-recipes.md`: one recipe list.
- `memory/decisions/2026/2026-12-04-item-models.md`, `2026-12-04-item-rarity-and-tooltips.md`
- `memory/decisions/2026/2026-12-04-break-tools.md`: pickaxe, axe, shovel in three tiers.
- `memory/decisions/2026/2026-12-05-literal-rename.md`, `2026-12-05-content-catalog.md`
