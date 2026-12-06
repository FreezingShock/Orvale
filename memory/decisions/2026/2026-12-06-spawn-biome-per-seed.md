# 6 Dec 2026: The seed picks the spawn village's biome

Status: Accepted (Nate, 6 Dec: "revert forcing autumn spawn for every seed"; the seed picks the spawn village biome, and the
biome covers the village and the ground around it. Autumn is a biome name, not a season.)

## Decision
- `terrain::spawn_biome(seed)` picks one of eight land biomes (Meadow, Forest, PineForest, Autumn, Desert, Snow, Marsh,
  Steppe) from the seed alone. Ocean, Beach and Highland are never picked.
- The chosen biome covers the spawn plaza's flat pad plus `SPAWN_ZONE` (56 blocks), and thins out over `SPAWN_FEATHER`
  (16 blocks) by a per-column dither, so no line shows. Shore and sea columns (height at or below sea + 2) keep their own biome.
- The grass colour settles on the spawn biome's grass over a longer ramp (`SPAWN_GRASS_FEATHER`, 40 blocks), so colour steps stay
  within the existing grass test.
- Village theming: `SpawnContent::surface_in(biome, ...)` takes the biome. Only the autumn village is built; every other biome
  falls back to the plain plaza until its blocks are specified.
- Season rules are unchanged (memory/seasons: new worlds start in Autumn; seasons recolour green-grass biomes only).
