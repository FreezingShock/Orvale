# Grass model variants, Dry Grass and the grass spawning audit (17 Dec 2026)

## Made
- `grass_models.rs`: the blockstate method from Nate's Blockbench references, in fine voxels. `FAMILIES` lists each
  plant's models with weights; rules pick a family, `variant(family, seed, x, z)` picks the model by the cell. 4 models
  each for tall, short and double grass, fern, double fern, maple fern (both), bracken, dry grass, red shrub; 2 for each
  sparse grass. Shape: two middle cards plus four edge cards leaning out 1 then 2 cells (the references' bushy cross),
  bands by absolute height so faces merge. Coloured tips (gold, rose, lilac, mint) keep 45% hue through the biome tint.
- Blocks `dry_grass` (Dry Grass) and `red_shrub` (Red Shrub), last in the table (`WILD_DEFS`). Wild `grass_dry` breaks
  as Dry Grass (it was Grass), the red shrub as itself. Creative Decor, source text, catalogue pair.
- Rules: desert 80/20 dry grass and red shrub; sand beaches get dry grass in dune patches; thin tufts only past 3.1
  blocks from a clump point and in the lowest 25% of fill (was 2.4 and 40%); forest and pine floors a little fuller.
- Fix: Maple Spruce, Cherry and Old Growth were missing from `placement::BIOMES`, so their ground tint had no library
  sprite and 27%, 31% and 37% of their plants were picked but never drawn (and could not be aimed at).
- `grasscensus` bin (audit), `spritesheet <dir> grass`, capture presets `grass_variants`, `dry_grass_beach`,
  `dry_grass_desert`, `red_shrub`.
- Start-up: `sprites::world_entries` built once (it was rebuilt six times); `Library::from_boxes` builds the meshes on
  several threads (`TERRANE_LIB_THREADS`, test that it equals the one-at-a-time build).

## Verified (and how)
- `cargo test --release -p orvale_core` 1262 pass; `terrane_core` `fine` and `boundaries` tests pass; game builds (Linux).
- `grasscensus` (seeds 7, 2026, 1, 4-core cloud box): vertices per drawn plant meadow 944 -> 593, desert 1832 -> 806,
  beach 957 -> 614, forest 1301 -> 980; cover the same except forest 9.5 -> 12.4%, pine 6.7 -> 9.0%, desert 2.4 -> 3.2%.
  Library 17.9 -> 29.0 MB; built 370-550 ms on main, 190-230 ms now (4 threads), 470-490 ms on one thread.
- `placebench 7`, alternating 3 runs each: main 16.2-17.2 us/chunk, branch 16.6-17.9 (8.5% more plants). Same within noise.
- Headless lavapipe captures (seed 7): new presets plus `tall_meadow`, `plants_meadow`, `plants_forest` against main.
  Pictures in /mnt/project-files/grass-variants/.

## Not verified
- Real GPU look and frame time (PC run pending): pine forest draws about 14% more plant vertices, the three fixed biomes
  draw the plants they were missing, everything else fewer.
- Wind sway of the new shapes, the tip colours at sunset, Mac build (CI).

## Next
- PC GPU check: `grass_variants`, `dry_grass_beach`, `dry_grass_desert`, `red_shrub`, `tall_meadow`, `plants_pine`.
- If Nate wants it, Dry Grass on red sand and snow-poking dry grass in the snow biome.
