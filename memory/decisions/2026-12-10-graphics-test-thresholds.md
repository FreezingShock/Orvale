# Graphics test: judge the slowest view, with a 75 fps comfort bar

Status: Decided (first PC numbers; to be re-checked with the per-view split and a Mac run)

## Decision
`graphics_preset::Sample` gains `fps_min`, the rate in the slowest quiet three-second window (about the heaviest of the
three views). Recommendations use it:

- smooth = `fps_min >= 60` and p95 frame <= 25 ms.
- comfortable = `fps_min >= 75` (`COMFORT_FPS`) and p95 <= 25 ms.
- Medium comfortable: test High; High comfortable: High, else Medium. Medium smooth but not comfortable: Medium.
  Medium not smooth: test Low, recommend Low.

The preset values are unchanged.

## Why
- First PC run (RTX 3060 Ti, 1080p, build c3178e59, one run each): Low 108 to 124 fps, Medium 85 to 106, High 74 to 98.
  Under the old rule (mean of the windows, 60 fps) High passed with room, which is a generous call for a mid-range card.
- The benchmark holds still poses with nothing loading. Play also streams chunks and draws creatures and the HUD, so a
  quarter of room over 60 fps is the bar. A mean hides the heavy view, which is where the player's frame rate dips.
- With the slowest view as the judge, a 3060 Ti lands on Medium (85 fps floor) and High misses by about one frame
  (74 vs 75). That is close; one run says little. The reason line says so in numbers.

## Not decided
- High is only about 10% slower than Medium on that card, so the step is small. A heavier High (render distance 10) was
  not tried: it needs its own measurement.
- Whether the window minimum is too noisy on a single run (a hitch in one window lowers it). Needs repeat runs.

## Supersedes
The thresholds part of `2026-12-10-launcher-graphics-presets.md` (mean fps >= 60, 25% headroom on the mean).
