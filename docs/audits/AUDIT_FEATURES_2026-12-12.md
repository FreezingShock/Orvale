# Perf audit: wind, touch, juicy feedback (12 Dec 2026)

Status: first pass, cloud box only (4 cores, Linux, lavapipe software GPU). Nothing here was timed on the PC. Base: main
`80e9d82` (before) against `f4aeea6` (after #1112 juicy hits, #1113 reactive plants, #1114 tune). Weather, ambient life,
camera, pickup, drops and crit glow had not merged at this pass; they get their own sections below as they land.

## Findings

| Feature | CPU cost | GPU cost | Verdict |
| --- | --- | --- | --- |
| Particles (#1112, #1114) | Pool cap is 900. `particles_bench` at 600 particles: step 0.0035 ms, draw 0.069 ms per frame (streaks 0.0039 / 0.087 ms). At the cap that is about 0.15 ms worst. Break chunks, landing dust, crit and level-up bursts all draw from the one pool, so a chain-break cannot exceed the cap. | 21k vertices for 600 particles | Fine. No toggle needed. |
| Footprints (#1112) | 2 particles per step, 6 s life, so a few dozen live at most | none measurable | Fine. |
| Wind CPU (`wind.rs`, #1113) | One `Wind::step` and `pack` per frame; leaf pool cap 160. `creatures.shown()` allocates a small Vec per frame in `frame.rs`. | uniform buffer 4864 to 4960 bytes | Negligible. |
| Wind GPU, plants (`fine.wgsl`) | n/a | extra gust (4 sines) and touch loop per plant vertex | See A/B. |
| Wind GPU, leaf cards (`shader.wgsl`) | n/a | `leaf_motion` (gust plus tremble) per card vertex in range | Needs a real GPU run. |

## A/B on the software GPU

`preset:plants_meadow`, seed 7, 1280x720, `TERRANE_CAPTURE_HOLD=25` settled frame log, `TERRANE_WIND` on against `off`,
two runs of about 12 settled windows each. Median p50 frame time: wind on about 425 ms, off about 402 ms, so wind costs
about 5% on lavapipe. Window to window spread is 370 to 470 ms, so treat 5% as an upper-bound hint, not a number.
Lavapipe runs vertex shaders on the CPU, so this over-states a 3060 Ti's cost; the PC run decides.

## Change in this PR

`fine.wgsl`: `touch_push(anchor)` was called twice per plant vertex (once for the push, once for the press). It is now
called once. Pixel diff of `plants_meadow+push=-229_134_-229+wind=0.8` before and after: empty (identical). The cloud A/B
cannot resolve a gain this small.

## Recommendations

1. PC job (queue through the coordinator): `TERRANE_WIND=off` against default on `plants_meadow`, a forest preset and
   `spawn`, 3 runs each, `TERRANE_GPU_TIME=1`. Ship wind as is if the GPU cost is under 0.3 ms.
2. If the leaf cards cost too much, compute the gust per card on the CPU side of the mesh (one value per card) instead of
   per vertex. That changes nothing visible if the sample point is the card centre, which it already is (`at`).
3. Add the weather rain column pass to the same PC job when it merges: heavy rain over dense forest is the worst case
   (full-screen rain plus leaf-card wind).

## Still to audit

Weather (rain and snow, occlusion grid, ripples), ambient life #1120, pickup feel #1117, drops #1119, camera feel #1116,
LOD stripe cap #1118, crit glow #1121, the watershed overhaul (generation cost and seams).
