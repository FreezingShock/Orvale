# Sky and post effects: cost, change, limit (11 Dec 2026)

Ask (Nate): 10x faster, or prove the limit. Standing rule (Nate, 11 Dec): ship every change that leaves the picture
unchanged; skip anything that changes the look. Cloud box only (4 cores, lavapipe software GPU): no PC or Mac numbers.
Everything below marked "lavapipe" is a CPU-rasterised ratio, not GPU milliseconds.

## Where the 8-9 ms of god rays went (code read, `godrays.wgsl`)
The march ran 32 samples per pixel. Each sample that hit open sky called `cloud_cover`, which runs two `slab_density`
calls, each two `avn3` (8 integer hashes each) = about 32 PCG hashes (~30 ALU ops each) per sample, so about 1,000 ALU
ops per sample and about 30,000 per pixel, plus the per-sample inverse view-projection (`pixel_dir`). Cloud cover is a
smooth function of the view direction and the frame's clock only. It does not depend on the pixel, so 32 evaluations per
pixel recomputed a value that varies slowly across the screen.

## Change (merged-ready, on by default, `TERRANE_GODRAYS_COVER=0` turns it off)
Cloud cover is drawn once a frame into an R8 target a quarter the width and height (1/16 of the pixels, one evaluation
per texel). The march reads it with one bilinear fetch per sample. Cloud noise work per full-size pixel falls from 32
evaluations to 1/16 of one: 512x less noise ALU. What remains per sample is one depth load, one bilinear fetch, and a
few ops.

Look check (headless, 1280x720, lavapipe, same build, toggle only): sky_rays max 3/255 (92 px above 2), godrays_forest
max 1/255, sky_golden identical. That is below visible, so it ships under the standing rule.

## Measured (lavapipe, `sky_rays`, whole frame p50)
| Run | Frame ms | God ray pass ms (vs off) |
| --- | --- | --- |
| rays off | ~875 | 0 |
| before | ~1,090 | ~215 |
| cover on | ~980 | ~105 |

So the pass is about 2x cheaper here, not 512x. Reason: on a software rasteriser the per-sample depth load and the
bilinear fetch are as costly as ALU. On a real GPU the ALU share is much larger (30,000 ops against 32 fetches), so the
real gain should be bigger, but that is **unmeasured**: the PC batch below decides.

## The limit (why not 10x on the pass yet)
After the change the pass is a gather: 32 dependent-free fetches per pixel (depth + cover). Bandwidth floor at 1080p:
2.07 M pixels x 32 depth reads x 4 B = 265 MB/frame of cache-friendly reads, which is well under 1 ms at the 3060 Ti's
448 GB/s even uncached. So the remaining ceiling is texture-unit throughput, probably 1-2 ms, which would be about 4-8x
down from 8-9 ms. Past that needs fewer samples or half-resolution marching. I measured half-resolution
(`TERRANE_GODRAYS_HALF=1`): max 24/255 and 626 pixels above 8 on sky_rays, a visible change at shaft edges. By the
standing rule that is skipped until Nate says yes. It would cut the remainder by about 4x on top.

## Not changed, and why (the sky pass itself, ~9 ms)
`sky_full` costs per sky pixel: `vol_clouds` 20-40 steps; each active step is 5 `avn3` for the low slab (40 hashes),
light steps add more inside cloud. That is about 400-1,600 hashes per pixel (12k-48k ALU ops). The look-neutral levers
were checked:
- Weather and wind are per frame constants but cost ~10 hashes against thousands: not worth it.
- Early exit exists (`trans < 0.03`). Steps outside the two slabs already return after a range test.
- A cheaper hash or a baked 3D noise texture changes the noise values or tiles: look change, needs Nate's yes.
- A direction-keyed sky cache (cube map refreshed over several frames) changes star sharpness and cloud detail unless it
  is stored near full resolution (about 1.5 M texels), so the saving is only in the temporal amortisation. Look risk
  on the sky Nate calls phenomenal: skipped.
- `TERRANE_SKY_HALF=1` exists (half-res sky); known look change, left as it was.
So the sky pass has no look-neutral 10x. The honest limit: its cost is the cloud noise itself, and cutting that means a
change to the noise or the resolution, both of which change the picture.

## PC batch (add to the verify plan section 7)
1. `TERRANE_GODRAYS_COVER=0` vs default, fly the plaza at sunset and `sky_rays`, GPU timer on (`TERRANE_GPU_TIME`):
   record the `godrays` and `sky` bucket ms. Expect godrays 8-9 ms down to 1-3 ms.
2. Same on the Mac (8 GB) for memory: the target is 1/16 screen, R8, so ~130 KB at 1080p.
3. Diff the three presets again on the GPU; a real GPU should match lavapipe within 3/255.
4. If godrays stay above 2 ms: ask Nate about `TERRANE_GODRAYS_HALF` default on.
