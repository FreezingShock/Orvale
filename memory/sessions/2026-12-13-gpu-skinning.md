# GPU skinning for figures (13 Dec 2026)

## Made
- `terrane_app/src/skin.rs` + `vs_skin` in actor.wgsl, behind `TERRANE_GPU_SKIN=1` (off by default). Each `Model`
  also builds a `skin::Mesh` (model-unit faces + joint). `Frame::figure`/`figure_tinted` push a `skin::Draw`
  (12 joint matrices + flash tint, 784 B) when on. `Skinner` caches one vertex buffer per model id (freed after
  600 idle frames), writes all figures to one storage buffer (group 2, binding 1; binding 0 is the fringe table)
  and draws one call per figure with its index as the instance. Drawn with the solid actors (before the water).
  The fragment shader is the same `fs_actor`; the flash tint repeats the CPU rounding.
- `crowd_bench` prints upload bytes and the toggle.

## Verified (and how)
- Cloud box, 4 cores, release, 48 real creature rigs: CPU 1.03-1.22 -> 0.016-0.019 ms/frame (~60x);
  upload 7,062 KB -> 45.8 KB per frame (~150x; the rest is the ground shadows). Far LOD 3,608 -> 39.8 KB.
- Headless lavapipe captures mob_poses/mob_wild/mob_fight/mob_hostiles with TERRANE_AMBIENT=off, off vs on:
  0-114 pixels of 921,600 differ, single pixels on voxel seams inside bodies (float rounding GPU vs CPU).
  With ambient life on, birds and leaves move with frame timing, so captures differ run to run anyway.
- terrane_app lib tests, boundary guard pass.

## Not verified
- No real GPU run (PC or Mac). Metal/DX12 storage buffer in the vertex stage not seen running.
- GPU-side cost of the 48 draw calls not measured.

## Next
- PC GPU bench: mob presets with TERRANE_GPU_SKIN=0 vs 1, frame time and look. If clean, flip the default.
- The CPU `upload` still copies every world vertex into `order` to split solid from see-through; with skinning on
  that list is small, so it no longer matters.
