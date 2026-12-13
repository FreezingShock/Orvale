# 2026-12-12: GPU check scripts, second pass (PC run on 5927e8f)

## Made
- gpu_check.ps1 runs each input script in its own empty working folder. The PC screenshots showed the plaza already holding the crafting table and anvil (and Winter day 15 on the clock): the game keeps edits and the clock in saves/ next to the working directory, so one script's placements broke the next (aimed none, counts off by one, pack open).
- keybinds_rebind_check waits 400 ms before each `expect bind` (the PC shot showed Ctrl+P while the check read KeyW).
- door_anim walks 500 ms, not 1500 ms (at 250 fps it walked 7 blocks past the door).

## Verified
- Read the PC reports and screenshots the coordinator relayed. Nothing run here.

## Not verified
- The PowerShell change was not run. The keybinds wait is a guess from one screenshot. bed_sleep, break_hold_door, door_swing, inventory_gamemodes, menu_faces, options_search_recipe, recipe_links and station_blocks were not read from the PC; the shared cause (saves) is inferred.

## Next
- PC rerun; if a script still fails, read its report.txt and first shot.
