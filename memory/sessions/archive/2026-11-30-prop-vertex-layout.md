# 2026-11-30: indexed quads, 8-byte prop vertices, far density (thread `claude/project-thread-ysa5ds`)

## Made
- `terrane_core::fine`: `QUANT` (60), `Packed` (8 bytes), `Quads` (verts and u16 indices, `bytes()`), `pack()` which
  turns the greedy six-vertex list into indexed quads. `Library` stores `Quads`; `Library::mesh` returns `&Quads`.
- `terrane_props::plan` (new, no GPU): `Span`, `Run`, `layout()` (sorted props, far subset, runs), `far_subset()`,
  `Plan` (set/remove chunk, `visible`, `cost`), and `Cost` with the new layout and a `legacy_*` pair for the old layout.
- `terrane_props::lib`: `PropLayer` uses one vertex buffer (8-byte vertices, `Uint8x4` + `Unorm8x4`), one u16 index
  buffer, `draw_indexed` with base vertex per mesh, and a far instance buffer with every second prop.
- `terrane_props/src/fine.wgsl`: reads the integer position and face from the vertex, divides by `QUANT`.
- `terrane_props/src/bin/propbench.rs` (new): synthetic tufts, 128 chunks, 25,600 props, three camera spots.
- `orvale` `spritebench`: prints the old and packed library bytes.
- Tests: `far_subset` keeps every second prop; `layout` runs; density halves far instances; near chunks keep all;
  chunks past the far band cost nothing; packed quads cover the same faces as `mesh`; vertex is 8 bytes; shader
  validates with naga.

## Verified
- `cargo test --release -p terrane_core -p terrane_props -p orvale`: all pass (terrane_props 7 tests, including the
  shader parse and validate with the vertex change).
- `cargo clippy` on terrane_props: clean. `cargo fmt --all`: clean.
- Bench (`cargo run --release -p terrane_props --bin propbench`, Linux container, no GPU). Synthetic field:

  ```
  library: 8 meshes, old layout 68.8 KiB, new layout 31.5 KiB (46% of old)
  camera           config                  draws  instances   vertices       MiB
  near (4,2,4)     before (main)             368      18400    8844240    134.95
  near (4,2,4)     after, density off        368      18400    5896160     61.85
  near (4,2,4)     after, density on         368      12363    4547460     47.70
  mid (60,2,60)    before (main)             512      25600   13409268    204.61
  mid (60,2,60)    after, density off        512      25600    8939512     93.78
  mid (60,2,60)    after, density on         512      18475    7348620     77.09
  far (120,2,30)   before (main)             408      20400   10977018    167.50
  far (120,2,30)   after, density off        408      20400    7318012     76.77
  far (120,2,30)   after, density on         408      15061    6124900     64.25
  ```
  "before (main)" is the old six-vertex, 16-byte layout with every far prop drawn: the same draws as main.
- `spritebench` (real templates): old layout 1368.4 KiB, packed 627.2 KiB.

## Not verified
- No GPU run, so no frame time and no look. The far density step thins the far grass by half; that change is visible
  between 40 and 90 blocks. It needs a capture on the PC before anyone judges it.
- Nothing is drawn in the game: `terrane_app` still does not create a `PropLayer` (waits for the `main.rs` split).
- Shader validated by naga only, not by a running device.
- Not built on Windows or Mac; CI covers that.
- Frame cost counts are estimates: the vertex count assumes every vertex of a drawn mesh is processed per instance.

## Not done
- Frustum culling, billboard far LOD, rayon background baking, bitmask storage of voxels. These come after the wiring.
- Grass and wheat on main use `mesh_greedy` with colour bands (PR #53, per the coordinator); it is not on main yet, so
  it is not in these numbers.

## Next
1. Wire `PropLayer` into `main.rs` after the split, then capture before and after on the PC.
2. Decide whether far density is wanted at all, once the capture shows it.
