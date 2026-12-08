# Village palette per spawn biome (proposal, 7 Dec 2026)

Sheet: `/mnt/project-files/village-polish/palette_mockup.png` (rendered headless from `villagesheet`, one seed per biome).
Code: `VERGE` in `crates/orvale_core/src/village.rs`. Only snow is set. Nathan picks the rest.

| Biome (seed) | Verge best | Verge alt | Road best | Road alt |
| --- | --- | --- | --- | --- |
| Meadow (0) | WornGrass | Gravel | Path | Cobble |
| Forest (15) | WornGrass | Gravel | Path | Cobble |
| PineForest (6) | WornGrass | Gravel | Path | Gravel |
| Autumn (10) | WornGrass | Dirt | Path | Cobble |
| Steppe (1) | WornGrass | Dirt | Path | Dirt |
| Desert (2) | Sand | Gravel | Cobble | Path |
| Snow (4) | **Snow (shipped)** | Gravel | Stone | Path |
| Marsh (5) | WornGrass | Clay | Path | Clay |

Verge is the trodden band beside a road (`WornGrass` in the plain village). Road is the core of the road.

Not yet mocked: walls, roofs, planter turf, grass tufts. Those need their own pass once the verge is picked.
Desert's green verge is the next likely fix; not shipped, because it changes the desert village Nathan has not seen.

## Building materials per biome (V1 of the village overhaul, 8 Dec 2026)

`THEMES` in `village.rs` remaps the authored timber village per spawn biome (`themed`): Desert gets sand walls, thatch roofs, a sand
verge and sand roads. Snow gets stone walls and dark slate roofs. Highland (not a spawn pick yet), Steppe and PineForest drop the red tile.
Timber frames, glass and lanterns never change. Meadow, Forest, Autumn, Marsh keep the plain village. New blocks (coarse dirt,
granite, andesite, slate) are a one-line change in a row. Test: `village_materials_follow_the_spawn_biome`. Captures: `/mnt/project-files/village-overhaul/v1/` (software GPU).
