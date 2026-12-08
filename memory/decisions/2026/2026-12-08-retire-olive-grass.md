# Retire olive grass into the biome-tinted grass block

Status: accepted (Nathan, 8 Dec 2026: "get rid of olive grass, reintegrate into it just being tinted grass based off the biome, so vegetation can go on it")

Autumn and steppe ground is the one grass block (`Block::Grass`). Its colour comes from `terrain::grass_color(biome)`, which
for autumn and steppe is `terrain::OLIVE_GRASS` (166, 150, 62). Desert keeps its straw `DRY_GRASS`.

- `OliveGrass` and `OliveLight` (and the `olive_grass_slab` items) stay in the block table and the `Block` enum so every
  later block number holds (the table is append-only). Nothing generates them, the creative menu hides them, and a save
  that names one loads as its grass: `ids::RETIRED_BLOCKS`, read by `BlockIds::retired` in `terrane_core::region`.
- Plants: `ground_tint` uses the biome grass colour (desert keeps the meadow green it had). Placement still needs the
  column top to equal `grass_for(biome)`, which is now `Grass` in autumn and steppe, so plants reach the old olive ground
  and the desert and steppe patches.
- Seagrass blade tips use `ForestLight` and `PineLight` instead of olive.
- Autumn and steppe leaves keep `LeafOlive` (leaves are not ground; decide separately).
- Not done: the olive shade of autumn ground and the lighter desert and steppe patches are gone; the grass colour's noise is the only variation left.
