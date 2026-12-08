# Shift bar placement

Status: Decided (Nate, 8 Dec 2026, in thread): two placements, Stack and Beside, chosen in Options > Interface > Shift
bar. Stack is the default. Ring is not wanted.

## Options (captures in /mnt/project-files/hud-stack/)
- Stack: the sprint bar in the strip above the vitals row, with the item title above it. Default. `hud_shift_stack`.
- Beside: a tall bar at the hotbar's left end, filling up from the bottom. `hud_shift_beside`.
- Setting: `shift_bar` in the settings file (0 Stack, 1 Beside), shown as a row under the FPS counter.
  Capture: `options_shift_bar_setting.png`.

## Why
The sprint bar, the item title and the vitals row all sat above the hotbar and measured their own offsets. The title
(hotbar top minus 10) and the vitals row (hotbar top minus 8 to minus 42) overlapped. One layout in `hud/stack.rs` now
gives every piece its place.

## To change the default
Change `DEFAULT` in `hud/stack.rs` and this file's Status line.
