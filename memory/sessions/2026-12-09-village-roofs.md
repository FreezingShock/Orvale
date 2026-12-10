# Stair roofs on all nine buildings (9 Dec 2026)

## Made
- Every house roof is now a 1:1 roof of bottom stairs facing down the slope (tile, thatch and dark stone stairs from #809), one stair per roof block, ridge rows stay whole blocks (`roof_stair` in village.rs). Gable and hip roofs both; corner shapes come from the stair neighbours.
- All houses set to `steep: false` (the 2:1 stepped solid roof had no stair equivalent), so roofs are lower and read as classic 45 degree pitches.
- `house()` still returns the roof block at each stair cell: it is the coarse level's roof, and at the finest level the stair takes the cell over.
- `models::supports`: a bottom stair holds a hanging (ceiling) lantern under its whole underside, a top stair holds a standing one on its top, so the eave lanterns still hang.
- Test update: roof stair cells are allowed to sit where a roof block is (`village_lanterns.rs`).
- Nate: "using the stairs, slabs and other new blocks ... better houses" (9 Dec).

## Verified
- `cargo test -p orvale_core` passes. Headless captures (lavapipe, seed 7): /mnt/project-files/village-overhaul/v12/ (aerial, cottage, chapel).

## Not verified
- No same-angle before shots (the old roofs were stepped blocks). Not benched (one hash-free pass per state cell near houses, only dy above the walls). Not seen on a GPU. Only seed 7; the tavern was hidden by a tree in my shot.

## Next
- Slab eaves and overhangs, door steps, timber beams, shutters and furniture per building type; swap Birch/Marble walls for the new terrain blocks.
