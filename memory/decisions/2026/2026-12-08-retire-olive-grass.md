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
- Autumn shade: a soft tint field on the autumn grass, weighted by the autumn part of the blend (`autumn_w`), as a constant olive step, so meadow stays meadow green. Autumn leaves use the blended `LeafOlive`, so they match.
- Desert bare patches: the old fixed olive block became grass, so the desert patches are a wide, soft straw field (`salt::DESERT_PATCH`, one octave, ramp 0.36 to 0.76) and plants stay off them, as before.
- Open: the desert edge and a meadow patch beside it were judged by eye on software renders; the measured mean shift on the meadow patch is about 7 red. The PC GPU check decides.
