# Shift bar placement

Status: Planned. Waiting on Nate's pick. The shipped default is `Stack` (`crates/terrane_app/src/hud/stack.rs`, `DEFAULT`).

## Options (captures in /mnt/project-files/hud-stack/)
- Stack: the sprint bar in the strip above the vitals row, with the item title above it. The shipped default. Read
  from `hud_shift_stack` and `hud_stack_all`.
- Ring: a ring round the screen centre, filling clockwise from the top. Read from `hud_shift_ring`.
- Beside: a tall bar at the hotbar's left end, filling up from the bottom. Read from `hud_shift_beside`.

## Why
The sprint bar, the item title and the vitals row all sat above the hotbar and measured their own offsets. The title
(hotbar top minus 10) and the vitals row (hotbar top minus 8 to minus 42) overlapped. One layout in `hud/stack.rs` now
gives every piece its place.

## To change the default
Change `DEFAULT` in `hud/stack.rs`, and mark this file Decided with the choice.
