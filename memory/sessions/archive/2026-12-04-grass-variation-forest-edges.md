# 2026-12-04: grass variation and soft forest edges

Made
- terrain.rs, `column_with`: forest, autumn and pine density is multiplied by `smoothstep(0.445, 0.50, moist)`, so woods
  thin across the moisture band that draws their edge. Meadow beside a wood gains up to 0.10 density for lone trees.
- tree.rs: two species, `Bush` (round shrub on a stub) and `Sapling` (thin stem, small tuft). `small_share` and
  `small_species`. `SPECIES` now has 9 entries.
- gen.rs, `plant_trees`: oak, birch, maple and acacia swap to a bush or sapling with `tree::small_share(density)`.
  Spruce, willow and palms keep their shapes. Salts `TREE_SMALL` and `TREE_SMALL_KIND` (salt.rs).
- terrain.rs, grass colour: a soft shade field (about plus or minus 5%), a finer one (about plus or minus 1%), litter
  darkening under dense woods (up to 6%), and meadow drifts toward `Wheat` (up to 12%, open meadow only). Salts
  `GRASS_SHADE`, `GRASS_FINE`, `GRASS_DRIFT`.
- capture.rs: presets `forest_edge` and `forest_edge_wide` (seed 7, rim of a wood about 230 blocks south-west of spawn).
- tests/core.rs: the species test allows bushes and saplings one trunk block and 8 leaves, instead of 4 and 15. The
  species import now includes `Species`.
- Decision: memory/decisions/2026/2026-12-04-forest-rim-and-grass-shade.md.

Verified
- `cargo test --release -p terrane_core`: all suites pass, including `grass_color_changes_gently_across_biome_borders`
  (step limit 12), the salt uniqueness test, the gencache tests and the boundary guard.
- `cargo fmt --all -- --check`: clean.
- `cargo clippy --release -p terrane_core --all-targets`: the same 2 warnings as main (anim.rs), none added.
- Density probe on seed 7, land columns from -600 to 600 on both axes, every 4 blocks (about 80,000 columns), before and
  after: forest mean density 0.79 to 0.64, autumn 0.37 to 0.27, pine 0.83 to 0.67, meadow 0.31 to 0.36.
- Headless captures (Mesa lavapipe under Xvfb, not the PC GPU): spawn, plaza, far_view, leaves, plants_forest,
  forest_edge and forest_edge_wide, before and after, same poses. Looked at all of them. The wide forest edge thins
  into lone trees and bushes across the meadow edge; the plaza and far views show lighter drifts in the meadow. The
  close forest edge changes little.

Not verified
- The PC's GPU look. Nothing here has been seen on the RTX 3060 Ti. The soft patches are small (plus or minus 5%) and may
  need tuning there.
- Load time (`bench 7`, one thread, 4-core Linux box, same view, before = origin/main 063945d and after, back to back):
  per chunk level 0 0.53 to 0.52 ms, level 1 0.96 to 1.00 ms, level 2 1.13 to 1.16 ms, level 3 1.83 to 1.71 ms, level 4
  5.82 to 5.66 ms. Differences are within noise, so generation is not measurably slower. Mean quads per chunk in this
  view fell from 562 to 511 (fewer leaves at the rim). The PC's `parbench` is not run here.
- `leaves` before and after: more lone trees and bushes at the wood's edge, and the ground shows lighter and darker
  patches. `plants_forest`: the grass shade shows, the plants do not change. Compared by eye only.

Not done (in other threads' files)
- Wildflower plants. The drifts are colour only; flower plants come from the placement and sprite threads.
- Village and plaza rim (the village thread owns `village.rs`, and the rendering thread owns the plaza rim).

Next
- PC: run `forest_edge`, `forest_edge_wide`, `far_view` and `plants_forest` on `main` after merge, and judge the drifts
  and the bushes on the GPU.
