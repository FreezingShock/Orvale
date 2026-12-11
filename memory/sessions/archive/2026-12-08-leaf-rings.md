# 2026-12-08 Leaves: one ring per fragment, fewer holes at coarse levels

## Made
- `leaf_ring_keep` and a lower hole share at level 1 and up in `shader.wgsl`; inner-layer holes 0.40 to 0.30. Decision note and audit rows 5 to 7.

## Verified (and how)
- Shader parse test passes. Captures `leaves_far` and `forest_edge_wide` on lavapipe, before and after (`/mnt/project-files/render-audit/leaves_before_after*.png`): coarse canopies read fuller. I could not point at a single coarse-cell-in-a-tree spot in those frames, so the band fix is verified by reading the ring maths, not by a picture.

## Not verified
- Real GPU. The look of coarse canopies (they are blockier with fewer holes). Quad and frame cost: no geometry changed.

## Next
- A close capture across a ring edge. A deeper interior layer (audit row 7) after the block-id widening merges.
