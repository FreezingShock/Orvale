# LOD seams: never wall the top; seam walls shade as ground

Status: Decided 6 Dec 2026 (Nate chose "Both, then check on PC" on the striped-ground card). Height match is the second half, not yet built.

Why: the striped ground around spawn (seed 2026, plateau at the level rings) was flat fake top faces. `lod::open_faces`
walled a chunk's +y face whenever the chunk above was not drawn at the same level. Padding that face with air made a
flat face at the chunk top, inside terrain, that showed as dark slivers. Turning the top walls off removed them
completely (lavapipe, seed 2026, plaza view).

What changed:
- `lod::open_faces` never opens +y. Real data above is the coarser chunk's, which already covers that region.
- Remaining seam walls (x and z, and -y) are marked with bit 56 (`world::mark_seam_walls`). The renderer gives them
  mode 6 (`mesh.rs SEAM_WALL_MODE`), and `shader.wgsl fs_main` shades them as a top face. This is a safety net.

Still open: one-block steps at ring edges come from the coarse columns sampling the height at the cell centre. The
height match (coarse top = fine rounding) is a separate PR. It changes far terrain and the world digests.
