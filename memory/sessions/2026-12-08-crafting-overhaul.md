# Crafting, dragging and Recipe Book overhaul: session log (8 Dec 2026)

## Made
- `gameplay/slots.rs`: crafting cells are real slots (pick, place, drag, merge, swap, `shift_move`, `return_grid`).
- `gameplay/recipe.rs`: `match_cells`, `craft_cells`, `fill_cells`, `sync_unlocks`, `visible`, `craftable_with`, `book`.
- Save v6 (`save/codec.rs`): drops the old copy-style `grid` lines. Hearthbook Recipe Book page hides locked recipes.
- `hud/pack.rs`, `hud/mod.rs`: cell clicks, output click and shift-craft, Minecraft shift-click (`shift_click`), cells return on close.
- `hud/craft.rs`: the Recipe Book window (slot grid, Craftable/All, search, footer, click to fill).
- Script commands `expect grid <cell> <item> [n]` and `expect owned <item> <n>`. Scripts: `pack_grid_real_slots`,
  `pack_craft_consumes`, `recipe_book_fill`; `inventory_rows` and `inventory_gamemodes` updated to the new rules.
- Decision: `memory/decisions/2026/2026-12-08-real-crafting-grid.md`. Captures: `/mnt/project-files/crafting-overhaul/`.

## Verified (and how)
- `cargo test --release -p orvale_core`: 630 pass, including 22 slot tests, 21 recipe tests, save v5 to v6 tests and the item fuzz
  (400 seeds, now with grid craft, fill, shift-move and close steps and the grid counted in the tally).
- `cargo test --release -p terrane_app -p orvale_game`: pass (the drag-state fuzz now counts the cells).
- Headless input runs under Xvfb and lavapipe: all checks pass in the three new scripts (19, 13, 10) and the two updated
  ones (62, 27). The shots were read by eye.

## Not verified
- Not seen on a real GPU or on the Mac. Window layout was checked only at 1280x720.
- Typing in the Recipe Book search was not driven by a script (key taps do not produce text). The search is tested in
  `recipe::book` only.
- `terrane_props` tests do not compile on main (`Place` has no `dy`); not touched here.

## Next
- Nathan: say if he still wants shift-click to fill the top-left crafting cell (not Minecraft's behaviour).
- Collections can call `Collections::unlock_recipe` to unlock recipes by tier.
- Gear in the crafting grid and a 3 by 3 bench are not built.
