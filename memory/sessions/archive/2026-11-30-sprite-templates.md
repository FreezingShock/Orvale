# 2026-11-30: detailed sprite templates (S6, template half) (thread `claude/project-thread-dhnibq`)

## Made
- `crates/orvale/src/sprites.rs`: 36 fine-voxel templates on the 10 x 10 x 10 grid, flat palette, blue-purple shade.
  Grass (tall, short, dry, wheat, fern, bracken, reeds), flowers (2 daisies, marigold, aster, 2 poppies, heather,
  sunflower), fungi (2), autumn and woodland bits (pumpkin, leaf pile, pebbles, small cairn, stump, fallen log),
  village props (barrel, crate, hay bale, lantern post, signpost, fence, bucket, flower pot) and critters
  (rabbit, robin, butterfly, hedgehog, fox; they face +x). `all()` gives them in a fixed order, `build_library()`
  adds them to a `terrane_core::fine::Library`.
- `crates/orvale/Cargo.toml`: one new dependency, `terrane_core` (path), for `fine::Voxel` and `Library`.
  `terrane_core` has no dependencies itself, so `orvale` stays light.
- `crates/orvale/src/bin/spritesheet.rs`: offline software renderer (real `fine::mesh` faces, fixed oblique view)
  writing `sprites_full.png`, `sprites_half.png` and `names.txt`.
- Tests (6 new): every voxel in the grid, names unique and count fixed at 36, full mesh under 6,000 vertices and half
  mesh no larger than full, no near-black voxel, every sprite touches the ground (butterfly exempt) and is
  deterministic, library holds all.

## Verified
- `cargo test --release -p orvale`: 12 pass. `cargo check` of `terrane_app` and `orvale_launcher` builds.
- Looked at both renders myself. Shapes read at full detail; at half detail the small critters and the lantern lose
  their features but stay recognisable.

## Not verified
- Not drawn by `terrane_props` or the game: the sheet is my own software renderer, so lighting and fog differ.
- Sizes are guesses against the block scale (a 10-cell sprite is one block wide, so a barrel is a block high).
- Grass and fern colours are fixed, not tinted to the biome's grass block as `FOLIAGE.md` describes.

## Next
1. Wiring in `main.rs` after the split (`PropLayer::new`, `set_chunk`, `draw`), then capture the plaza.
2. Biome tint for grass-like sprites, placement rules for the village props, and critter animation.
3. Larger props (well, cart, bench) need several cells or a bigger grid.

## Polish pass (same PR)
- `Canvas::done` now adds a deterministic per-voxel brightness jitter and pulls voxels that have one above them
  toward the blue-purple shade, so flat faces and crevices read. Glowing colours are skipped.
- Redrew the lantern post (footing, tapered post, lit core) and the robin (wing, tail, legs, beak). Re-rendered sheets.
- Still rough: butterfly, half-detail critters. Tests still pass (12).
