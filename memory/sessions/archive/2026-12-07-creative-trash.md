# Session: creative trash and Shift-click clear (2026-12-07)

## Made
- Drag a bag or hotbar stack from the creative window's hotbar and release it over the creative grid: the stack is
  thrown away. The grid lights red while a drag is over it. Gear is never thrown away this way.
- Shift-click a bag or hotbar slot in Creative mode to clear it. Survival never clears on Shift.
- Code: `slots::discard` (orvale_core), `hud::shift_clear`, `Hud::creative_trash` and `Hud::shift_held` (terrane_app),
  and the creative hotbar now starts drags (orvale_game `menu/creative.rs`).
- Fix: `app/input.rs` dropped Shift (and Ctrl, Alt) from the held keys while a menu had the keyboard, so Shift-click
  never saw Shift in the creative window. Modifiers now pass through that guard.

## Verified (and how)
- `TERRANE_INPUT=docs/workflow/input-scripts/creative_trash.input`: 8 of 8 PASS (198 to 99 by dragging to the grid;
  99 to 198 and back to 99 by Shift-click). Shots in /mnt/project-files/creative-menu/trash_*.png.
- `cargo test -p orvale_core -p terrane_app -p orvale_game`: pass. Three new `slots::discard` tests pass.
- Clippy: no new warnings in the touched lines. Pack warnings at lines 325, 590, 597, 842 and 847 were already there.

## Not verified
- The red trash hint while dragging over the grid: not captured (the script's drag is instant).
- Real mouse Shift-click on the PC (winit modifiers, not the script path).
- The PC GPU check.
