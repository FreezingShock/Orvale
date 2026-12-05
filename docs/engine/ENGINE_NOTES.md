# Engine notes (short form of the Voxel Engine Blueprint doc)

Checked against `main` at `7a5296f` (4 Dec 2026). The first draft was a plan; the status lines below say what is in the tree.

**Stack:** all Rust, wgpu for graphics, winit for windows. The renderer is pinned to wgpu 24 (`wgpu = "24.0"` in `terrane_app`, `terrane_props` and `terrane_ui`) until the app is confirmed running, then 30. (The first draft said 30.0.1 is current as of Nov 2026; not re-checked.)
One language. Rust does not use less memory than C++; savings come from data layout.

**Voxel scale:** blocks for terrain, fine voxels (about 1/10 block) for props and critters.
Editing happens at block scale (decided 29 Nov).

**Storage:** each chunk is 32^3 blocks (`CS` in `crates/terrane_core/src/lib.rs`). A chunk is a palette plus bit-packed indices. The width is 0 bits for one block type, then 1, 2, 4 or 8 bits (`chunk.rs` `bits_for`). Terrain is never saved: the generator is deterministic from the seed. Player edits are saved as a delta per chunk (`edit::Overrides`) in region files `d.<x>.<y>.<z>.trn`, 16 x 16 x 16 chunks to a file, magic `TRN5` (`region.rs`): the magic, then batches. Each batch starts with a palette of canonical block names (`namespace:name`), and each voxel stores a palette slot, so a saved edit keeps its block when the block table is reordered. A flush appends one batch holding only the chunks that changed; a record with no bytes removes that chunk's edits. When the file holds more than twice its chunks plus 64 records, the next flush writes it again as one batch, through a temporary file renamed into place. Files with the magic `TRN4` (one batch of canonical names), `TRN3` (bare names) and the older `TRN2` (block numbers, read through the game's legacy name list) are read, and are rewritten as `TRN5` the next time the region is saved. An older build reads a `TRN5` file as damaged and keeps a copy of it before it rewrites. The generated-chunk cache (`gencache.rs`) holds 8 x 8 x 8 chunks to a file. Nothing is compressed with zstd or lz4 (no such crate is in the tree); the whole-chunk codec in `region.rs` is run-length coded. The first draft's LRU cache and zstd/lz4 are not in the code.

**Meshing:** visible faces only, greedy-merged, packed as one `u64` per rectangle (8 bytes). The mesher is hand-written in `terrane_core/src/mesh.rs`; the binary-greedy-meshing crate is not used. The app expands each quad to six 16-byte vertices on the mesh threads (`terrane_app/src/mesh.rs` `expand`). Vertex pulling is not done (see PERFORMANCE item 1). Chunks draw from shared pages with multi-draw indirect (`pool.rs`).
Level of detail: five levels by default (`detail_levels` 5 and `view_distance` 6 in `crates/orvale_core/src/settings.rs`). Level n has cells of 2^n blocks (`ChunkPos::cell`), so level 4 has 16-block cells. The far levels are generator-only carpets of forest (`gen.rs` `far_carpet`). The first draft's "2x, 4x, 8x" rings are now 1x to 16x.

**Look:** (1) shadow map: the sun box is snapped to whole texels in light space (4096 texels over 600 blocks, 0.146 blocks each), and the box moves in 16-texel steps (`render/shadow.rs`). (2) Sun by face direction, plus sky-tinted ambient. Ambient occlusion is per face corner (`mesh.rs` `ao`), and lantern light comes from up to 16 nearby lanterns (`shader.wgsl` `lamp_light`, no shadows). (3) Fog colored by the sky toward the horizon; under water, a teal fog (`under_mix`). (4) Flat block colors (`block.rs` `COLORS`, 42 entries) with a few percent per-block jitter.

**Measured in the style lab (JavaScript, 192x64x192 blocks; first draft, kept as history):** 148,396 visible faces merge to 64,954 rectangles. 2.25 MB of raw voxels pack to 765 KB. A 3-block dig re-meshed 2 chunks in 6.2 ms on a software renderer.

**Assets:** blocks are a Rust enum with a colour table (`block.rs`). Props are Rust templates (`crates/orvale_core/src/sprites.rs`). No `.vox` loader and no rig files are in the tree (`dot_vox` is not in `Cargo.lock`), so the model-file path is not built.

**Crates in use** (see each `Cargo.toml`):
- `terrane_core`: no dependencies.
- `terrane_app`: wgpu 24.0, winit 0.30, pollster 0.4, glam 0.29, bytemuck 1, egui 0.31.1, png 0.18.1.
- `terrane_props`: wgpu 24.0, bytemuck 1.
- `terrane_ui`: egui 0.31.1, egui-winit, egui-wgpu 0.31.1, wgpu 24.0, winit 0.30.
- `orvale_launcher`: eframe 0.37.0 (glow backend).

Threads are `std::thread` (`terrane_core/src/par.rs`), not rayon.
The first draft's list (rayon, crossbeam-channel, fastnoise-lite, binary-greedy-meshing, dot_vox, hecs, zstd or lz4_flex, serde + ron, notify, kira, tracy-client) is the plan. None of those is a dependency of any crate above. `Cargo.lock` has 386 packages.

**Build order:** 1 window and triangle on Mac and PC. 2 one chunk and a fly camera. 3 many chunks, threaded generation. 4 palettes, greedy mesh, packed quads. 5 the look. 6 editing and saves. 7 water, clouds, rain, particles. 8 `.vox` props and one critter. 9 level of detail. 10 egui editor.

**Status (4 Dec):** 1 to 6 are in the tree. 9 is in. 7 has water, glass and light shafts; there are no clouds or rain in the code. 8 has Rust sprite templates instead of `.vox` models, and no critter. 10 is not started: egui is the in-game menu layer (`terrane_ui`), not an editor.
