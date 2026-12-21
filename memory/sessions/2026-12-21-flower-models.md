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

## Follow-up: depth on every head (21 Dec)

### Made
- `Art::cross`: heads and buds off the middle column get a second card at right angles, one solid run a row, no stems or
  leaves. The poppy's bud is three rows. A test fails if a bloom off the middle has none.
- `spritesheet <dir> angles` draws each model from eight yaws.

### Verified
- PC check of #1801: median frame 2.96 -> 2.98 ms, p99 about 5.1, sway works.
- All 48 models looked at from eight yaws (software renderer), plus lab and meadow captures. orvale_core tests pass.
- Mean full vertices 519 -> 589 a model (+13%), half 278 -> 279.

### Not verified
- The crossed side cards on a real GPU.

### Next
- PC recheck: eye 264 51.5 541 looking at 264 49 534 and eye 264 53 548 looking at 264 49 532, seed 7, hour 15.
