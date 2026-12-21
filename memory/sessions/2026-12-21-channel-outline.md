# Irrigation channel outline follows the stone (21 Dec 2026)

## Made
- `terrane_core::edge_outline`: the creases of a block's voxel shape, read together with its shaped neighbours so no
  line crosses a join. Edges with no face toward the eye are skipped; the depth test hides the rest of the hidden ones.
- Irrigation channels (dry, wet, fed; both axes) register their dry shape. Every other block keeps its old outline.
- Same cream line as the box, with a slightly thinner halo (voxel steps are small).

## Verified
- `cargo test --release -p terrane_core` (and the two new `edge_outline` tests, `boundaries`).
- `docs/workflow/input-scripts/channel_outline.input` on lavapipe, before and after pictures.

## Not verified
- Real GPU (line thickness, flicker on creases). Mac build is left to CI.

## Next
- Other shaped blocks can use it with one `edge_outline::register` call, if Nate wants.
