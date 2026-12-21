# Flower model overhaul (21 Dec 2026)

## Made
- `orvale_core/src/flower_models.rs`: 16 species as crossed pixel-art cards, three models each. Old generators removed
  from `sprites.rs`. `terrane_core` `Library::replace` swaps in meshes that are not solid voxels.
- Flower lab `TERRANE_FLOWER_LAB`, preset `flower_lab`. `spritesheet <dir> flowers` draws every model.

## Verified
- `cargo test --release` for terrane_core, orvale_core and terrane_app; game and launcher build.
- Software-Vulkan captures: flower lab, pot lab, a flower meadow, and one camera at two wind clocks (heads move).
- Frame-level vertex count by the prop layer's distance rules, three meadow spots, seed 7: flower vertices 573k/414k/632k
  against main's 565k/432k/656k.

## Not verified
- Not seen on a real GPU and no frame time measured. Item icons not looked at.

## Next
- PC before/after. Meadow pose (seed 7): eye 264 53 548 looking at 264 49 532, hour 15.
