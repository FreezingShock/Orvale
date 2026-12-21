# 13 Dec 2026: worker-priority toggle for the HUD-pass stalls

## Made
- `TERRANE_LOW_PRIORITY_WORKERS=1` (off): world thread and `terrane_core::par` pool run below normal priority.
  Windows `SetThreadPriority(BELOW_NORMAL)`, Linux nice +5, macOS nothing. Generic hook `par::on_worker_start`.

## Verified (and how)
- PC runs 6 and 7 (hud-pc-6/7.zip): HUD pass mean 2.4 ms (closure 1.05, tessellate 0.98). Stalls of 100 ms-3 s are
  not in any single timed step; some sit between timers (hud run 508 ms, every step under 30 ms). Read: main thread
  held off the CPU, not slow HUD code. HUD code cannot give 10x: about 2 ms is left to cut.
- Linux headless: thread nice values world 5, terrane-par 5 with the toggle; seed_switch_twice runs.

## Not verified
- Any effect on the PC. Windows code compiled only by CI.

## Next
- PC A/B: long_play_audit with TERRANE_AB_UI_TIMING=1, toggle off then on, Nate off the PC. Compare hud run >80 ms
  count, frame p99 and load times (lower worker priority could slow streaming).
