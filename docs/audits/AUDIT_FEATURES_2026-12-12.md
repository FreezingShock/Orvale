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

## Fourth pass: weather (#1123, `87d470c`)

Cloud box, CPU only, by diff and bench. The GPU side (one rain quad per grid column, 2,304 quads with 6 vertices each, the
`sky_open` grid lookup in the world fragment shader, puddles and rain rings) needs the PC job the coordinator queued;
`TERRANE_WEATHER=off`, `TERRANE_RAIN_COLUMNS=off` and `TERRANE_RAIN_FX=off` already split the pieces for that A/B.

| Piece | Cost | Verdict |
| --- | --- | --- |
| Rain height grid, full repack (`rain_grid.rs`) | New `rain_grid_bench`: 0.41 to 0.48 ms per repack (2,304 columns, each scans up to 10 chunks). A chunk arriving under the grid forced a full repack, so streaming could pay it every frame. Idle frames: 0 ms. `packed()` copy: 0.0005 ms. | Fixed in this PR. |
| Rain height grid, after the fix | A chunk change repacks only the columns under that chunk column (256 at most), up to 6 chunk columns, then a full repack. Output is identical (`a_partial_repack_equals_a_full_one`). About 9x fewer lookups per streamed chunk. | Fix. |
| `RainGrid::cover` | 113 columns a frame. | Fine. |
| Rain splashes and drips (`weather_fx`) | Full rain adds about 55 splashes a second, 3 to 4 particles each, short lived: about 50 alive, into the shared 900 pool. | Fine, but see the pool note in the second pass. |
| World fragment shader | `sky_open` is looked up only when wet, snow or winter is on ("a dry day pays nothing"). In winter it is on all season. | PC check: forest in winter and in rain. |

## Sixth pass: graded rivers and carved valleys (#1159, branch `claude/project-thread-j8uoet`, `af6f22e`)

Generation costs +13% instructions on callgrind `bench 7`, mostly `rivernet::sample`. A bench (an ignored test, `river_sample_bench.rs`, prints a checksum so builds can be compared) runs
`landform::river_under` over 360,000 points. It needs #1159's `river_under`, so it is not on main yet; the source is kept in
the project files (`perf-audit/river_sample_bench.rs`) to add to `crates/terrane_core/tests/` once #1159 merges. Cloud box, seed 7.

| Measure | Value |
| --- | --- |
| Time per sample | 450 ns with no cap, 520 ns with the `shape` cap (run to run spread under 2%) |
| Instructions per sample | about 4,600 in `sample` itself (74% of `river_under`); `river_warp` 5%, `fbm` 2% |
| Segments per call | 20 in the tile, 16 inside their box, 5 to 6 measured with `seg_distance` (8 pieces each) |

So the cost is `seg_distance`: five or six segments, eight line pieces each. `sample` is already tiled, bounded and
pruned in two passes, so the cheap early-outs are taken.

Tried, and why nothing was shipped:

- Dropping the per-call `Vec` of candidates (walk the tile twice, work the bound out each time): checksum identical, but
  15% slower. The allocation was not the cost. Reverted.
- Measuring only the two line pieces beside the nearest vertex instead of all eight: 492 and 1,028 of about 3.6 million
  calls gave a different nearest point, so the world would change. Not look-neutral. Reverted.
- Memoising `Terrain::surface` (`TERRANE_SURFACE_MEMO=1`) already exists and was 4 to 7% slower on the PC (10 Dec).

Options that keep the picture and are worth a PC run, in order:

1. `TERRANE_RING_FROM_CACHE` on by default (#1015, digests equal): it cuts the `shape` calls that call `sample`, and was
   already measured at -3.3% Ir before #1159. Under the rule that perf must not drop, this is the way to pay for the +13%.
2. A per-segment bound that is exact: store each line piece's box and skip a piece when the point's distance to its box
   exceeds the best found so far. Exact, but about the same flop count as the piece itself, so only a win if boxes are
   tight; needs a bench on the branch.
3. Cache `river_under` per 4 by 4 block cell for `river_strength` (vegetation). That changes results unless the cell is
   sampled exactly, so it needs Nate's yes.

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

## Seventh pass: watershed part 3 (#1172) and what graded rivers cost in wall time

`parbench 7 4` (4 threads, cold, includes generation), fresh build of each commit, runs alternated on the same box:

| Commit | Faces | total s (runs) |
| --- | --- | --- |
| `1ea3bf9` (before #1159) | 1,838,805 | 1.51, 1.63 |
| `e389e66` (#1159 merged) | 1,940,728 | 1.96, 2.07 |
| `be54ab5` (main when measured) | 1,940,728 | 2.03, 2.27 |
| main against #1172's branch (4 runs each, alternated) | 1,940,728 against 1,943,241 | 1.99 against 1.99 (medians) |

- #1172 (hanging valleys) is flat in load time, as the rivers thread's callgrind said (+0.1%). Pass.
- #1159 is not flat in wall time: about +27% on this 4-thread load (prepare 1.14 s to 1.58 s), with 5.5% more faces. The
  callgrind +13% instructions undersells it, perhaps because each thread builds its own river cells (thread-local memos).
  On the 24-thread PC the share may differ; the PC `parbench` and cold-load numbers decide.
- Line profile of `river_under` (360,000 points, `river_sample_bench`): `sample` is 2.28G of 4.5G instructions, 3,200 per
  call. Of that `seg_distance` lines are about 0.74G (16% of the whole), the `cell` memo lookup about 0.33G (455 per call,
  the Rc clone and thread-local access), the rest spread over bounds, `lerp`s and building `Near`.
- A branch-free `seg_distance` (all eight pieces first, then the first nearest) gives the identical checksum but no speed
  gain (about 1% slower). Not shipped.
- Warning for anyone repeating this: copying `target/release/parbench` between checkouts gave two binaries that were not
  what their names said, and a bogus "2x slower since 6334dca". Rebuild per commit and compare the face counts above
  before trusting a time.

Next cuts to try, all bit-identical: keep the current cell in the caller instead of looking it up per sample (saves the 455
per call), and check `parbench` at 24 threads on the PC to see whether per-thread cell building is what costs wall time.

## Eighth pass: where #1159's cost goes, and #1198 (13 Dec)

Callgrind, `parbench 7 1` (seed 7, the app's view, 3,056 chunks), fresh builds per commit.

| Build | Instructions |
| --- | --- |
| `3f611d4` (before #1159) | 211.5G |
| main at `14f1fbd` (after #1159) | 243.8G (+15%) |

By function, self cost: `rivernet::sample` +34.3G (new, 14% of the load). Everything else moves by under 1G:
`mesh_padded_core` +0.7G (water extra under 0.5%), `fbm` +0.3G, `water_depths` +0.03G. So the extra cost is the
per-column river search (about 5,900 instructions a call, 6.6M calls), not the valley carve, the water meshing or the land
detail. The PC's +28% wall is larger than +15% instructions, so each call also misses cache more on the PC.

Tried, output identical (digests of seeds 7, 2026 and 1 equal to main), not shipped:
- Direct-mapped memo of `river_under` by (seed, point, cap): 244.3G to 242.3G (-0.8%). Generation already avoids most
  repeat asks, so there is little to reuse.
- `near_ocean` read once per 2x2 cell with a memo (Nate OK'd the small world change, 13 Dec): with the memo above 240.6G
  (-1.5%). Estimated 6.5% before measuring was wrong. Digests change (seed 1 `4a5eef...` to `aaad23...`).
  Patches: `/mnt/project-files/perf-audit/river.patch` and `near.patch`.

Open idea (a look change, needs Nate): sample rivers once per 2x2 columns and interpolate. `sample` is 14% of the load,
so removing three quarters of the calls is worth about 10% of load (most of #1159's +15%), at the cost of softer bank edges.

#1198 (meanders, deltas, braids), `TERRANE_RIVER_SHAPES` on against off on main at `f0dca84`: 238.3G against 235.8G
(+1.1%). Faces are not compared here. Pass: cheap enough to keep on.

## Still to audit

Camera feel #1116 (open), crisp stops #1170 (open), water streaks #1167 and camera cycle #1169 (merged, quick look). Rain trims (#1155) on a real GPU.
