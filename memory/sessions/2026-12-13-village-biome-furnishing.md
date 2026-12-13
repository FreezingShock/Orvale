# Spawn village per biome, part 1: woods, doors, beds, stations; button pad parked

## Made
- Button pad parked (Nathan, 13 Dec: "park the buttons for now"): `buttons::layout::ENABLED = false`. Off, the pad paves
  nothing, draws no shrines, answers no clicks or steps; flip the flag to bring it back. Its three layout tests skip while off.
- Every house takes the spawn biome's wood (`village::wood_for`): oak meadow, birch forest, spruce pine/snow/highland,
  maple autumn, acacia steppe, willow marsh, palm desert/beach. Planks and logs replace the authored oak through the
  state-block layer (`house_state`); stone/plaster walls from `THEMES` stay.
- Working doors of that wood in every doorway (closed, both halves). Real beds (two-cell, warm colour per house),
  crafting tables, furnaces, chests, a real anvil in the smithy and an enchanting table as the chapel altar (`furnishing`).
- Capture presets `village_door`, `village_inside`, `village_smithy`, `village_chapel` (pass the seed as the app argument).

## Verified (and how)
- `cargo test --release -p orvale_core` and `-p terrane_core` pass; new test `every_biome_village_has_doors_beds_and_stations`
  covers 40 seeds. Headless lavapipe captures on seeds 20 meadow, 15 forest, 6 pine, 12 autumn, 13 desert, 23 snow,
  5 marsh, 1 steppe (plaza at origin): /mnt/project-files/village-biomes/.

## Not verified
- Not seen on a real GPU. Coarse LOD levels still show the authored oak (state blocks are finest level only).
- Doors/beds/stations placed by worldgen not clicked in game.

## Next
- Part 2: new layout and buildings per biome (path stairs/slabs on slopes, interior stairs to the tavern loft,
  biome-specific roofs), a fill for the empty east avenue where the pad was, coarse-LOD wood colour.
