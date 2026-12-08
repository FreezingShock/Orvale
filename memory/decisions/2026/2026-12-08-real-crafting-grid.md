# The Pack's crafting grid holds real items, and the Recipe Book fills it

Status: accepted (Nathan, 8 Dec 2026: items dropped in the crafting menu jumped to random bag slots, a craft did not use up the materials, and the recipe book needed a grid, a Craftable/All toggle, a search bar and recipe unlocking)

- A crafting cell is a real slot (`slots::Grid`). What goes in leaves the bag or the hand and stays until it is taken out or
  crafted. It used to be a copy of a kind with the bag keeping the stack, which is why drops "jumped" and nothing was used up.
  A cell holds one material kind up to the stack limit (99) and never gear. Closing the Pack returns the cells to the bag
  (`slots::return_grid`); a cell the bag has no room for keeps its stack.
- Save version 6: the old `grid` lines were copies, so the v5 to v6 step drops them and the bag is kept as it was.
- A craft (`recipe::craft_cells`) takes exactly the recipe's counts from the cells, adds the recipe's output count to the bag,
  and leaves the rest in the cells. A shift-click on the output crafts as many as the cells hold and the bag has room for.
  "One of each ingredient" is the recipe's own counts (1 log makes 4 planks; 8 logs and 2 sap make an axe).
- Which recipe the cells make (`recipe::match_cells`): every kind in the cells must be one of the recipe's, with at least its
  counts. The recipe the book filled the grid for wins (`Hud::grid_prefer`), then an exact whole multiple, then the recipe
  asking for the fewest items. The Hearthbook Workbench keeps its plan grid and `from_grid`.
- Shift-click is Minecraft's: armour goes on, any other stack moves between the hotbar and the bag rows, a stack in a cell or
  a worn slot goes back to the bag. It never fills the crafting grid. Nathan's wish to send items to the top-left crafting cell
  was not built, because that is not what Minecraft does; it is a one-line change in `slots::shift_move` if he still wants it.
- Recipe Book (the Pack's anvil button, `hud/craft.rs`): a grid of slots showing what each recipe makes, with the craftable
  count (bag plus cells) as the stack number. Craftable / All toggle, a search bar, the item's own tooltip on hover, and a
  footer with what the recipe takes. A click fills the grid from the bag, shift-click fills as many batches as the bag holds.
- Unlocking: a recipe unlocks when the player holds, or has ever collected, any of its ingredients (`recipe::sync_unlocks`,
  run every 0.4 s in `hud::update`). The set is `Collections::recipes`, already saved, so Collections can unlock recipes
  later with `unlock_recipe`. Creative sees every recipe. The Hearthbook's Recipe Book page hides locked recipes as "Unknown".
