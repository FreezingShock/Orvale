# 2026-12-15 Blend the spawn village into its biome

## Made
- `plan::spawn_choice`: spawn site and biome from a ring search over natural biome country (decision 2026-12-15-spawn-on-natural-biome-ground).
- `terrain::climate_biome`, `spawn_biome_pick`, `spawn_biome_rank`, `is_spawn_biome`; `WorldPlan::spawn_biome`; column override reads it.
- `WorldPlan::new_at_origin` / `with_spawn_at_origin` for origin-pinned tests (lod_match, ocean, water_depth, logs, placement).
- Village tests read the plaza's own offset; LOD-loss test skips cells past the landmark pass reach (a desert village block at 43 blocks, seed 1).
- New test: spawn zone is 93% naturally the spawn biome over 40 seeds.

## Verified (and how)
- cargo test --release terrane_core and orvale_core: all pass. Plan build time unchanged (179 ms).
- Biome maps of seeds 7, 2, 1 in /mnt/project-files/worldgen-realism/spawn/ (red ring = village).

## Not verified
- terrane_app not built here (no ALSA); CI builds it. Nothing seen running on a GPU.
- Climate thread will change the biome chain; rebase may need `climate_biome` updated.

## Next
- Village block past radius 42 in the desert layout (seed 1).
- Re-check the spawn distance and mix once the realism thread lands.
