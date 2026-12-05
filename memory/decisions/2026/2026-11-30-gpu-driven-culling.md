# GPU-driven culling: pooled pages, multi-draw indirect, Hi-Z occlusion

Status: Decided (GPU path verified only on lavapipe, a software Vulkan driver; not timed on the PC)

## Decisions
- Chunk geometry lives in pooled pages: one 32 MiB vertex buffer per page, shared by many chunks, with a
  per-page record list (box, first vertex, count) the GPU reads. A chunk is a range plus a slot.
- A compute shader (`gpu_cull.wgsl`) writes one DrawIndirect entry per slot each frame. The world is drawn with one
  `multi_draw_indirect` per page. Vertex format is unchanged (16 bytes, 6 per quad); indexed quads belong to the
  packed-quad item (audit finding 1), not here.
- Occlusion is Hi-Z (a max depth pyramid, `hiz.wgsl`) with two passes so nothing is held back for a frame:
  pass A tests with last frame's pyramid and camera, pass B re-tests what A hid against this frame's depth after
  pass 1. Water is drawn last, after all opaque chunks.
- Each chunk is two records: opaque (world pipeline) and leaves (leaf pipeline), so leaves keep their own shader.
  Records for both kinds share a page; leaves use indices PAGE_SLOTS and up.
- Frustum: reuses `cull::Frustum` from PR 73 (CPU, `contains_chunk`). The GPU takes its six planes from it.
- Fallback (CPU): PR 73's frustum test per chunk, one direct draw per visible chunk, no occlusion. Used when the device
  lacks MULTI_DRAW_INDIRECT, and always on Metal: wgpu 24 emulates multi-draw there with one draw per entry, so the
  CPU path makes fewer calls.
- `TERRANE_CULL=off|cpu|frustum|full` (default full) and `TERRANE_CULL_STATS=1` for debugging.
- Shadows still draw CPU-culled chunks from the pool (not GPU-driven yet).

## Why
Draw calls per frame drop from one per chunk to one per page per pass. Chunks behind hills are not rasterised.
Culling only removes what the depth test would hide anyway, so the picture should match with culling off.

## Open
- GPU frame time and CPU submit time on the PC (RTX 3060 Ti): not measured here.
- Mac: no Hi-Z there yet (CPU path). Needs a look on a real Mac before enabling.
- Page memory is never freed; fragmentation is handled by first fit and joins only.
