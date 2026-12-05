# Spawn village: steep roofs, plaza planter, mixed paths, more trees

## Made
- `crates/orvale/src/village.rs`:
  - `House` gains `steep`. Steep roofs rise two blocks per block in, and are solid under the stepped top (gable ends keep their wall triangle). Set on the tavern, chapel, plaster cottage, timber cottage, small cottage, farmhouse and miller's house. The smithy and barn stay gentle.
  - Plaza planter round the cairn: a stone kerb six blocks out (square ring), a leaf cushion on the kerb at dy 2, and a band of roses and wheat just inside at dy 1.
  - Four corner lantern posts at (±9, ±8), and four banners on posts at (0, ±9) and (±9, 0), each with a Tile cloth on its east side.
  - Road cores mix tones per cell (`path_core`): cobble, stone and gravel on cobbled roads; path, dirt and gravel on dirt roads.
  - `LONE_TREES` grows from 8 to 15 (seven new, in the gaps between houses). `BUSHES`: three 2 by 2 light-leaf bushes, by the cottages and the tavern.
- `crates/orvale/tests/village.rs`: the mixed-paving check now reads the ground layer at dy 0, not the cell's bottom. The old rule only saw paving when the ground height lined up with the cell grid, and the new props broke that (seed 1, level 3 had nothing to check).
- `crates/terrane_app/src/capture.rs`: `village_fields` and `village_orchard` raised to 14 blocks and pulled back outside the rings (the coordinator's note on #223's captures: the old eyes were inside walls and the road).

## Verified
- `cargo fmt --all -- --check`: clean.
- `cargo test --release -p orvale`: 158 pass, 1 ignored (as before).
- `cargo test --release -p terrane_core`: 145 pass. `--test boundaries`: pass.
- Digests after this change: seed 7 `5dcf2eb7eceb5abe`, seed 2026 `627984e865058fc9`, seed 1 `95de778b3019a9b5`. Changed, as expected.
- Village sheet (`villagesheet 7`): top-down and oblique read correctly. Steep roofs, the planter and the trees between houses show in the oblique.
- Captures (headless, Xvfb, Mesa lavapipe software renderer, seed 7), before (0f5dd66) and after:
  - `village_aerial`: steep roofs, the planter and banners, trees between houses.
  - `village_fields`: wheat rows now show over the hedge. Before, the camera was inside the wall.
  - `village_orchard`: the apple rows and fence show. Before, the camera was on the road inside the walls.
  - `spawn`: the planter kerb, leaves and rose band.
  - Images in `/mnt/project-files/village-follow/` (before_*.png, after_*.png).
- Bench (`terrane_core` bench, seed 7), two runs each: before 3.30 to 3.47 s total, after 3.23 to 3.62 s total. The difference is within run-to-run noise. Levels 0 to 4 per chunk unchanged to within that noise.

## Not verified
- Not seen on the PC's GPU. Software renderer only. Check the planter, banners and stepped roofs at ground level on the PC.
- Ground-level reads of the banners and corner lanterns were not captured. The aerial is the only view that shows them.
- Windows and macOS not built here; CI is the check.
- Digests at main (0f5dd66) were not computed, so the digest change is against the #223 baseline in memory, not a same-tree before run.

## Next
- PC: run the three gate presets and the aerial, and look at the banners and planter up close.
- Ground cover density remains with the sprites thread (#228).
