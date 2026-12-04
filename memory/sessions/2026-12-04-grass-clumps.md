# 2026-12-04: clumped, sparser grass (grass-research spec)

Changed
- placement.rs: cover field (3 octaves, 0.05) x jittered 6-block clump grid; each clump has fill, kind and one of 3 lightness steps; 80% of blocks take the clump kind. Thin variants at clump edges (dist > 2.4) and in low-fill clumps. Density scaled by 1 - 0.6*tree_density. Flowers capped at 0.30.
- sprites.rs: new `grass_tall_sparse`, `grass_short_sparse`, `grass_seed` (steppe); tinted plants now come in 3 lightness steps (`Entry.step`, `Placed.step`, `SpriteIndex::get(name, tint, step)`). Library: 44 templates.
- Tests: bare-biome and meadow ranges updated; `cover_report` (ignored) prints cover per biome.

Measured (seed 7, 300x300, flat grass): meadow 24.4%, marsh 35.2%, forest/autumn 17.8%, steppe 18.1%, pine 11.8%, highland 7.5%, desert/snow/beach 2.9%. All inside the spec targets. placebench: 6.9 us per chunk (was ~6.5).
Verified: cargo test (orvale), release build, plant presets render under lavapipe.
Not done: edge cleanup (needs neighbours, would break load-order rule unless approximated), LOD thinning at the near/far seam (render-side), path rings. Not seen on a GPU; PC must capture plants_* and judge the look. Tree scaling uses `tree_density` as given; its range was not re-checked.
