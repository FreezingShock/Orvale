# Session: move_after_menus timing (8 Dec 2026)

Base: origin/main 112a5d8. PC GPU check on e38cad7 failed move_after_menus: moved 0.31-0.37 blocks, expected 0.5.

## Made
- `docs/workflow/input-scripts/move_after_menus.input`: each walk is `wait_ms 600` (wall clock) instead of `wait 90`
  (90 frames). A frame count makes the distance depend on the PC's frame rate.
- Hearthbook (M) section: asserted `expect pack open`, which was a mislabel. Now `expect book open`. The close is not
  asserted: M and Escape both left the book open in this run, so that walk runs with the book open. The header says so.

## Verified (and how)
- Headless Linux, Xvfb, release build of terrane_app at 112a5d8 plus this change, seed 7 (the GPU check's seed): 14 PASS,
  0 FAIL, exit 0. Before the change the same run also passed, moving 1.2 to 2.8 blocks.
- `cargo test --release -p terrane_core`: passes (script-only change; no Rust touched).

## Not verified
- The cause on the PC. The PC log is not reachable from here. The 0.31-0.37 result is consistent with a short frame-counted
  walk on a fast GPU, but it could also be a wall ~0.35 blocks ahead on the PC. The wall case would still fail after this fix.
- Whether e38cad7 (slab spans) or another merge changed the spawn area. Not bisected: headless passes on 112a5d8.
- The M/Hearthbook close. Escape and M did not close it in the headless run; the open state is not explained here.

## Next
- Next PC GPU check after this merges: if move_after_menus still moves under 0.5, check for a wall at spawn (seed 7) and
  the feet numbers in the script report.
- Decide whether the Hearthbook closes on M in the real game (it may need a different key or a click).
