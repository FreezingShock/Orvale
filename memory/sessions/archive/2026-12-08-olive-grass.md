# 2026-12-08 olive grass merged into biome-tinted grass

## Made
- Autumn and steppe ground is `Block::Grass` in `terrain::OLIVE_GRASS`. Steppe and desert patches are plain grass (no OliveLight).
- `OliveGrass` and `OliveLight` are retired, not removed: table and enum ids stay (append-only). `ids::RETIRED_BLOCKS` maps them to grass; `BlockIds::retired` applies it on region load (new test `a_retired_name_reads_as_the_name_it_became`); the save codec ALIASES does the same for bag and drops.
- Creative menu hides retired blocks; the olive slab recipe is removed.
- Seagrass tips use ForestLight / PineLight. `ground_tint` uses the biome grass colour.
- Docs: TREES.md, WORLDGEN.md, world-immersion.md. Decision: decisions/2026/2026-12-08-retire-olive-grass.md.

## Verified (and how)
- `cargo test --release -p terrane_core`: 245 passed (includes boundaries guard and the new retired-name test).
- `cargo test --release -p orvale_core`: all pass (after the creative coverage test skipped retired blocks).
- `cargo check --tests -p terrane_app`: no errors; same 9 warnings as main.
- Plant placement (`placebench`, release, before vs after): seed 7 80,824 -> 84,272 plants (+4.3%); seed 6947 132,396 -> 134,258 (+1.4%). No drop. The rise is desert and steppe patches, which now take plants.
- Chunk generation (`bench 7`, shipped order, 4-core cloud box): level 0 0.92 s -> 0.88 s, level 1 1.07 s -> 0.97 s, level 2 0.70 s -> 0.71 s, level 3 0.44 s -> 0.42 s, level 4 0.41 s -> 0.38 s. Within the box's ±30% swing; no regression seen.

## Not verified
- No screenshots. The visual change (autumn ground loses its olive shade block, desert and steppe patches vanish) was not seen running. Needs a GPU check on the PC after merge.
- Save loading of a real olive save was tested only by the unit test, not with a real save file.
- Seed 6947 bench not run; placement counts only.

## Next
- Decide whether autumn ground wants a shade back (tinted noise, not a block) and whether desert patches need contrast.
- Leaves: `LeafOlive` and `LeafOliveLight` are still in autumn trees.
- Forest and pine grass variants are still separate blocks; this change left them alone.
