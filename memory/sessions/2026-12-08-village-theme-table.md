---
name: village-theme-table
description: Session 8 Dec 2026: village audit plan and V1, per-biome building materials.
---
# Session: village overhaul V1 (8 Dec 2026)

## Made
- Audit on seeds 7, 2026, 99, plan in `/mnt/project-files/village-overhaul/PLAN.md` (V1 themes, V2 paths, V3 buttons, V4 roofs on stairs, V5 interiors, V6 arrival).
- `THEMES`, `themed`, `themed_road` in `village.rs`; desert verge Sand; test `village_materials_follow_the_spawn_biome`.

## Verified
- `cargo test --release -p orvale_core` passes. Headless captures of desert, snow, steppe, pine, marsh (lavapipe).

## Not verified
- GPU look. Gen cost not benched (one `rand` per remapped block). `villagesheet` is stale (palette size 42, panics): captures use the real game.
- The world changes for Desert, Snow, Steppe, PineForest seeds (seed 7 is PineForest).

## Next
- V2 path network and gate.
