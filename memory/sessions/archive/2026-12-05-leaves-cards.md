# 2026-12-05: leaves as hashed leaf cards (replaces the volumetric prototype)

## Made
- `mesh.rs`: at lod 0 and quality 2 and up, each exposed leaf cell gets `CARDS_PER_CELL` (4) small quads instead of the
  solid cutout face. Each card is 0.6 blocks square (`CARD_HALF` 0.30), sits `CARD_OUT` (0.15) off the face, and is
  offset and tilted by `unit_hash` of the cell's world block coordinates, so cards are the same in every chunk that
  meshes the cell. Cards use the leaf's flat palette colour and the season mode. Kind 7 in the alpha byte.
- `mesh.rs`: the cube face the cards stand in for is kind 5 (`LEAF_BLOCK`), so the outline is still drawn past the cards.
- `shader.wgsl`: volumetric march removed. `fs_leaf` drops kind 5 faces nearer than `CARD_NEAR` (48 blocks) and drops
  kind 7 cards past it. Both use the existing texel holes (`leaf_texels`, `HOLES_*`), so distant canopy falls back to
  solid holed faces.
- `worker.rs`: inner leaf faces are on from quality 3 (was 2 in the volumetric change).
- Replaces the volumetric prototype from #343. Presets (`leaves_close`, `_into`, `_edge`, `_under`, `_mid`, `_far`) are
  unchanged on main.

## Verified
- `cargo fmt --all -- --check` passes. `cargo test -p terrane_core --test boundaries` passes (core untouched).
- `cargo build --release -p orvale_game --locked` builds (Linux).
- Headless captures under xvfb-run with lavapipe (software Vulkan), 1280x720, seed 7, all six leaf presets. These are
  not GPU renders.
- Looked at the captures: `leaves_under` and `leaves_close` read as scattered multi-tone pixel clumps with sky between
  them, closer to the reference than the volumetric version. `leaves_into` still shows large hard-edged slabs right
  against the camera, and `leaves_edge` shows near cards as flat planes. Judged not yet matching the reference close up.

## Not verified
- Not seen on any GPU. Frame time, overdraw and the card vertex count are unmeasured. Estimate: 24 vertices per exposed
  cell at four cards (6 per card), up from 18 at three cards.
- Core bench is unchanged (core untouched). The app-side card count is not in the bench.
- Close-up cards near the camera are not cut down by distance. Only the 48-block cutoff exists.

## Next
- Shrink or drop the near cards that read as slabs (`leaves_into`), or cut card count by distance (LOD).
- Count app-side vertices for a fixed seed and compare against main's cube faces.
- PC GPU check of the six presets before the default changes.
