# Night sky: cost, change, limit (12 Dec 2026)

Ask (Nate): make the night sky (stars, galaxy, constellations, spin, aurora) as fast as possible, 10x or a proven
limit, with no change to the look. God rays and clouds were done in `AUDIT_SKY_PERF_2026-12-11.md`; not repeated.
Cloud box only (4 cores, lavapipe software GPU, 1280x720). Every number is lavapipe frame time, not GPU ms.

## Result
`TERRANE_STARS_FAST` (on by default, `0` = old path). Night sky share of the frame on `night_sky_up+h=22`:
**258 ms -> 160 ms, 1.6x**. Whole frame 347 -> 249 ms (p50 of 4 settled windows each, alternating runs).
Not 10x. Why not is below.

| Run (lavapipe, frame p50) | ms |
| --- | --- |
| old path | 343-351 |
| fast path | 247-251 |
| no stars, no aurora (diagnostic build, not shipped) | ~89 |
| no stars, aurora on (diagnostic) | ~171 |

So on the old path stars+galaxy+constellations were ~165 ms and aurora ~82 ms of a 336 ms frame.

## Look proof
Same build, toggle only, 9 presets (night at 22:00, 01:00, 03:00, 04:00, seam view, aurora at 23:00, village night,
dusk, noon). Max difference 1/255 on every sky pixel; 0 pixels above 1 in any sky view. 13-16% of night sky pixels
move by exactly 1 (an 8-bit rounding flip; the sky's own dither is +-0.5 step). The village shots show a 2-8 step
patch on the water in the bottom-left corner; it shows at noon too, where the night code does not run, so it is water
animation timing, not this change. Same-build repeat runs are bit-identical. Sheets (old | new | diff x255):
`/mnt/project-files/night-sky-perf/`.

## What the fast path skips (all in `atmosphere.wgsl`)
Bound used everywhere: `STAR_EPS` = a quarter of an 8-bit step, after the tone curve (slope <= 1.1).
1. **Star cells.** Each of the 3 star layers sums 8 cells (7 hashes each). A star sits 0.1-0.9 into its cell, so a
   neighbour across an axis is at least `wall + 0.1` cells away. Past 4.1 px even the brightest star (2.24 x 1.49
   twinkle) is under `STAR_EPS`, so that neighbour is skipped with no hash. Each kept star is then culled by its own
   magnitude before its twinkle `sin` and tint hashes.
2. **Constellations.** Position tests run before the cell hash, and a figure whose centre is more than
   0.16 rad + 12 px away is skipped (its stars lie within 0.155 rad of the centre; the widest glow fades by 12 px).
3. **Galaxy.** The 5-octave band noise is skipped past |b| 0.6 (band < 4e-4), the dust noise past |b| 0.28.
4. **Aurora.** A slice whose curtain bound is under `STAR_EPS / n` skips its 5-octave fold noise.

Tried and dropped: sharing the inner hash rounds between noise corners (14 PCG rounds instead of 24 per 3D lookup,
bit-identical). No gain on lavapipe; its compiler already merges them, and GPU compilers should too.

## The limit (why not 10x without a look change)
- **Star layers at fine scale.** At 1080p a 70-degree view gives ~770 px per radian, so a cell of the 140 and 300
  layers is 5.5 and 2.6 px wide. Every pixel is within 4.1 px of all 8 cells, so none can be skipped: 8 presence hashes
  per layer are the floor, because which cells hold a star is random. The only exact way past that is a precomputed
  star catalogue (presence, position, magnitude per shell cell) in a GPU buffer: about 2.3 M cells for the 300 layer,
  ~30-40 MB. That swaps ~21 hashes per cell for one load. Possible, exact, but large; not done here.
- **Galaxy and aurora are noise.** 5-octave value noise, 8 hashes per octave. A baked noise texture reads differently
  (filtering, tiling) and the aurora domain drifts with the clock, so a lattice texture cannot cover it exactly.
  Look change: needs Nate's yes.
- **Temporal reuse** (draw stars every other frame, reproject) changes twinkle and edges. Look change.
- **Half resolution** exists (`TERRANE_SKY_HALF`) and blurs pin-point stars. Look change.
So the look-neutral ceiling on this path is roughly what shipped, plus the star catalogue (estimated 1.5-2x more on the
star layers, unmeasured).

## PC batch (one job, queue through the PC thread)
`scripts/bench_night_sky.ps1` after a release build: 3 presets x 3 reps x fast 0/1, 1920x1080, vsync off (capture
mode), settled frame log p50. Writes `target\pc-out\night-sky\summary.csv` and prints medians. Expect the GPU gain to
be at least the lavapipe ratio, since the skipped work is pure ALU. Also diff one night preset on the GPU (expect
max 1/255).

## Round 2 (12 Dec, after the PC numbers)
PC, 3060 Ti, 1080p, frame p50 (fast 0 -> 1): night_sky_up 26.3 -> 20.0, night_seam 28.5 -> 22.3, sky_aurora
28.9 -> 24.1 ms. A day view is 4-6 ms, so the night parts still cost ~15-18 ms. The fast path was already the default.
- Each star is now culled on distance before its magnitude hash (exact bound, 4.1 px). Lavapipe: no measurable change;
  diffs still max 1/255 on all sky presets.
- `TERRANE_SKY_DIAG` + `bench_night_sky.ps1 -Split` measure each part on the GPU (galaxy, star layers,
  constellations, aurora). The star catalogue (30-40 MB, large change) is only worth building if the star layers are
  the biggest share there; the split decides it.

## Round 3: the GPU split, and the aurora limit
PC split (main 80fa9a5a, 1080p, vsync off, p50 over night_sky_up + sky_aurora): frame 13.86 ms. Dropping each part:
galaxy -0.04, star layers -1.1, constellations -0.1, aurora -5.1, all four -7.2 (floor 6.7 ms). So the aurora is
~70% of the night sky cost, and the star catalogue (worth at most ~1 ms) is **not worth building**.

Aurora per slice is one value noise plus two 5-octave noises (the fold one is already skipped where the curtain is dark).
The look-neutral levers are gone. Measured on a NumPy copy of the shader (`tools/sky/aurora_model.py`, 640x360,
after the tone curve):
| Candidate | Max diff | Pixels > 1/255 |
| --- | --- | --- |
| Half-resolution aurora, bilinear up | 60/255 | 12% |
| Fold noise 4 octaves (of 5) | 24/255 | 31% |
| Fold noise 3 octaves | 70/255 | 41% |
| Same pixel, aurora one frame (1/60 s) old | 1.1/255 | - |
So space and octave cuts are visible. The only near-neutral one is in time: the aurora drifts slowly, so a frame-old
value is within ~1/255. A cache that refreshes half the pixels each frame while the camera is still would halve the
aurora cost when standing or looking around slowly, and fall back to full cost while turning (worst case unchanged).
That is a look change by the strict rule (up to ~1/255 when still, more if extended to reprojection), so it waits on Nate.
