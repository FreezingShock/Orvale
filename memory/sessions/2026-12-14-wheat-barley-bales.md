# 2026-12-14 Overhaul wheat, add barley and bales

## Made
- `orvale_core::crop_models` (new): wheat and barley crop models, 8 stages each (0 sprout to 7 ripe, as before), on a
  20-cell grid in a box 1.5 blocks high. Stalks stand on a fixed lattice (wheat 5x5 four cells apart, barley 4x4 five
  apart), so rows line up with the block grid and across blocks. Crops are placed with no jitter or turn, sink 1/16 into
  tilled dirt, sway 0.22 (was 1.0). Two variants per stage picked per cell. Ripe wheat ~1.45 blocks, ripe barley ~1.35
  with heads nodding over and pale awns. Old `wheat_grow_*` sprites removed; the wild steppe `wheat` sprite is unchanged.
- `crops::Crop` (Wheat, Barley): stage blocks, item, seeds, bale. `farming::crop_of`, `crop_block`, `crop_at_stage`;
  growth and fertilizer keep the crop; `UseKind::Plant(Crop)` sows the held seed's crop.
- Barley blocks (`barley_sprout` .. `barley_crop`), items `orvale:barley` (nodding sheaf, dusk-blue twine) and
  `orvale:barley_seeds` (grey linen pouch). Same per-stage drop table and Farming Fortune as wheat. Barley Seeds from
  1 barley (2), collection "Barley", rarity Common.
- `hay_bale` and `barley_bale` (+ `_x`/`_z` lying variants, `blocks::BALES`, registered with the logs). New engine
  patterns `Bale` (29) and `BaleEnd` (30) in `art.rs`, `art_paint.rs` and `shader.wgsl`. Recipes 9 wheat <-> 1 hay bale,
  9 barley <-> 1 barley bale, 4 barley -> 2 thatch. New ids appended last (`HARVEST_DEFS`).
- Farm lab: barley stage row (z=5), two 6x6 ripe fields, bales; views `farm_lab_both_stages`, `_barley_stages`,
  `_fields`, `_fields_high`, `_wheat_field`, `_barley_field`, `_barley_close`, `_bales`.

## Verified (and how)
- `cargo test --release -p orvale_core` (1103 pass), `-p terrane_core` (366 + boundaries), `-p terrane_app` (395).
- Mesh cost (greedy box mesh, vertices, test in `crop_models`): ripe wheat 4524 (old ripe wheat 4446), ripe barley
  ~5000-5600, stages 4-6 ~4.3-5.3k (old 2.3-3.1k). All under the 6000 sprite budget; crops are now `heavy` (half
  detail sooner).
- Xvfb + lavapipe captures of the farm lab at 15:00 (`/mnt/project-files/wheat-barley/r1_*.png`).

## Not verified
- GPU look and frame time on the PC (a large-field A/B is pending), the item icons of barley and its seeds on screen,
  sowing barley by hand, lying bales placed by hand.

## Next
- Nate's eye on the crop models (round 1) and bales; tune barley heads (droop reads weakly from the side).
- PC A/B: `farm_lab_fields` frame time before and after.
