# 12 Dec 2026: LOD band seams (see-through ground)

## Made
- `seamscan` bin (terrane_core): CPU raster of the real meshes with the shader's dither; counts downward rays that hit no ground.
- `lod::keep` and `ring_keep`: coarse copy stays through the band, yields a whole coarse chunk inside the finer ring. `vs_main` pushes a chunk back 0.2% per level along the view ray (`COARSE_PUSH`).
- Tests relaxed from "exactly once" to "at least once, at most three". `scripts/bench_lod_seams.ps1` for the PC. Decision file 2026-12-12-lod-band-coarse-stays.md.

## Verified (and how)
- cargo test -p terrane_core: all pass.
- seamscan, 8 views at 40 blocks up from (0,0): seed 7 1475 holes (2337 ppm) before, 92 (146 ppm) after; seed 1 first two views 166 and 210 before, 12 and 8 after (full seed 1 after: 74 holes, 117 ppm). Seed 2026 skipped (spawn ground above the scan's 150 limit).
- Headless lavapipe captures far_view, ring_band, terraces build and look clean; pixels differ (>24) 1.5%, 0.2%, 0.4%, only along the bands.

## Not verified
- Any GPU run. Frame cost: extra coarse fragments in each band and a vertex multiply; not measured. Depth precision of the 0.2% push per level on a real GPU (z-fight between coarse and fine ground).
- Water, leaves, chunk unloading, fast-flight holes: not touched.
- About 100 holes per 630k pixels remain in the model; not classified (far edge, or real gaps).

## Next
- PC: scripts/bench_lod_seams.ps1 with -Old and -New builds; look at far_view, terraces, plaza for z-fight speckle.
- Classify the remaining holes by level pair; scan 2026 from a lower spot; coarse sampling for paving (seed 2 village) is a separate change.
