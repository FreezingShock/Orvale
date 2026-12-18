# 2026-12-18 Garden blocks (batch 1)

## Made
- `crates/orvale_core/src/garden_blocks.rs`: nine fine-voxel model blocks (sprinkler, scarecrow, trellis, hedge, plank_bridge, compost_heap, seed_bin, tall_weeds, thornbush) plus the `rich_soil` cube, last of all in the block table (after the pressure plates). Solid fixtures collide with their box; trellis, weeds and thornbush are walk-through; the bridge stands anywhere (`free`).
- Recipes (data.rs), Farming recipe tab, creative entries (models are Decor, rich soil a Block), `rich_soil` art in `block_art.rs`, seeds plant on rich soil (`crops::can_plant_on` only).
- `TERRANE_GARDEN_LAB=1` with capture preset `garden_lab` (views garden_lab_row, _scarecrow, _hedges, _bridge, _soil).
- Hedge and compost heap recipes use grass: the `bush` block has no source (recipe-source test).

## Verified
- `cargo test --release -p orvale_core`: 1288 passed.

## Not verified
- Not seen on a real GPU. Faster growth on rich soil, sprinkler watering, seed bin seeds and compost rot are not built; these are look and placement only.

## Next
- Layout data and regrow hook (plan PRs 3 and 4) can place these ids. Weeds and thornbush are the clear-your-field props.
