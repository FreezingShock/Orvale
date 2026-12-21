# Spawn village stands on ground that already has its biome

Status: accepted (15 Dec 2026, Nathan's report of a desert circle in a snowy range)

- The seed still picks the spawn biome (`terrain::spawn_biome_pick`), but the plaza is no longer put where it falls and painted over.
  `plan::spawn_choice(seed)` searches rings outward from the origin (32-block steps) for flat lowland whose climate already gives a
  spawn biome (`terrain::climate_biome`, same rules as `column_full`), then picks among the biomes found within 192 blocks of the
  nearest suitable site: the seed's own pick when on offer, else a seed-hash choice. Marsh is hosted by meadow only when picked.
- A site needs: ground 4 to 46 over the sea, at most 40 blocks of relief and 12 of 17 probe points (centre, rings at 64 and 120)
  sharing the centre's biome, and the mainland test. Cached per seed; `WorldPlan.spawn_biome` carries it so columns do not search.
- The old stamped zone stays (it now has about 7% to paint, measured 93% natural over 40 seeds), so a village edge never shows
  another biome's grass.
- Cost: WorldPlan::new 179 ms before and after (spawn search about 8 ms per seed).
- Spawn may now stand a few hundred blocks from the origin (median about 160 over 60 seeds, p90 about 580). Tests that pinned
  an origin window use `WorldPlan::new_at_origin` / `with_spawn_at_origin`.
- `terrain::climate_biome` mirrors the biome chain; `tests/spawn_biome.rs` checks the spawn zone against it. If the climate thread
  changes the chain, update the mirror.
