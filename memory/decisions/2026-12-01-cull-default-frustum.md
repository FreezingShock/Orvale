# Chunk culling is frustum only; Hi-Z occlusion removed

Status: Decided. Supersedes the occlusion part of `2026-11-30-gpu-driven-culling.md`. The rest of that decision stands.

## Decisions
- Chunk culling is GPU frustum culling (one multi-draw per page), or the CPU path on Metal and devices without multi-draw.
  `TERRANE_CULL=off` draws everything, `cpu` forces the CPU path. Any other value is frustum.
- Hi-Z occlusion is removed: the depth pyramid, its second cull pass, `hiz.wgsl`, the `TERRANE_CULL_STATS` counters
  (they only reported occlusion), and the depth texture's sampling usage.
- Pool pages no longer carry the second args buffer or the `cand` buffer.
- Cull bind groups are made once per page, not per frame.

## Why
- PC CPU frame times on main 99842ee (coordinator, median, noisy): off 2.05 ms (p50 from a later run), frustum 1.42,
  full 1.60. Earlier run: off 1.35 to 1.38, full 1.50 to 1.57, CPU path 1.10 to 1.19.
- Occlusion held back 0 chunks at a far view on the RTX (frustum and full both). At the spawn view on lavapipe it held
  back 5 of 386. It never removed enough to pay for a pyramid build and a second cull pass every frame.
- Removing it leaves the frustum draw the same as culling off in captures (spawn 151 px, shadow 4 px, underwater 45,561
  px, within the earlier noise floor).

## Revisit when
- A real far view shows occlusion held back a large share of chunks. Git history has the code (PR #91 and earlier).
