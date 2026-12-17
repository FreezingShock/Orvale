# Fine-voxel props, ground plants, grass colour and leaves

## Purpose

Small detail that sits on top of the block terrain: fine voxels (a tenth of a block per cell) for props and figures,
instanced per chunk and drawn at two distances; ground plants (grass, ferns, flowers) placed per column; the grass colour
that blends across biomes; and the leaf faces that read as bushy canopies. This is where most of the draw budget for
"lots of grass" goes, so this file lists the costs.

## Key files and entry points

Engine (`crates/terrane_core/src/`):
- `fine.rs`: `Voxel`, `SUB` = 10 (cells per block edge), `mesh` and `mesh_greedy` (a prop to indexed quads), `coarse`
  (half detail), `pack` (quads to 8-byte vertices, `QUANT` 60 per block), `Library` (`add`, `add_box`, `mesh`, `prop_count`)
  holds every prop's meshes, `mesh_index(prop, far)`, `Prop::at`, `Lod` (`LOD`: near 40 blocks, far 90 blocks), `band`.
- `foliage.rs`: `Plant` (5 kinds: tall grass, short grass, fern, daisy, poppy), `variants`, `tint(biome)`, `spot` (which
  plant at a column, a pure function of seed and column), `sprite` (a SUB^3 sprite), `dominant`.
- `seabed.rs`: rocks and seagrass as props (`props`, `shape`).

Engine props crate (`crates/terrane_props/src/`):
- `lib.rs`: `PropLayer`. One vertex buffer and one index buffer for the whole library. Per chunk, one instance buffer of
  prop origins, sorted by prop, so one chunk costs one draw per prop kind it uses. `new`, `set_chunk`, `queue_chunk`,
  `pump(device, budget)` (uploads at most a time budget per frame), `remove_chunk`, `cost`, `draw`.
- `plan.rs`: the frame plan with no GPU: `layout`, `far_subset` (every second prop for far chunks), `spans_of`, `Plan`
  with `visible` and `cost`. Pure, so it is tested and benched alone.
- `bin/propbench.rs`: synthetic prop field cost (generic voxels, no game content).

Engine app (`crates/terrane_app/src/`):
- `ground_color.rs`: the per-chunk colour helper (`new`, `corner_rgb`). A grass top takes its colour from the four
  columns that meet at each corner, so colour changes smoothly across a biome edge. `is_blended(block)` says which blocks
  blend.
- Seabed rocks and seagrass are drawn by the prop layer, not by `water.rs` (module doc of `water.rs`).
- Leaves: `mesh.rs` leaf modes (see `meshing-and-pool.md`) and `shader.wgsl` `fs_leaf`.

Game (`crates/orvale_core/src/`, for context only):
- `placement.rs`: `place(seed, plan, x, z, column)` and `chunk_props`: which plant goes where, using Orvale's rules over
  the engine's sprites. `ground.rs`: the sprite ids and the `PlantContent` entry point. `sprites.rs`: the templates.
- `grass_models.rs` (17 Dec 2026): grass, tall grass, ferns, dry grass and the red shrub as weighted model variants,
  like a block-model blockstate. `FAMILIES` is the table; rules name a family, `variant(family, seed, x, z)` picks the
  model by the cell; `family_of` maps a model back (blocks, sway, heavy, tint all go by family).
- `Library::from_boxes` (engine, `fine.rs`) builds the library's meshes on several threads; `sprites::world_library`
  uses it (`TERRANE_LIB_THREADS`). `sprites::world_entries` is built once and shared.

## Data flow

Column -> `foliage::spot` (engine) or the game's `placement::place` -> prop origin and kind.
Chunk build (finest level only) -> `Msg::Props` -> `PropLayer::queue_chunk` -> `pump` uploads within budget
-> `draw` at full or half detail by `band(distance)`. Beyond `Lod::far` nothing is drawn.
Grass colour: `Generator` columns carry `grass: [u8; 3]` -> `ground_color` corner blend -> vertex colour.

## Invariants and gotchas

- Plants depend only on the seed and the column, never on neighbours. A plant pass that reads the next chunk breaks
  load-order independence (`docs/pitfalls/worldgen.md`). The edge cleanup for clumped grass was left out for this reason.
- Ground plants sit in air on a block; removing one is an edit marker, not a block change (`saves.md`).
- Leaves and ground grass share one colour per biome (fixed point). Do not give leaves their own tint.
- Finest-level chunks only build props (`Built::props`). Coarse chunks draw trees as leaf carpets instead.
- Deserts are meant to stay bare (Nate's 5 Dec direction). A 4 Dec measurement on main `ae2f694` (project memory note,
  seeds 7, 2026, 99, each 240 x 240 blocks) found ground-plant cover of: meadow 52%, forest 39%, marsh 56%, and desert,
  beach and snow 3 to 4%. Re-measure before you quote it, because placement has changed since.
- Fine voxels are not textures. Flat colour per cell, greedy-merged. The library's far meshes are coarse versions.

## Performance mechanisms and toggles

- Instancing: one draw per prop kind per chunk. Far chunks use the half-detail mesh and every second prop, so the far
  band costs about half (`plan::far_subset`).
- Distance bands from `fine::band` (near 40, far 90 blocks). Culled outside the far band without touching the GPU.
- Shared library buffers: one vertex and one index buffer for all meshes. Quads are 8 bytes per vertex.
- Upload budget: `PropLayer::pump` spends at most about 1.5 ms per frame (`frame.rs` and `PROP_LOD` in `render/mod.rs`).
- Audit placement: `cargo run --release -p orvale_core --bin grasscensus` (cover, kinds, vertices per plant, tint error
  per biome; see `docs/REFERENCE.md`). Run it before and after any rule or model change.
- Measure: `cargo run --release -p terrane_props --bin propbench`; `cargo run --release -p orvale_core --bin placebench -- 7`
  (placement cost per chunk); `--bin spritebench` (sprite meshes).
- The grass research and density probes are in project files, not in the repo. The spec numbers are in the coordinator's
  notes (`/mnt/project-files/grass-research/grass-spec.md`, outside this repository). Check that file before retuning
  placement.

## How to test

- `cargo test -p terrane_props` (plan tests), `cargo test --release -p terrane_core --test fine` and `--test foliage`.
- `cargo test --release -p orvale_core` (placement and sprite tests, including `tests/village.rs` for landmark props).
- Look at the plants: capture presets such as `plants_meadow` and `plants_pine` (the full list is in
  `rendering/capture-and-profiling.md`. Look at them yourself, and compare against a baseline built from the same commit.

## Related decisions

- `memory/decisions/2026/2026-11-30-flying-grid-twentieth.md`, `2026-11-30-prop-vertex-layout.md`
- `memory/decisions/2026/2026-11-30-biome-blend.md`
- `memory/decisions/2026/2026-12-04-forest-rim-and-grass-shade.md`
- `memory/decisions/2026/2026-12-04-meadow-scatter.md`, `2026-12-04-meadow-copses.md`
- `memory/decisions/2026/2026-12-04-item-models.md` (the same sprite language, for items)
- `docs/game/FOLIAGE.md` (game-side plant rules, game content)
- `docs/engine/FINE_VOXELS.md` (the fine-voxel design)
