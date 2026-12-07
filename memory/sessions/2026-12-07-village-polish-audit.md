# Village polish audit per spawn biome (7 Dec 2026)

## Made
- Added `crates/orvale_core/tests/village_fit.rs`: for seeds 0 to 59, no column within 40 blocks of spawn is under
  water, and none has wheat as its top block. A guard, not a fix.

## Verified (and how)
- `villagesheet` renders for seeds 1, 2, 7, 2026 and 4 (oblique and top-down, 40-block half-width). Built with
  `cargo build --release -p orvale_core --bin villagesheet` on the cloud Linux box. Renders viewed by eye.
- Column probe over seeds 0 to 59 (6561 columns each): 0 water columns, 0 wheat tops near spawn. Sand 0.
  Snow top in 8 of 60 seeds, which is the Snow spawn biome, not a fault.
- Layout by construction: the plaza is flat inside radius 40 (existing test `spawn_pad_is_flat_inside_its_circle`),
  so no house can float or sink.
- `cargo test --release -p orvale_core --test village_fit` passes (3.5 s).

## Not verified
- The Windows and Mac builds and the GPU look. Nothing here changes rendering.
- Per-biome village blocks: none specified by Nate, so `surface_in` still falls back to the plain village.

## Found, not fixed (needs Nate's call)
- Snow spawn biome (seed 4): the village's trodden-grass bands (`WornGrass`) and grass tufts stay green on white
  snow, so they read as a hard green stripe. Fix options: swap them to a snow-tinted ground per biome, or leave
  them. This is a palette decision, so it waits for the per-biome mockup.
- Autumn trees (orange) stand in every biome, including snow and desert. Tree colour is not part of the village
  content; it is a separate biome question.

## Next
- Nate picks village blocks per biome (mockup sheet from the Snow and Desert seeds first).
- Then: `surface_in` arms for each picked biome, with a digest check and a headless shot per biome.
