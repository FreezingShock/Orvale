# Graphics preset values: clouds and leaves are the cost, so the presets differ there

Status: Decided (from 3060 Ti runs; Mac and a weaker GPU still to check)

## Decision
| Preset | Render distance | Detail levels | Leaves | Clouds | Smooth lighting |
| --- | --- | --- | --- | --- | --- |
| Low | 4 | 4 | Fast | Off | off |
| Medium | 6 | 5 | Balanced | **Low** (was High) | on |
| High | **10** (was 8) | 6 | Fancy | High | on |

Thresholds are unchanged (`2026-12-10-graphics-test-thresholds.md`: smooth 60 fps, comfortable 75 fps in the slowest view).

## Why (RTX 3060 Ti, 1080p, same build, 2 runs each, leaves view = slowest)
- Repeats of the old presets: leaves view Low 115 to 119 fps, Medium 82 to 83, High 77, High at view 10 73. Medium and High
  were nearly the same, so the preset step meant little.
- One change at a time from Medium (leaves view, base 86 to 88): clouds Off 102 to 104, clouds Low 93 to 95, leaves Fast
  93 to 94. Smooth lighting off, detail levels 4 and render distance 4 each moved 1 to 3 fps, which is noise.
- So clouds cost most (High to Off about 18%, to Low about 8%), leaf quality is second, and the rest are cheap on the GPU.
  Medium takes Low clouds (about 94 fps) and High keeps the expensive settings plus the longer view (about 73 to 77),
  so each step is roughly 20%: Low 117, Medium 94, High 73 to 77 in the forest view.
- Medium equals `Settings::default()` on every platform. The Windows and Linux default clouds change from High to Low
  (coordinator, 10 Dec, so a fresh install reads as Medium; easy to flip back). Saved settings files keep their value:
  only a new install, or a file with no `cloud_quality` line, gets Low.
- On this card the test recommends Medium: Medium's slowest view clears 75, High's does not (73).

## Not decided
- Whether the Windows and Linux default clouds should stay Low. It changes the out-of-box look; the coordinator chose it
  and Nate has not weighed in. To flip it back, set `cloud_quality: 2` in `Settings::default()` and Medium's clouds to 2.
- Render distance 10 costs only about 5% on the GPU but a lot more streaming and memory. The test measures settled
  frames, so it cannot see that. High at view 10 needs a load and memory check before the preset is called finished.
- A weaker GPU (to confirm Low and the Low-clouds Medium) and a Mac run.

## Supersedes
The values table in `2026-12-10-launcher-graphics-presets.md`.
