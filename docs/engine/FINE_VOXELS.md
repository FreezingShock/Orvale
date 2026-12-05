# Fine voxels: props on a grid finer than the block grid

Props (grass, flowers, later village props and critters) are drawn on a grid of cells, one tenth of a
block per cell edge (`SUB = 10`). Blocks stay the terrain and the editing unit. This is generic engine
code: no game names, no story, no palette themes. What the props look like is the game's own docs
(`docs/game/`).

## Where it lives

| Part | File | What it does |
| --- | --- | --- |
| Data and meshing | `crates/terrane_core/src/fine.rs` | `Voxel`, `mesh` (visible faces, block units), `mesh_greedy`, `coarse` (half detail), `pack` (the 8-byte vertex and indexed quads), `Library` (props by id, each with a full and a half mesh), `Prop` (a prop at a block cell), `Lod` and `band` (distance), `distance_to_box`. No dependencies, no GPU. |
| Renderer | `crates/terrane_props/` | `PropLayer`: one vertex buffer for every mesh, one instance buffer per chunk (the full list, and the far subset from a byte offset), one draw per prop per chunk. `queue_chunk` and `pump` upload within a budget. `plan.rs` is the draw plan, with no GPU. `fine.wgsl` is the shader. Uses wgpu 24, the same as the block renderer. |

`terrane_props` is its own crate, so it builds and tests without the app. The app has depended on it since
the `main.rs` split (3 Dec). See "Wiring" below.

## How a prop is drawn

1. A prop is a list of filled cells in a `grid` box. `mesh` gives its visible faces: faces against another
   filled cell of the same prop are dropped. Vertices are in block units from the prop's block cell, so one
   template works anywhere. Six vertices per face, no indexing, no culling (props are seen from both sides).
2. `Library::add` stores two meshes per prop: full detail, and half detail from `coarse` on a `ceil(grid/2)` box.
3. Each chunk keeps the origins of its props, sorted by prop, and the far subset (`plan::far_subset`, every
   second instance). `set_chunk` uploads them, or `queue_chunk` and then `pump` does, so the upload is budgeted. Draws
   take a range of instances per prop, so a chunk costs one draw per prop it uses.
4. Per frame, `draw` measures the distance from the camera to each chunk's box. Inside `near` the full mesh is used.
   Out to `far` the half mesh. Beyond that the chunk is skipped with no GPU work. Distance is per chunk, not per prop,
   so the choice is cheap and stable as the camera moves. The engine default is 40 and 90 blocks (`fine::LOD`). The
   game sets its own, `PROP_LOD` (28 and 64 blocks, `render/mod.rs`), because a plant fills a whole block face.
5. Colours are flat palette values, with face shading from the face direction in the vertex alpha. Fog fades into
   the sky colour, the same as the block shader.

## Vertex layout and far density

- Meshes are indexed quads (`fine::pack`): four 8-byte vertices (position in 1/60 block, `QUANT`, face, colour) and
  six u16 indices a quad. The old layout was six 16-byte vertices a quad, with no index buffer.
- Far chunks draw every second prop (`plan::far_subset`), so the far band costs about half. Near chunks draw all.
- `terrane_props::plan` holds the draw plan and its cost with no GPU. `cargo run --release -p terrane_props --bin propbench`
  prints the numbers.

## Wiring (as built, 4 Dec 2026)

- `PropLayer::new(device, surface_format, DEPTH_FORMAT, &library)` once, in `render/setup.rs`, after the device exists.
- Every frame, `write_globals(queue, bytes_of(&globals))`. The layout is the block shader's `Globals`, 208 bytes.
- `Msg::Props` queues a chunk's plants (`queue_chunk`). `pump` uploads queued chunks within 1.5 ms a frame, always at
  least one chunk (`app/frame.rs`). `Msg::Drop` calls `remove_chunk`.
- In the main pass, after the leaves, `draw(&mut pass, cam, PROP_LOD)` (`render/draw.rs`).
- Depth test is `LessEqual`, the same as the block pass.

## Not done

- No shadows on props. The block shader's shadow map can be bound later (`fine.wgsl` says so).
- No frustum culling in `terrane_props`. Only distance, so chunks behind the camera inside `near` are still drawn.
- No sway, no animation.
- Seen only under software Vulkan: the `plants_*` capture presets, run under Xvfb with lavapipe, show plants.
  Not seen on the PC GPU.
- A plant on a chunk's lowest layer is not checked against the chunk below, so digging only that block can leave it floating.
- The season recolour (#140) is not on main. Plant tint follows the ground block colour only.

## Wired in the game (4 Dec 2026)

Ground plants are drawn through `PropLayer`. The pieces:

- `orvale_core::placement` (game rules, no GPU): `place` picks the plant for one world column from the seed, the biome and
  noise fields; `chunk_props` does one chunk column; `rules()` gives each biome's rules. Every biome with ground has grass
  and tall grass. Grass is clumped (#155): a cover field (3 octaves, 0.05) times a jittered 6-block clump grid, with one
  of three lightness steps per clump. Flowers come in their own patches in meadow, autumn, forest, steppe and highland, capped
  at 0.30 cover. Desert, snow and beach keep a thin scatter of dry tufts. Measured cover on seed 7, flat grass: meadow 24.4%,
  marsh 35.2%, forest and autumn 17.8%, steppe 18.1%, pine 11.8%, highland 7.5%, desert, snow and beach 2.9%.
- Grass, tall grass, short grass, ferns and the steppe grass seed are tinted to the biome's ground colour, in three
  lightness steps (`orvale_core::sprites::world_entries`, `world_library`).
- `mesher.rs` `build_one` (finest level, level 0 only): checks each plant's cell is still air and its ground block is still
  there, and returns the list in `Built::props`. The worker sends `Msg::Props` after `Msg::Solid` and before `Msg::Mesh`.
- Capture presets `plants_<biome>` at seed 7: meadow, forest, autumn, pine, highland, steppe, desert, snow. Marsh has none
  (the nearest marsh is under the village).
- `cargo run --release -p orvale_core --bin placebench` times placement: about 6.9 microseconds per chunk (6.5 before the clumping).
