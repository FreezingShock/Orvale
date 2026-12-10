# Session: connected ground fringe (parts 2 to 4)

## Made
- Mesher: top faces of level-0 chunks get a fringe word from `blend::top_fringe` (mask in bits 0-7, spilling block id in
  bits 8-23). Cells are now u64 so the word fits beside the block and AO key. Greedy merge compares the whole cell, so
  quads split where a fringe changes. The word is a parallel `Mesh::fringe` array in step with `quads`.
- `mesh_padded_blend(p, depth, inner, rank)`; `mesh_padded_opts` is unchanged (rank None). World and Shared carry
  `blend_rank`; distant rings never blend.
- Game rank table `orvale_core::blocks::blend_ranks()`: Grass 7, ForestGrass/OliveGrass/PineGrass 6, WornGrass 5,
  Dirt 4, Sand 3, Path 2, Gravel 2, Stone 1. Snow and the rest 0.
- Vertex widened 16 to 20 bytes (`Uint32` fringe attribute, `pool::VERTEX_BYTES`). Shader: `fringe_over` draws a 2 to 4
  texel band on the named sides and corners of solid top faces, in the spilling block's colour (grass takes the season,
  bit 24), dithered with the block's own colour.
- Toggle: `TERRANE_BLEND=1`. Blend lab: `TERRANE_BLEND_LAB=1` with preset `blend_lab`.

## Verified
- `cargo fmt --all -- --check` clean.
- `cargo test --release` passes for terrane_core (incl. boundaries), orvale_core and terrane_app. terrane_app includes the
  shader parse and validate test, which caught the reserved word `from`.
- Builds: `cargo build --release -p orvale_game` on Linux.
- Headless capture on this box (lavapipe, Xvfb), preset `blend_lab`, toggle off and on. Pictures in
  /mnt/project-files/blend-ground/ (before_*, after2_*).
- Mesh bench (`blend_mesh_cost`, ignored test, synthetic patchwork chunk): plain 0.281 ms and 43 quads; blend 0.288 ms and
  172 quads. Synthetic chunk only.

## Not verified
- Not seen on the PC GPU. The headless render is software (lavapipe).
- Fringe is thin in the captures, about 1 to 2 px at the lab's distance. Depth range (2 to 4 texels) follows the brief.
- Vertex size: 20 bytes for every chunk, blend on or off. Memory and upload cost are not benched yet.
- Sides of blocks are not blended, only top faces, as the brief said.
- Tint blocks (grass) in the fringe use the table colour plus the season, not the biome colour.

## Next
- Decide on the 20-byte vertex with Nate (alternatives: a second, fringe-only pass). Bench a full world chunk set with
  the toggle off and on.
- Judge the band depth on the PC; widen it if it still reads as a line.
- Then turn the toggle on by default once the PC check passes.
