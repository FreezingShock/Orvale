# Biome blend: grass and foliage colour blend across borders

## Made
- `terrain.rs`: each column has `grass: [u8; 3]`, a colour blended from the four grass biome colours with soft weights
  taken from the same fields that pick the biome (moisture, temperature, autumn). No new noise.
- `terrane_app/src/ground_color.rs` (new): `is_blended(block)` picks the grass blocks (Grass, ForestGrass, OliveGrass,
  PineGrass; every face, because their leaves use them too). `GroundColor` gives a corner's colour as the average of the
  four columns around it, from the chunk's own level of detail.
- `main.rs` `expand`: blended blocks take their vertex colour from `GroundColor`; other blocks keep the palette colour.
- `shader.wgsl`: the rgb colour interpolates across faces; the face direction (alpha) stays flat. Small change, two lines
  in `VOut` and two in `vs_main`/`fs_main`.

## Verified
- `cargo test --release -p terrane_core`: all pass, including the new `grass_color_changes_gently_across_biome_borders`
  (neighbouring blocks differ by at most 12 per channel over 12x12 chunks at seed 7; more than 200 distinct colours).
- `cargo build --release -p terrane_app` builds.
- Headless capture (`TERRANE_CAPTURE`, seed 7): three shots at the meadow, forest and spawn borders. The shader compiles and
  renders, and the blends read as gradients (see the attached PNGs in the PR thread).
- Bench, seed 7, generation 0.91 s here against 0.94 s on main; meshing 2.24 s against 2.30 s. The bench does not include
  the renderer's per-corner colour lookup in `expand`, so that cost is not measured.

## Not verified
- Not checked against main side by side (no before capture taken).
- Speckle: the shader already has per-block brightness jitter; per-vertex colour cannot add block-level speckle, so no
  extra speckle was added.
- Foliage tints (`foliage.rs`) and the `worldmap` tool still use the flat biome colour, not the blend.
- Mesh quads: the grass ids are unchanged, so quads still split at biome borders. `mesh.rs` is not touched.

## Next
1. Nathan looks at the borders in the game (`scripts/update_and_run.bat`) once this merges.
2. If the lookup in `expand` costs too much on a busy view, cache the column sets across chunks.
