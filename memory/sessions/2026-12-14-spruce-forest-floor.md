# Spruce forest floor (14 Dec 2026)

## Made
- New fine-voxel sprite `mossy_boulder` (grey mound, moss on top).
- Pine Forest and Maple Spruce now also place `moss_mat`, `log_fallen`, `stump` and `mossy_boulder` (the first three sprites already existed but were never placed). Weights in `placement.rs`.
- `ground::plant_block`: boulder breaks as `pebble`, moss as `moss_carpet`, stump and fallen log as `bush` (no new block ids; drops are a placeholder choice).
- Test: both woods place all four props.

## Verified (and how)
- `cargo test --release -p orvale_core` passes, incl. the new placement assertion and sprite count.
- Headless lavapipe captures, seed 7 (`/mnt/project-files/spruce-floor/`): the forest floor reads fuller, but no frame happened to show a stump, log or boulder, so the new art is not yet seen.

## Not verified
- How the props look in play, real GPU, Mac, load bench. Ferns and maple ferns came from #1356 to #1366; Old Growth Spruce is not started.

## Next
- Old Growth Spruce biome (own PR, biome-checklist.md), load bench, a capture lab for the props.
