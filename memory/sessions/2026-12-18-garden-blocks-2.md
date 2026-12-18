# 2026-12-18 Garden blocks (batch 2)

## Made
- Ten more models in `garden_blocks.rs` (now 19): garden_wicket (not `garden_gate`: `_gate` names must be fence gates), irrigation_channel, shipping_crate, sundial, bloom_lamp (light 12), boulder_moss, cut_stump (`stump` clashes with a village prop), bramble_patch, old_trellis, sunflower_stalk. Rich soil stays last.
- Wild props (boulder, stump, bramble, old trellis, sunflower stalk) have no recipe; players clear them. Bramble, old trellis, sunflower stalk are walk-through.
- Recipes for wicket, channel, crate, sundial, bloom lamp. Lab preset gets a `garden_lab_wild` view.

## Verified
- `cargo test --release -p orvale_core` passes; `orvale_game` builds. Software-GPU captures in /mnt/project-files/garden-blocks/batch2/.

## Not verified
- Real GPU. The channel is a looks-only water trough: it does not wet soil yet. Bloom lamp light uses the shared block light path, unseen at night.

## Pitfalls hit
- Recipe test compares ingredient keys; two recipes with the same keys (any counts) clash. A new recipe copying another's ingredients also removes the older one from the fence-gate check.
- Sprite budget is 6000 vertices; noisy per-voxel hashing blows it, so hash on 2x2 cells.

## Next
- Sprinkler watering (radius 4), compost behaviour, irrigation channel wetting.
