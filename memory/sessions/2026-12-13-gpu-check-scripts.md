# GPU check scripts: stale coordinates (13 Dec 2026)

## Made
- Fixed six input scripts whose click coordinates were stale after UI changes. No game code changed.
  - Hearthbook tiles moved: Talismans (603,258) -> (565,258), Workbench (677,258) -> (640,258). Scripts: talisman_pouch, workbench_grid_craft, menu_faces, look_pass_talismans.
  - containers_furnace: the Furnace menu moved down; the output slot is at (805,293), not (805,237).
  - keybinds_rebind_check: Options gained a Performance tab (Controls tab is now y 319, not 263), the page grew, so the Walk forward row is reached by a 20-step wheel scroll and sits at y 314 (bind 686, Reset 803, Unbind 877). First wait raised to 12 s.

## Verified
- Each script run alone, headless (Xvfb + lavapipe, ORVALE_CONFIG_DIR with `cheats = true`, seed 7, plus the script's `# env:` lines) on main 67a36b5: PASS for talisman_pouch, workbench_grid_craft, menu_faces, containers_furnace, keybinds_rebind_check, bed_sleep, options_search_recipe, recipe_links, inventory_gamemodes, title_play_launch.
- Seven scripts run at once starve each other under lavapipe and give false FAILs (pack "closed", bed not aimed). Run them one at a time.
- bed_sleep and any script with a `# env:` header fails if the runner skips that header (TERRANE_BED_LAB).

## Not verified
- look_pass_talismans (capture only) was not run.
- Headless passes show logic, not timing or GPU look. The PC rerun is the real check.
- The 13 preset diffs against the 7 Dec baseline were not reviewed (no PNGs here); re-baseline needs Nate's eye, then `gpu_check.ps1 -Accept`.

## Next
- PC reruns the ten scripts above plus look_pass_talismans.
- Scripts that click fixed pixels break whenever a menu moves; prefer the filter/search boxes or an `expect`-guarded layout where possible.
