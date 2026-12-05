# LOD transitions: hysteresis now, dither crossfade next, no geomorphing

Status: hysteresis Decided (this PR). Dither crossfade Planned (owner: "Smooth LOD pop-in and pop-out" thread, after the main.rs split). Geomorphing Decided against.

## Decisions
- **Hysteresis on ring centres** (`lod::Hold`). A level keeps its ring centre until the camera is half a chunk of that level past the ring's edge. Centres stay even, so the nesting that `lod::rings` relies on is unchanged. Decided.
- **Geomorphing is not used for voxels.** Greedy-merged quads sit on block faces, so blending a vertex height toward the coarse level would tear faces and open seams at chunk edges. Decided against.
- **Screen-door dither crossfade is the transition for chunks appearing and unloading.** The coarse ring is drawn under the fine ring across the band, with complementary per-pixel masks so no pixel is drawn twice and no hole opens. Needs a per-chunk fade value and a discard in `shader.wgsl`. Planned. Replaces the "Fix detail-level seams" thread's held crossfade, which the coordinator handed to this thread.

**Why:** Nate wants pops at level boundaries to stop. Hysteresis cuts rebuild churn when the camera sits near a boundary; the dither is the visible fix. Geomorphing does not fit a block-grid mesher.
**How to apply:** change ring membership only through `Hold` in the worker, and keep ring centres even. Do not add a per-vertex morph to the mesher.
