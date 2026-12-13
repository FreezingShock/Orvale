# Session: GPU check script fixes (7 Dec 2026)

Base: origin/main 5547b88. Failing PC check: bd2d124.

## Made
- `scripts/gpu_check.ps1`: input scripts run with `APPDATA` pointed at `<run>\script-appdata`, whose
  `Orvale\settings.txt` is `cheats = true`. Scripts no longer read or write Nathan's real settings.
- `creative_menu.input`, `creative_trash.input`: rewritten for #566. A grid click takes a stack into the hand;
  a click on an empty hotbar cell places it. The bag count stays 0 until the place.
- `pack_click_stack.input`: rows moved to bag y 402 and hotbar y 585 (the Pack sits 40 px higher than the script assumed).
- `docs/workflow/gpu-check.md`: step 7 names the isolated settings folder.

## Verified (headless Linux, Xvfb, release build of orvale_game at 5547b88, seed 7)
- creative_menu, creative_trash, pack_click_stack: exit 0 with cheats on.
- keybinds_rebind_check: exit 0 on the second run (one earlier run failed the Unbind click; not reproduced).
- chat_close_then_m: exit 0.
- workbench_grid_craft: exit 0 on the first run with no change.
- Failed before the rewrite: creative_menu and creative_trash without cheats; they never reached the creative grid.

## Not verified
- move_after_menus: timed out at 400 s headless (software GL, very low frame rate). Not judged. On the PC it moved 0.00
  with Nathan's settings, and the isolation above removes the W-unbound cause, but the PC run is the real test.
- The PC's own results. The PC run did not write its files to the project folder, so the reports were not read here.
- GPU image diffs (underwater, spawn, shadow_close). Re-baselining is Nathan's call after he looks at the pictures.
- Windows path for `APPDATA` isolation: not run on Windows.

## Next
- Next GPU check after merge: confirm the creative, pack and keybind scripts pass with the isolated settings.
- If move_after_menus still fails on the PC, check W in the script-appdata settings file: it should be default.
- Look at the image diffs and accept or fix them (`scripts/gpu_check.ps1 -Accept` after review).
