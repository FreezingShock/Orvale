# 2026-12-04: denser meadows, flower drifts, lusher spawn

Why: Nathan said the meadows still have "so much blank space".
Changed (placement.rs only)
- Meadow: cover starts lower (patch_lo 0.46 -> 0.39), clumps fuller (fill 0.25-0.90 -> 0.45-0.95), tall grass is now the bigger share (58/42), flowers 0.30 -> 0.55 with a new per-biome `flower_lo` (0.44 in meadow, 0.55 elsewhere) so drifts are larger and more frequent.
- Lusher spawn: new per-biome `lush`; the cover threshold is lowered by `lush` at the origin, fading out between 60 and 220 blocks. Meadow 0.10, steppe and marsh 0.06, everything else 0 (forests, pine, highland, deserts, snow, beach keep their character).
Measured (seed 7, flat ground, 300x300): meadow 24.4% -> 41.5%; all other biomes unchanged (forest/autumn 17.8%, steppe 18.1%, pine 11.8%, highland 7.5%, marsh 35.2%, desert/snow/beach 2.9%). placebench: 80.7k plants per 5000 chunks (68.1k before this change, mixed biomes), 9.2 us per chunk. Meadow instance count is about 1.7x what it was; the distance thinning (24-64 blocks) limits the drawn share.
Not verified: frame time with the denser meadow (no GPU here; PC settled p99 was about 6.5 ms with the game closed), and how the drifts read. PC: capture plants_meadow and spawn, and rerun the settled plants_forest or a meadow log.
