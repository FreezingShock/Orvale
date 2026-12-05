# Session 4 Dec 2026: what the view draws that nobody sees (measure first)

## Made

- `crates/terrane_core/src/bin/cullcount.rs`: a counting bin, `cargo run --release -p terrane_core --bin cullcount -- 7`.
  For ten poses (the capture presets' positions, seed 7) it meshes the whole view (radius 6, 5 levels, before frustum
  culling) and reports, per draw list:
  - faces, and faces whose normal points away from the camera (exact, per quad);
  - faces kept by per-direction chunk buckets (a chunk keeps a direction only when the camera is on that side);
  - faces on chunk sides the mesher left open;
  - a software depth estimate on a 480 x 270 screen: solid fragments before and after the depth test (nearest chunk
    first), and the share of leaf and water fragments in front of the solids.
  No change to the game, the mesher or the renderer.

## Verified

- `cargo test --release -p terrane_core`: 152 unit tests and the boundary guard pass.
- `cullcount` on seed 7 (about 10 min on the Linux box, 4 cores, no GPU). Numbers below are from that run.
- Game built with `cargo build --release -p orvale_game --locked`. Headless captures run under Xvfb with lavapipe
  (`TERRANE_CAPTURE=preset:spawn,far_view`), and the spawn picture looked right. Seen on lavapipe only, not on a GPU.

## Measurements (seed 7, whole view, before any fix)

Leaves (cutout + inner + bushy shells) are the largest share of faces: about 56% of the faces at spawn (626k cutout,
112k inner, 177k shells, against 547k solid and 164k water). About half of the leaf faces point away from the camera.
Leaves are double-sided on purpose (holes show the back), so they are not culled.

Solid faces pointing away from the camera (exact): 54% at spawn, 55% at shadow_close, 48% at island_close,
46% at sea_low, 19% at far_view (140 blocks up), 24% at sea_high. The solid pipeline already culls back faces in the
GPU's rasteriser (`render/setup.rs`, `Some(wgpu::Face::Back)`), so the saving from a CPU bucket pass is vertex work and
index traffic only. Bucket culling keeps 67 to 84% of solid faces, so it saves less than the exact count suggests.

Depth complexity of solid faces (front-facing fragments per covered pixel, the nearest-first ideal is 1.0x):
- spawn 3.2x, shadow_close 3.4x, village_windows 3.5x, desert_far 3.2x, ring_water 3.0x, sea_low 2.8x,
  far_view 2.6x, sea_high 2.2x, underwater_up 3.0x (few pixels hit solid there).
The draws run in pool slot order (`pool.rs` `draw_indirect`, one multi-draw per page), not nearest first, so hidden
terrain is shaded and then overwritten. Opaque draws with a depth test and no blending give the same picture in any
order, so ordering is a lossless candidate.

Leaves in front of the solids: 45 to 82% of leaf fragments (the rest are hidden behind terrain, and early depth
rejection should remove most of those).

Water: one quad per surface cell, about 164k to 340k per view. 97 to 98% face the camera from above. Underwater,
99.5% face away, but the water pipeline is uncullled on purpose, so the surface shows from below. Its faces are small
and mostly in front of the solids when seen from the surface.

## Not verified

- No GPU timing. The Linux box has only software Vulkan, so no frame times were taken for any change.
- Sprite and plant (fine-voxel prop) overdraw is not counted: props are drawn by `terrane_props`, not the mesher.
- The depth estimate uses pixel-centre sampling on a 480 x 270 screen with a 60 degree vertical field of view. It
  counts coverage only; it does not model alpha holes in leaves or the real draw order.
- The estimate does not include the frustum, so counts are for the whole view, not for what the GPU draws.

## Next

1. Get real frame times: `TERRANE_GPU_TIME=1` plus `TERRANE_FRAME_LOG_SETTLED=1` on the PC (RTX 3060 Ti) and the Mac
   (Metal, which takes the CPU draw path), before and after any change.
2. Candidate fix A (lossless, no look change): draw opaque chunks nearest first. On the CPU path (Metal) this is a sort
   of the visible chunks. On the GPU path it needs per-distance draw bands or a culler that writes sorted arguments
   (`gpu_cull.wgsl`, `pool.rs`). Check the capture diff: it should be pixel-identical.
3. Candidate fix B: CPU bucket culling for opaque solids (saves vertex work only, about 20 to 25% of solid faces at
   ground views). Probably small on a 3060 Ti.
4. Leaves are the largest count and are needed for the look. Look at their vertex count and merging (AO keys break
   greedy merges) only after timings say they matter.
