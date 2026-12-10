# Recipe links, recipe families and the forge (10 Dec 2026)

## Made

- `gameplay/recipe_sets.rs`: slab, slab-to-block, stair, door, stick and chest recipes for every wood and stone, from the
  block tables. `recipe::list()` (cached), `by_key`, `fits_pack`.
- `data.rs`: Iron Ingot and Gold Ingot; forge recipes for every metal (bars + coal, then the alloys); sandstone, mossy
  cobble, dark brick, tile, whitewash, packed earth, coarse dirt, path, cobble from pebbles, glow stone, furnace, dark
  plank, timber frame, thatch, a second lantern, wheat seeds, fertilizer from peat.
- Wood pickaxe, axe and shovel from every log (Nate, 10 Dec), unlocked by holding that log; every log gives sap now.
  `recipe::craft` takes a gear recipe's own ingredients (it used the item's). 233 recipes in all.
- Fixed: iron tools took the `iron_ore` block (never dropped); sword/shovel and pickaxe/hoe pairs had identical
  ingredients; the furnace tables named six keys that do not exist.
- Links: right-click in the Pack's Recipe Book opens the item's Hearthbook page; "Fill Pack grid" on a viewer card.
- Viewer: the hidden-recipe count sits at the right of the card foot, so it no longer runs into a smelt's time.

## Verified (and how)

- `cargo test --release` for terrane_core (with the boundary guard), orvale_core, terrane_app and orvale_game (Linux,
  `--no-default-features` for the app crates).
- `docs/workflow/input-scripts/recipe_links.input` headless (Xvfb + lavapipe, 1280x720): 4 of 4 checks pass; shots in
  `/mnt/project-files/recipes/`.

## Not verified

- Not seen on a real GPU, the PC or the Mac. Real-mouse right-click not tried (scripted button events only).
- Balance of the new counts is a first pass.

## Next

- The furnace menu, so smelting works in play; then decide whether the grid forge recipes stay.
- Workbench suggestions could link to the item page too (the menu thread owns the Workbench page).
