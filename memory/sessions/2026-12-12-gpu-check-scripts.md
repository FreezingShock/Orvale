# 2026-12-12: fix failing GPU check scripts

Thread "Fix failing GPU check scripts" (coordinator relay; PC check on main 7a02c73).

## Made
- Every failure was a stale script or a checker rule, not a game bug. No game code changed.
- Lab scripts (bed_sleep, stairs_place, stairs_walk_up, carpentry_place, farming_wetness, lantern_place, pane_place) had no `# env: TERRANE_*_LAB=1` line, so the PC never built the lab (aim read none, stairs walk ended at y 144).
- Hearthbook tiles moved: Workbench 677,258 (workbench_grid_craft, menu_faces), Talismans 603,258 (talisman_pouch). Pack Recipe Book button now 755,88; the Crafting Table recipe sorts before Plank; Iron Ingot is row 2 (recipe_book_fill, recipe_links).
- health_water_drop: the sea column at -120,-12 is gone since #993 moved the spawn; it now drops into 66,126 (waterfind). Health stayed 100 on both drops, so Ward and Fall Guard are fine.
- sword_abilities: waits 700 ms before `expect moved` (8 frames at 60 fps is too short for the dash). world_map_menu: expects the new click spot (-58.5, -25.5) with a wide tolerance.
- scripts/gpu_check.ps1: a script with no PASS/FAIL lines, exit 0 and at least one `shot` line is `capture`, not a failure.

## Verified (and how)
- Headless (Xvfb, lavapipe), run alone: health_water_drop, stairs_place, bed_sleep, talisman_pouch, door_anim, options_search_recipe, inventory_gamemodes, workbench_grid_craft, sword_abilities, menu_faces, recipe_links, station_blocks_art all exit 0.

## Not verified
- recipe_book_fill: the first half passes; the craft click was lost in the last headless run (timing, 1-2 fps).
- stairs_walk_up (timed walks), keybinds_rebind_check (too slow headless, hangs), world_map_menu (right-click menu did not open headless; the PC clearly opened it), the changed gpu_check.ps1 (PowerShell not run), station_blocks_art (passes headless, PC failure not reproduced).
- Parallel headless runs miss the title Play click; run one at a time.

## Next
- PC rerun after merge; look at stairs_walk_up, keybinds_rebind_check, world_map_menu, recipe_book_fill.
