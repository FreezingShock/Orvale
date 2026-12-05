# Crafting recipes (2026-12-04)

## Made
- `crates/orvale/src/gameplay/recipe.rs`: one recipe list (gear and item recipes), grid matching, a craft that is all
  or nothing, search, and `kind_name` for block and material names.
- Starter item recipes in `data::BLOCK_RECIPES`: plank, stick, glass, brick, chiselled stone, lantern. New material
  `stick` (Oak family, Common).
- Sap and gem dust have a source: `loot::bonus_for_block` (trunk to sap 1 in 4, glow stone to gem dust 1 in 3).
  Spawned beside the main drop in `Hud::broke`.
- Pack grid output shows the recipe's result (a stack of blocks, or gear) and crafts it on click.
- Crafting window: lists every recipe, with a wheel-scrolled, clipped list.
- Recipe Book shows every recipe and counts the ready ones. The Workbench tile lists gear only.
- Block stacks have a tooltip name (they had none).
- Capture preset `hud_grid` (log in the first grid cell, output shows 4 planks).

## Verified
- `cargo fmt --all` clean. `cargo test --release -p orvale`: 203 pass (new: 17 recipe tests, 1 loot test with
  sap and gem dust rates). `cargo test --release -p terrane_core --test boundaries` passes.
- `cargo test --release -p terrane_app`: passes.
- `cargo build --release -p orvale_game` builds on Linux. Clippy shows no new warnings in the new code.
- Headless capture on Linux (xvfb, lavapipe) at seed 7, checked by eye: `hud_grid` (plank output, count 4),
  `hud_craft` (scrolling list, clipped row, scroll note), `hub_recipes` (nine recipes, Stick tagged Material).

## Not verified
- Not run in a live window. Clicks on the grid output and on a crafting row are not driven; the rules they call
  are unit tested. Mouse wheel scroll in the crafting window is untested by a person.
- Not seen on the PC's GPU. The changes are plain shapes and text, so no GPU-only path is expected.
- How often sap and gem dust drop in real play is not measured; the rates are placeholders.
- macOS build not run here (CI does it).

## Next
- Tools thread adds pickaxe, axe and shovel as `ItemDef`s with a `recipe`; they appear in all three places with no change.
- Stations (Workbench, furnace) for brick and glass.
- Stone and sand icons for the Recipe Book (chiselled stone and glass use stand-in icons).
