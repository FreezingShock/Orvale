# Chunks, LOD, edits and saves

Read when you touch `world.rs`, `chunk.rs`, `lod.rs`, `mesh.rs`, `cull.rs`, saves or streaming. Rules for every change are in `CLAUDE.md`.

## How to work here

- Judge streaming with `TERRANE_STREAM_CHECK=all`, not captures. Code map: `docs/kb/engine/world-and-chunks.md`.
- After widening a type, grep for the old limit and mask.

## Pitfalls

- **Chunks are 32 blocks (`CS`), not 16.** A test that places a chunk by hand must use `CS` for its row sizes. Check
  `crates/terrane_core/src/lib.rs` before writing the offsets.
- **The view is 14 by 6 by 14 chunks, not 13 by 5 by 13.** `lod::select` uses inclusive loops, so each level
  draws one chunk more on the + side and one more up. Comments that say 13 by 13 are wrong. Fix the loop or the
  comment on purpose (`docs/audits/AUDIT_2026-11.md` finding 4). Do not "fix" one side only.
- **Edits show at coarse levels only on the corner voxels.** A coarse cell stands for the finest block at its corner,
  the point the generator samples, so an edit off that corner shows at level 0 only. Coarse chunks read the saves
  when they load (`World::apply_coarse_edits`); a coarse chunk already on screen is not re-cut when an edit lands
  in it. Check in the game that a broken block far away stays broken, and that a placed corner block shows.
- **There are no caves, so cave (connectivity) culling hides nothing.** The generator makes a heightfield: stone under
  the ground, air above, plus trees and landmarks. Measured on seed 7 at four cameras, a flood-fill walk through air
  kept 100.0% of quads. Underground stone already meshes to zero quads. What hides geometry is the view: use the
  frustum (`crates/terrane_app/src/cull.rs`). Revisit cave culling only after the generator makes enclosed air.
- **Limits left after a type widening.** After the u8 to u16 id change the registry check still capped the table at 256 and tests indexed 255 as the last id. Instead: After widening a type, grep for the old limit (256, one byte) in checks and tests, not just the type.
- **A full cube's block id was cut to 8 bits in the app mesher.** terrane_app/src/mesh.rs read the quad's block as (q >> 32) & 255 although the quad keeps 16 bits (32-47). Any full cube with an id above 255 (diorite, calcite, the station blocks) drew another block's art, and nobody saw it until the anvil rendered as bark (12 Dec). Instead: After a u8 to u16 widening, grep every shift of a packed word for its old mask (& 255, & 0xff), and look at a capture of the newest cube block, not only at the stairs.
- **Geometry reaches past its chunk.** Coarse leaf tufts stick up into the chunk above. A per-chunk mask read by fragment position looked up the wrong octant there, and coarse tufts stayed drawn over the finer ring's trees (0.9% of the plaza capture, 13 Dec). Instead: Anything the shader reads per chunk by fragment position must hold for fragments outside the chunk's footprint: set mask bits for octants outside the finer ring (Pool::set_rings), and diff a settled capture against main.
- **Test a face by the cell it fills, not its plane.** LOD ring keep tests used the bare face position; a top face on a ring box's floor read as inside the finer ring, so neither ring drew it and sky streaked through the ground when flying up (13 Dec, #1255). Instead: Test the block a face belongs to (offset along its normal), and capture at heights where terrain tops sit on a chunk line (y=64, camera 128-191).
- **A ring lead must be judged on turns, not only straight flight.** Leading the rings sideways cut straight-flight front lag 3x but made zigzag front lag 17x worse, because each turn faced the side the lead had coarsened. Instead: Run zigzag (and flyup for vertical changes) in the stream check for any selection change, and keep only the direction that wins on every path.
- **A chunk cap keeps whatever the build order sends first.** Lowering a gateway trip's hold cap alone would have left the middle ring unheld, because the staged world built coarse first. Instead: Log held chunks per detail level before changing a cap, and judge the saving by bytes, not message count (a near chunk is several times a far one).

- **A door's shape does not say open or shut.** Plates assumed every door beside them was shut, so they slammed hand-opened doors, and the open leaf stopped a body in the middle of the doorway. Instead: Read the frame (plates::way_is_z) before swinging, and test walking through with a real World and Player.
- **A coarse surface can sit nearer than the fine one.** Coarse ground one block higher is hit nearer the camera, so it had yielded there while the fine copy faded at its own hit, leaving rows of sky dots (21 Dec). Instead: Keep lod::FINE_FADE under 1 and check ring changes with seamscan at the failing eye, not only its default spot.
