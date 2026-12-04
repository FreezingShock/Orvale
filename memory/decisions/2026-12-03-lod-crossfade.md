# LOD crossfade: each ring keeps its own fragments across the band, by a per-pixel dither

Status: Decided and built (PR "Crossfade LOD rings in a dithered band"). Supersedes the "Planned" dither entry in 2026-11-30-lod-transitions.md. Geomorphing stays rejected.

## Decisions
- **The band is one chunk of the coarser level, inside the finer ring's edge.** A coarse chunk is skipped only when it lies inside the finer ring's box, inset by its own size in x and z (no inset in y). The band is drawn by both rings. Ring edges sit on even chunk indices, so the inset stays chunk-aligned.
- **`lod::keep` decides which copy shows a fragment.** For a fragment at world position p and threshold t in [0, 1): the fine ring keeps it while `t < inset / coarse size`, the coarse ring keeps it from there on, where `inset` is the horizontal distance to the finer ring's edge. Exactly one copy draws each fragment for any t. Outside the band, nothing changes. `shader.wgsl` and `water.wgsl` mirror the function (`ring_keep`).
- **Threshold is a 4x4 ordered (Bayer) dither on the screen pixel.** Both copies use the same pixel's threshold, so the pattern is complementary.
- **The ring's level reaches the fragment as the draw's instance index.** CPU draws use `lod..lod+1`. The GPU culler writes the level as the fourth value of each indirect argument (`first_instance`). Water already carried its level in the vertex alpha, so it reads that.
- **Indirect draws need `INDIRECT_FIRST_INSTANCE`.** The GPU cull path is taken only when the adapter has it along with `MULTI_DRAW_INDIRECT`. Otherwise the CPU path runs, which needs no feature. Metal stays on the CPU path as before.
- **Ring footprints travel with the chunk selection, but are applied only once it is fully on screen.** The worker sends `Msg::Rings` after the queue and the stale list are empty, so the main thread switches boxes after the matching chunks and drops have arrived. Switching early could open holes while old chunks are still drawn.
- **Record grows to 48 bytes** (adds the level). `pool.rs` and `gpu_cull.wgsl` both carry it.

**Why:** the seam at ring edges in the water came from the seabed under translucent water being drawn at two levels of detail. A hard switch shows as a straight line. Nate chose to keep clear water and crossfade the rings, and the coordinator asked that the fix serve general LOD pop-in too. The same rule covers solid terrain, leaves and water.

**Cost (bench, seed 7, camera at origin, one thread):** 2744 chunks before, 3056 after (+11%, the coarse band chunks). Generate 1.85 s before and 2.00 s after. Mesh 3.34 s before and 3.56 s after. Timings on this machine vary by 5 to 10% between runs, so treat the +7 to 8% as an estimate.

**How to apply:** change ring boxes only through `lod::Hold` and `lod::bounds`. Keep `keep` and `ring_keep` identical. A new shader that draws chunks must read the instance index and call `ring_keep`, or it will show both copies. Do not send new ring boxes before the chunks they describe.
