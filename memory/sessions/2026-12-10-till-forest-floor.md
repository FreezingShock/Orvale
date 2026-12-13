# Till forest floor and coarse dirt (10 Dec 2026)

## Made
- `farming::tillable` now accepts `forest_floor` and `coarse_dirt`. Worldgen paints these over grass in forest and
  steppe patches (`terrain.rs` cover), so a hoe on a grass-looking cell did nothing. Test asserts both.
- Three farming input scripts (`farming_till`, `farming_pour`, `farming_crops`) stood at -4 55 -14, a forest cell whose
  cell above is canopy, so the till is refused there. They now stand at the seed 7 spawn, -19 55 4, aiming at open ground.

## Verified (and how)
- `cargo test --release -p orvale_core farming`: 6 passed, 0 failed (Linux).
- Headless (Xvfb + lavapipe), `target/release/terrane_app 7` after the change: `farming_till`, `farming_pour`,
  `farming_crops` all PASS (report.txt, expect aimed tilled_dirt).
- Probe at the spawn: aimed forest_floor before the click, tilled_dirt after a right-click with the hoe.

## Not verified
- The before state at the spawn was not run on the pre-fix binary. The earlier FAIL (got forest_floor) came from the
  -4 -14 spot, which is canopy.
- Windows and macOS builds: CI only. The look of tilled forest floor is not checked.

## Next
- The other input scripts were not swept after 7 (the sweep was killed when the binary was rebuilt). The rest are in
  docs/workflow/input-scripts/; farming_wetness and the pack, inventory and door scripts are still unchecked.
