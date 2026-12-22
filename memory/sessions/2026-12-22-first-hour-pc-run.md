# Guided first hour: fixes from the PC run

## Made
- A script's end or `quit` runs `shutdown()`, as closing the window does, so it saves.
- `wait_guide <n> <ms>`; the first hour scripts wait on state, including the gateway (`conjure 3 keep`,
  `wait_far_side`, `wait_dimension`).

## Verified
- Headless: give then immediate quit, relaunch finds the item. Relaunch pair passes. Full ten steps: no failures.
- Play already saves every 30 s and on losing focus (`AUTOSAVE_EVERY`), so a crash loses at most about that.

## Not verified
- The PC run of the new scripts.

## Next
- PC run of `first_hour_full` and `first_hour_relaunch_a` then `_b`.

## Lessons
- scripts: "A script quit used to skip the save" added to `docs/pitfalls/input-scripts.md`.
