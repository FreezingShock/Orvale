# Session 2026-12-04: seabed props onto the prop layer (S11)

## What changed
- `terrane_core::fine`: `Place` (offset, turn, size, mirror) on `Prop`; `Prop::at`; `Library::add_box` and
  `mesh_greedy_box` for shapes wider than one cell. `Prop` no longer derives `Eq` (it holds floats).
- `terrane_props`: each instance's placement goes to `xf` (identity sends zero, so plants draw exactly as before);
  `fine.wgsl` tints props under the sea, skips distance thinning for them, and keeps plants unchanged.
- `orvale::sea_props`: the 12-form pool per kind, and `fine_props` (seabed props to prop-layer props).
  `sprites::world_library` appends the pool after the sprites, so no plant id moves.
- `terrane_core::content::PlantContent::seabed`: the engine asks the content for seabed props (no game names in the
  engine; the boundaries test enforces that).
- `terrane_app`: `water.rs` loses its prop pipeline, buffers, `PropVertex` and the `vs_prop`/`fs_prop` shaders.
  `render`: a second `PropLayer` (`sea_props`) with `SEA_PROP_LOD`. `frame.rs` splits each chunk's props by height and
  pads the chunk's culling box by 3 blocks.
- `terrane_core::gencache`: `seabed.rs` in `SOURCES`, since the generator now reaches it through `content.rs`.

## Verified
- `cargo test --release -p terrane_core -p terrane_props -p orvale -p terrane_app`: 520 passed, 0 failed (boundaries
  and gencache included). `cargo fmt --all -- --check` clean.
- New tests: placement identity and explicit placement (`terrane_props`), a turned prop keeps its base point over 200
  seeds, forms fit their box and sit on the floor (`orvale::sea_props`).
- Headless captures (xvfb, seed 7) on current main (38531d8) against this branch: `shore_band`, `underwater`,
  `sea_low`, `plants_meadow`. The meadow across the bay matches main. The underwater seagrass is a little chunkier
  and more yellow at the tops than main.

## Not verified
- Frame cost. Headless software GL cannot time the GPU, so the PC needs to measure main against this branch.
- The look on the PC (lighting, colour of the seagrass tops, rock placement). The PC side-by-side check is still to do.
- Plants: reasoned unchanged (identity placement; thinning and tint only apply below sea level). `plants_meadow`
  captured on this branch but not compared pixel by pixel with main.

## Decisions taken here
- 12 forms per kind; a 24-cell box at a tenth of a block per cell.
- Seagrass sway 0.25 (the prop layer sways a whole prop by its height squared; the old per-blade sway is not kept).
- Palette shift comes from the pool's forms, not per instance: the prop layer has no per-instance colour input.
- Sea layer reach 40 / 90 blocks, the engine default, so the meadow reads across the bay.
