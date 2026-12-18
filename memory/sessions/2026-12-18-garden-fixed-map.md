# Garden fixed map generator (18 Dec 2026)

## Made
- `crates/orvale_core/src/garden_layout.rs`: pure, deterministic Garden layout (no seed, fixed hash). `column(x,z)`, `cell(x,y,z)`, `zone_at`, `SPAWN`, `BORDER_HALF` 160, `GROUND_Y` 64, `FIXED_SEED`. Plaza r14 at origin, 4 stone avenues, 8x8 plots on a 10 grid, tiers by distance: Hearth Rows (ripe crops, irrigated), Orchard Terrace, Wildmeadow (raw dirt + wild props, clear-your-own zone), Rare Beds; 8 floating satellites joined by plank bridges.
- Hooks (`ALL_HOOKS`): named slots for blocks that do not exist yet (garden_turf, garden_soil, irrigation_channel, hedge, scarecrow, berry_bush, stump, boulder_moss, ...). `Cell::name(has)` returns the real block once the registry has it, else the fallback.
- `bin/gardenmap.rs` draws the top-down map; picture in /mnt/project-files/garden-map/layout_topdown.png.

## Verified
- 11 unit tests pass (`cargo test --release -p orvale_core garden_layout`): determinism, spawn clear, fits border, hearth fields ripe and irrigated, wildmeadow raw, all tiers and satellites present, bridges continuous, hook fallbacks exist in the registry.
- Top-down picture looked at.

## Not verified
- Not run in the game: nothing plugs it into a DimensionSpec or world yet. No 3D capture, no GPU look. Numbers (radii, tiers) are first guesses.

## Next
- Hook the generator into the dimension world (coordinator: thread "Build the dimension system for the Garden" owns the worker/app swap). Needs a `terrane_core` generation callback or a prefill that maps `Cell::name` to ids.
- Regrow table from `is_wild_prop` + layout ownership; replace hooks as blocks land.
