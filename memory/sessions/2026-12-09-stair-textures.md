# Stair textures through the block mesher (9 Dec 2026)

## Made
- Stairs are no longer drawn as flat-colour voxel sprites. The core mesher (`terrane_core::mesh::shaped_faces`) emits one rectangle per box face of a shaped block, dropping only a face on the cell's edge that a whole cube covers. The app (`terrane_app::mesh::push_shape_face`) draws each rectangle with the block's own art, so the boards and cobble pattern run through the step faces, world-aligned.
- Finest ring only (lod 0). A coarse ring has no step; it sees the stair as a block of its cells.
- Stair sprites removed: the prop hook in `ground.rs`, the sprite chain in `sprites.rs`, `stairs::sprites`/`prop`/`sprite_id`, and the `stairbench` bin.
- Held stair and hotbar icon use the block art: `item_look::stair_pieces` paints each box face with `art_paint::paint`, as cube faces are painted.

## Verified
- `cargo test`: terrane_core 263 pass; orvale_core 673 pass; boundary guard passes.
- Headless (Xvfb + lavapipe) stair lab captures, before and after, in `/mnt/project-files/stairs/before-textures/` and `after-textures/`.
- Headless `stairs_place.input`: 5 of 5 PASS.
- Chunk mesh bench (`terrane_core --bin bench -- 7`, world in view): build order all 3.76 s before, 3.76 s after; per-chunk means unchanged within noise. The world has no stairs in it, so this is a no-regression check, not a stair cost.

## Not verified
- Not seen on the PC GPU. Only lavapipe headless.
- Stair-heavy chunk cost not measured separately.
- Shaded corners: no per-corner occlusion on stair faces (they take full light).

## Next
- PC capture of the stair lab after this merges.
- Coarse-ring stairs (lod > 0) are not drawn as steps.
