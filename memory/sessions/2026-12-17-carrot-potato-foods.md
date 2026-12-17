# 17 Dec 2026: golden carrot, baked potato, carrot cake

## Made
- Foods in `food::FOODS` (the existing buff system): golden carrot (20 min), baked potato (15 min), carrot cake slice (20 min).
- Items with fine-voxel art in `item_forge` (`golden_carrot` reuses the carrot shape via `carrot_in`; `baked_potato`; `carrot_cake_slice`).
- Recipes: golden carrot = carrot + gold ingot; carrot cake = 3 wheat flour + 3 carrot + egg + sap (honeycomb has no source yet); potato smelts to baked potato (furnace or smoker, 100 ticks).
- `orvale_core/src/cake.rs`: the carrot cake block, four states (slices left 4,3,2,1), fine-voxel models, `Attach::Floor` so it only stands on top of a block. Right click eats a slice (`UseKind::Door` path, `Msg::Ate`, app `eat_slice`); a full table of three foods turns the click down before the cake changes (`cake_refused`). Breaking a whole cake drops the cake; an eaten one drops nothing (`loot::material_for_block`, worker break path).
- Block ids last of all, after the root crops (`blocks::cake_def`).

## Verified
- `cargo test --release -p orvale_core`: 1267 passed. `cargo check --release -p terrane_app`: compiles (Linux).

## Not verified
- Not seen running: no capture of the cake, no GPU look, the click path in a real run, the icon of the cake item.
- Built on the branch of PR #1559 (still open then); merge main into this branch once it lands.

## Next
- Capture lab for the cake (whole and eaten states) and a scripted-input eat check.
- Wheat and barley food ideas are in the thread reply (cake needs honeycomb once bees exist).
