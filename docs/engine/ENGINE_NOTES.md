# Engine notes (short form of the Voxel Engine Blueprint doc)

**Stack:** all Rust, wgpu for graphics, winit for windows. The renderer is pinned to wgpu 24 for now (30.0.1 is current as of Nov 2026).
One language. Rust does not use less memory than C++; savings come from data layout.

**Voxel scale:** blocks for terrain, fine voxels (about 1/10 block) for props and critters.
Editing happens at block scale (decided 29 Nov).

**Storage:** hash map of 32^3 chunks. Each chunk is a palette plus bit-packed indices:
single-type chunks cost a few bytes, 2 to 16 types cost 1 to 4 bits per block. Untouched
chunks are never saved because the generator is deterministic from the seed. Edited chunks
go to region files, compressed with zstd or lz4. Loaded chunks sit in an LRU cache.

**Meshing:** visible faces only, greedy-merged, 8 bytes per rectangle, vertex pulling, one
multi-draw call. Start with a hand-written mesher, then move to the binary greedy mesher
(needs 62^3 chunks). Level-of-detail rings at 2x, 4x, 8x, then generator-only terrain.

**Look:** (1) shadow lookups at a world position snapped to a 1/8-block cell, (2) sun by face
direction plus sky-tinted ambient, (3) fog colored by the sky toward the horizon, (4) about
20 flat block colors with a few percent per-block jitter. All four are in the style lab.

**Measured in the style lab (JavaScript, 192x64x192 blocks):** 148,396 visible faces merge to
64,954 rectangles. 2.25 MB of raw voxels pack to 765 KB. A 3-block dig re-meshed 2 chunks in
6.2 ms on a software renderer.

**Assets:** blocks in one text file. Models in MagicaVoxel `.vox`, loaded with `dot_vox`.
Critters are a folder of part models plus a rig file of pivots; animation is transforms.

**Crates:** wgpu, winit, glam, bytemuck, rayon, crossbeam-channel, fastnoise-lite,
binary-greedy-meshing, dot_vox, egui + egui-wgpu, hecs, zstd or lz4_flex, serde + ron,
notify, kira, tracy-client. Only wgpu, dot_vox and binary-greedy-meshing were checked
against their pages; let cargo pick versions for the rest.

**Build order:** 1 window and triangle on Mac and PC. 2 one chunk and a fly camera.
3 many chunks, threaded generation. 4 palettes, greedy mesh, packed quads. 5 the look.
6 editing and saves. 7 water, clouds, rain, particles. 8 `.vox` props and one critter.
9 level of detail. 10 egui editor.
