# 6 Dec 2026: Natural ocean islands (flat plates fixed)

## Made
- Cause: `terrain.rs` set every island top to sea level + 2 (`h += (SEA + 2 - h) * isle * deep`), then `shore_profile` flattened it. Every island was a 1-block plate with Beach biome, no trees.
- Islands are now domes: `island_rise` in `terrain.rs`, per 224-block cell, see `memory/decisions/2026/2026-12-06-natural-islands.md`.
- Fixed on the way: a trail's levelling could push a land column under the sea and it stayed Path. `Path` now needs `above >= 0`.
- Salts 0x5D to 0x64 in `salt.rs`.
- New `crates/terrane_core/tests/ocean.rs` (9 tests, seeds 7, 2026, 1, 42): sea level 47, determinism across generators, load order independence (chunks and solo), seabed is sand, gravel or clay, shore band is Beach, islands have a height range and at least 4 distinct heights, gentle slopes on the shore and islands, water fraction 10 to 60% and at least 2 islands per 2400 blocks, chunk seams equal `terrain.column`.

## Verified
- `cargo test --release -p terrane_core`: all pass. `--test ocean`: 9 pass. `--test boundaries`: pass. `cargo test --release -p orvale_core`: pass.
- `cargo fmt --all -- --check`: clean. Clippy: only the warnings already on main (cullcount, gen.rs:58).
- Bench, `bench 7`, same machine, base vs new, two runs each: level 2 0.65 to 0.69 s base, 0.71 to 0.72 s new. Level 4 0.34 to 0.35 s base, 0.37 to 0.38 s new. About 5 to 8%, inside run noise. Machine is a 4-core cloud box, one thread. Seed 2026 not re-run after the last change.
- Digest (`orvale_core --bin digest`), spawn area, changed for all three seeds. New values:
  - seed 7: dbf17c5c42a8bd9e
  - seed 2026: 5587b3ec081998c5
  - seed 1: fae14244ca48f8ee
  (These are the values after the speck tweak below. The first-version values were 8fa0f626a00bf084, 846b615829415ffd, 64966b9886fdd83d.)
  - Old values were 49418eed7b3bdfc0, 0facae6865380c2d, 62569699d4b8a673.
- Top-down map (`worldmap 7`), before and after: 0% changed within 60 blocks of spawn, 8.9% of the whole 4096-block map changed. Images: `/mnt/project-files/ocean-islands/before_seed7_map.png` and `after_seed7_map.png`.

## Speck tweak (same PR, follow-up commit)
- `ISLAND_CHANCE` 0.6 to 0.45. `ISLAND_MIN_RISE` 4.5: a dome lifts only the part of its rise above 4.5 blocks, so small domes on the shelf vanish. Continuous.
- Ocean test: a sand bar that peaks under SEA + 5 is beach, not judged as an island.
- Captures, seed 9246, X -900, before (origin/main) and after, in `/mnt/project-files/ocean-islands/captures/`. Headless on Xvfb with software Vulkan. The flat-plate islands in the before frames are gone in the after frames.

## Not verified
- `terrane_app` does not build in this container (alsa-sys needs libasound dev headers). Only `terrane_core` and `orvale_core` were compiled and tested here. CI builds the app on Windows and Mac.
- Nothing was seen in the GPU renderer. The screenshots are the top-down CPU map, not a camera capture. A PC capture of an island (near X -900, Z 30 to 420, Nate's spots) is still needed.
- Island peaks are 9 to 21 blocks above the floor, so most land is a few blocks above sea level. Some islands sit in shallow basins and are lower.
- Deep seabed basin walls are still steep (up to about 1.7 blocks per block). Not changed here; the slope test skips them on purpose.

## Next
- Coordinator: ask for one PC capture of island areas once the focus-stealing fix is in.
- Consider a bigger chance or size if the map looks too sparse.
