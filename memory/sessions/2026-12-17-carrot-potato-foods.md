# 17 Dec 2026: golden carrot, baked potato, carrot cake

## Made
- Foods in `food::FOODS` (the existing buff system): golden carrot (20 min), baked potato (15 min), carrot cake slice (20 min).
- Items with fine-voxel art in `item_forge` (`golden_carrot` reuses the carrot shape via `carrot_in`; `baked_potato`; `carrot_cake_slice`).
- Recipes: golden carrot = carrot + gold ingot; carrot cake = 3 wheat flour + 3 carrot + egg + sap (honeycomb has no source yet); potato smelts to baked potato (furnace or smoker, 100 ticks).
- `orvale_core/src/cake.rs`: the carrot cake block, four states (slices left 4,3,2,1), fine-voxel models, `Attach::Floor` so it only stands on top of a block. Right click eats a slice (`UseKind::Door` path, `Msg::Ate`, app `eat_slice`); a full table of three foods turns the click down before the cake changes (`cake_refused`). Breaking a whole cake drops the cake; an eaten one drops nothing (`loot::material_for_block`, worker break path).
- Block ids last of all, after the root crops (`blocks::cake_def`).

- Cherry pie (same placed-and-eaten mechanics, `cake.rs` now covers both sweets: `NAMES`, `slice_food`), wheat pretzel and honey biscuit (Nate's picks, 17 Dec). Pie = 3 flour + 4 cherries + sap; pretzel = 2 flour -> 2; biscuit = 2 flour + honeycomb -> 4. Honeycomb now has a source text (villager trade) and left `KNOWN_NO_SOURCE`.
- Capture lab `TERRANE_CAKE_LAB` (preset `cake_lab`), shots in /mnt/project-files/carrot-cake/.

## Verified
- `cargo test --release -p orvale_core`: 1267 passed. `cargo check --release -p terrane_app`: compiles (Linux).

## Not verified
- Seen only in a headless lavapipe capture (cake and pie models). Not seen: a real GPU, the eating click in a real run, the item icons.
- Built on the branch of PR #1559 (still open then); merge main into this branch once it lands.

## Next
- Capture lab for the cake (whole and eaten states) and a scripted-input eat check.
- Wheat and barley food ideas are in the thread reply (cake needs honeycomb once bees exist).
