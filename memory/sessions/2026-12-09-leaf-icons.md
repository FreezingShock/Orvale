# Session 9 Dec 2026: leaf icons match world leaves

## Made
- Cause: `cube_pieces` in `orvale_core/src/item_look.rs` gave every leaf block a solid box with light tufts, before the
  patterned-texel path. So leaf icons, drops and held leaves never showed the leaf look, though world leaves do.
- `terrane_core/src/art_paint.rs`: `leaf()` is a CPU port of the leaf mask and shades in `fs_leaf` (shader.wgsl):
  the same hash3, hole shares 0.47 outer and 0.30 inner, the same shade steps. Holes are `None`.
- `item_look.rs`: `texel_pieces` takes a `TexelLayer` (Solid, Glass, LeafOuter, LeafInner). A leaf block is its outer
  leaf texels plus an inner layer scaled to 0.84, so holes show depth. The biome colour is the block's `base()`.
- Reuses the existing icon, held and creative pipeline. No new painter.

## Verified (and how)
- `cargo fmt --all -- --check` clean. `cargo build --release -p orvale_game` passes.
- `cargo test --release -p terrane_core` (all suites) and `-p orvale_core` (666 passed) pass.
- Headless capture (xvfb, lavapipe) of the hotbar with six leaf variants, before and after: the before build shows
  solid cubes with tufts, the after build shows holed leaf texels in each biome colour. Shots in
  /mnt/project-files/leaf-icons/.

## Not verified
- The first-person held leaf on a GPU. The headless capture is third person, so the first-person grip was not seen.
- The creative grid itself: the capture shows the hotbar and the Creative bottom row; the leaves on the "All" page were
  not scrolled to.
- The hole pattern on icons is not the world's pattern (the world grid is in world space). The mask and shades match.

## Next
- PC GPU check of creative leaves and held leaves after merge.
- Leaf cards and shells in the world are untouched (another thread owns the leaf shaders and LOD).
