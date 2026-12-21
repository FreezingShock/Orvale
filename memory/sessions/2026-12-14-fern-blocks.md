# Fern and tall-plant blocks (14 Dec 2026)

## Why
Nate play-testing (14 Dec): hovering a fern said "Tall Grass" or "Grass", and no fern was in the creative menu.

## Made
- `blocks::FERN_DEFS` (after the flowers, before the carpets): fern, maple_fern, bracken, tall_fern, tall_maple_fern, double_tall_grass. Each is its own block, so the hover name (`display_name`) and the creative menu read it. `DOUBLE_BLOCKS` lists the three two-block ones.
- `ground::plant_block`: wild ferns and double plants now break into their own block (the plain tall grass keeps `tall_grass`, short grass keeps `grass_tuft`).
- `item_look::plant_sprite` maps each block to its sprite; icons are world art (sprites on a grid of the box side, so a double plant's icon shrinks into one block). Creative category Decor; source text in `hub/recipes.rs`; `catalog::SHARED` entries for fern and bracken (block and prop share a name).
- Placing a double-tall block needs the cell above free (`worker::place_block_in`). A placed fern and double grass take the ground's tint like wild ones (`ground::placed`).

## Verified (and how)
- `cargo test --release -p orvale_core`; release build; icon sheet (`TERRANE_ICON_SHEET`, test `icon_sheet`) shows all six icons.

## Not verified
- Hover text and creative menu seen in game (not captured), placing and breaking by hand.
- A block placed above a PLACED double plant still clips (only wild ones are cleared, `place_block`).
- No Collections entry and no dye for ferns yet.
