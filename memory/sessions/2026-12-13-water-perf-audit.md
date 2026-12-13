# Water perf audit (13 Dec 2026, overnight)

## Made
- `Generator::corner_depths`: shared cache of exact water depths by world corner point. Level 0's column ring
  (which samples exactly those points) fills it; `seabed::water_depths` reads its border corners through it, so
  a border shared by two chunks is sampled once. Toggle `TERRANE_WATER_DEPTH_CACHE=off` (old path). Cap 65k points.
- Test `border_corners_are_exact_after_the_cache` (levels 0 and 2, neighbouring chunks).

## Verified (and how)
- Cloud box, 4 cores, seed 7, bench view (3,056 chunks, 684 with water), scratch timer in release:
  - Cold `water_depths` over all water chunks: 262 ms off -> 174 ms on (-34%). Digest of every depth equal (6fa808f341ea4c3d).
  - Split of water-chunk CPU work (off): depths 281-341 ms, water_quads 66-78 ms, water_falls 60-70 ms.
  - Whole `bench 7` mesh_seams: 6.48 s off vs 6.63 s on: inside this box's ~30% wall noise. Water CPU is ~6% of mesh load.
- `cargo test --release -p terrane_core`: all pass.

## Not verified
- GPU frame time of the water pass (PC run requested), no picture change expected (values identical).

## Next
- Limit for CPU: the remaining 174 ms is coarse-level border corners (128 per chunk, about half unique), each one exact
  `Terrain::surface` sample, needed so the depth colour has no seam at chunk and ring borders. Further gains need a
  cheaper `surface`, not water code. Even removing all water CPU work saves ~6% of load: no 10x is available here.
- water.wgsl `ring_keep` still uses the old fade rule and the bare face point; mirror the streaming thread's
  `face_point` fix once it lands (water is transparent, so the coarse-keeps rule needs a look check before copying).
