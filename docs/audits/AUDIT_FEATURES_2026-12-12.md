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

## Second pass: ambient life, pickups, drops, LOD cap, crit glow (main `87da127`)

Cloud box, CPU only. All of these were read at the diff and the ones with a per-frame loop were measured.

| Feature | Cost | Verdict |
| --- | --- | --- |
| Ambient life (#1120) | Caps total 119 critters, about 150 cubes. New bench `ambient_real_ground_bench` uses the real generator for the ground lookups, full caps, forest eye: 0.012 ms per frame (dusk) and 0.014 ms (noon), 1.7 to 2.0 ground (`Terrain::column`) calls per frame, worst frame 1.4 ms (first frame, cold). The flat-ground `ambient_bench` said 0.004 ms, so the generator lookups are about 3x the rest but still tiny. Fireflies add a billboard halo each (6 vertices, at most 34). `TERRANE_AMBIENT=off` and `TERRANE_AMBIENT_RANGE` already exist. | Fine. No change. |
| Pickup feel (#1117) | `glints` walks the drops once a frame (cap 256, a distance test each) and throws one particle per resting drop every 3.4 s: at most about 75 per second, about 34 alive. Pop sparks 3 to 6 more per pickup. | Fine. |
| Drops (#1119) | `floor_from` scans at most 48 cells down, once per broken block. `merge_drops` is O(n squared) over at most 256 drops, now every 0.1 s (was 0.2): at most 33k cheap iterations, only for resting drops of one material. | Fine. If a bench ever shows it, the fix is a bucket by item key. |
| LOD push cap (#1118) | One `max(length)` and one `min` per coarse vertex. | Fine on cost (not measured on GPU). |
| Crit glow (#1121) | One screen-edge quad, already in the HUD pass. | Fine. |

One shared risk: every effect above feeds the one 900-particle pool. When it is full, the oldest eighth (112 particles) is
dropped at once, so a chain-break during a fight can pop the oldest effects out early. Not a cost problem; if it shows
in play, raise the cap to 1,200 (the draw is 0.07 ms per 600).

## Third pass: deep water (#1126, `744c749`)

World generation changed (the sea shelves off faster, deeper lakes and rivers), so load cost was checked. `parbench 7 4`
(4 threads, cold, includes generation), 4 runs each, `6334dca` (before) against `744c749` (after): total seconds 1.75,
1.61, 1.62, 1.80 before and 1.67, 1.73, 1.84, 1.61 after. Medians 1.67 and 1.70, inside the 1.5 to 1.8 run-to-run spread, so
no load regression. Cloud box only.

## Still to audit

Weather #1123 (open), camera feel #1116 (open), the rest of the watershed overhaul. Wind and leaf cards and rain on a real GPU (PC job queued by the coordinator, per-pass GPU ms now available after #1125).

## Fifth pass: rain pass and wet surfaces, look-neutral trims

PC numbers from the coordinator (1080p, p50/p99): village dry 3.9/5.4 ms, rain 5.8/7.6 ms; forest dry 4.9/6.8, rain
6.7/9.1; rain columns off 4.9 ms in the village. So rain costs about 1.9 ms, about 0.9 ms of it the column quads and the
rest sky, fog and wet ground.

Changes (shader only, no look change):

- `rain.wgsl`: each pixel of a column quad ran all four streak loops, though a streak is a thin line and most of the quad
  is empty air. The lane test (`abs(uv.x - lane) >= w + px`, where the line is already exactly 0) now comes before the
  phase and length maths, so a pixel away from every lane skips it. Snow does the same: the flake shape is tested before
  the near-eye fade and `length`.
- `shader.wgsl`: `puddle` (a noise lookup) was computed twice per fragment, once for the albedo and once for the sheen.
  It is now computed once and passed to both.

Check: `weather_rain`, `weather_snow`, `weather_wet` and `weather_storm` with `TERRANE_RAIN_FX=off TERRANE_AMBIENT=off`
(the particles are random, so they must be off for a pixel diff; with them off two runs of one build are identical).
Pixel diff of before and after: empty in all four. Cloud box (software GPU), so the speed gain is not measured here.

PC job to confirm: p50 and p99 for village and forest in rain, three-way (`default`, `TERRANE_RAIN_COLUMNS=off`,
`TERRANE_WEATHER=off`), before and after this PR. Success is rain columns cost lower than 0.9 ms with the pictures equal.
Ideas not done because they change the look or need a PC to judge: fewer quads in light rain (skip columns with no
streak), a smaller radius (21 blocks), and a cheaper sky lookup for the wet sheen.
