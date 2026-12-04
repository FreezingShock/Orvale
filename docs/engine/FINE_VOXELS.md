# Fine voxels: props on a grid finer than the block grid

Props (grass, flowers, later village props and critters) are drawn on a grid of cells, one tenth of a
block per cell edge (`SUB = 10`). Blocks stay the terrain and the editing unit. This is generic engine
code: no game names, no story, no palette themes. What the props look like is the game's own docs
(`docs/game/`).

## Where it lives

| Part | File | What it does |
| --- | --- | --- |
| Data and meshing | `crates/terrane_core/src/fine.rs` | `Voxel`, `mesh` (visible faces, block units), `coarse` (half detail), `Library` (props by id, each with a full and a half mesh), `Prop` (a prop at a block cell), `Lod` and `band` (distance), `distance_to_box`. No dependencies, no GPU. |
| Renderer | `crates/terrane_props/` | `PropLayer`: one vertex buffer for every mesh, one instance buffer per chunk, one draw per prop per chunk. `fine.wgsl` is the shader. Uses wgpu 24, the same as the block renderer. |

`terrane_props` is its own crate so it builds and tests without touching `terrane_app/src/main.rs`.
When the main.rs split lands, `terrane_app` depends on it and calls it. See "Wiring" below.

## How a prop is drawn

1. A prop is a list of filled cells in a `grid` box. `mesh` gives its visible faces: faces against another
   filled cell of the same prop are dropped. Vertices are in block units from the prop's block cell, so one
   template works anywhere. Six vertices per face, no indexing, no culling (props are seen from both sides).
2. `Library::add` stores two meshes per prop: full detail, and half detail from `coarse` on a `ceil(grid/2)` box.
3. Each chunk keeps the origins of its props, sorted by prop. `set_chunk` uploads them once. Draws take a
   range of instances per prop, so a chunk costs one draw per prop it uses.
4. Per frame, `draw` measures the distance from the camera to each chunk's box. Inside `LOD.near` (40 blocks)
   the full mesh is used. Out to `LOD.far` (90 blocks) the half mesh. Beyond that the chunk is skipped with no
   GPU work. Distance is per chunk, not per prop, so the choice is cheap and stable as the camera moves.
5. Colours are flat palette values, with face shading from the face direction in the vertex alpha. Fog fades into
   the sky colour, the same as the block shader.

## Vertex layout and far density

- Meshes are indexed quads (`fine::pack`): four 8-byte vertices (position in 1/60 block, face, colour) and six u16
  indices a quad. The old layout was six 16-byte vertices a quad, with no index buffer.
- Far chunks draw every second prop (`plan::far_subset`), so the far band costs about half. Near chunks draw all.
- `terrane_props::plan` holds the draw plan and its cost with no GPU. `cargo run --release -p terrane_props --bin propbench`
  prints the numbers.

## Wiring (for the hook after the main.rs split)

- Create `PropLayer::new(device, surface_format, DEPTH_FORMAT, &library)` once, after the device exists.
- Every frame, `write_globals(queue, bytes_of(&globals))`. The layout is the block shader's `Globals`, 208 bytes.
- When a chunk's props change, `set_chunk(device, key, min, max, &props)`. Remove with `remove_chunk`.
- In the main pass, after the terrain, `draw(&mut pass, cam, LOD)`.
- Depth test is `LessEqual`, the same as the block pass.

## Not done

- No shadows on props. The block shader's shadow map can be bound as group 1 later.
- No frustum culling. Only distance, so chunks behind the camera inside 40 blocks are still drawn.
- No sway, no animation.
- Not seen running. Shader parses and validates with naga 24 (test in `terrane_props`), and the crate builds
  for wgpu 24 on Linux. No GPU here, so nothing has been drawn.

## Wired in the game (4 Dec 2026)

Ground plants are drawn through `PropLayer`. The pieces:

- `orvale::placement` (game rules, no GPU): `place` picks the plant for one world column from the seed, the biome and two
  noise fields, `chunk_props` does one chunk column. Every biome with ground has grass and tall grass; flowers come in their
  own patches in meadow, autumn, forest, steppe and highland; desert, snow and beach keep a thin scatter of dry tufts.
  Grass, tall grass and ferns are tinted to the biome's ground colour (`orvale::sprites::world_entries`).
- `mesher.rs` `build_one` (level 0 only): reads the level-0 columns, then drops any plant whose cell is no longer air or
  whose ground block is gone, and returns the list in `Built::props`. The worker sends `Msg::Props` after `Msg::Solid`.
- The app calls `set_chunk` on `Msg::Props` and `remove_chunk` on `Msg::Drop` (`app/frame.rs`), writes the first 208 bytes
  of its globals each frame and calls `draw` after the leaves (`render/draw.rs`), with `PROP_LOD` (28 / 64 blocks).
- Capture presets `plants_<biome>` (meadow, forest, autumn, pine, highland, steppe, desert, snow; the nearest marsh is under the village, so none), seed 7.
- `cargo run --release -p orvale --bin placebench` times placement: about 6.5 microseconds per chunk.
