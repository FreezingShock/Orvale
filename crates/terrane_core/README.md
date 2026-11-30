# terrane_core

The world half of the Terrane engine: procedural generation, chunk storage, meshing,
level of detail, caching and saves. Plain Rust, no dependencies, no graphics yet.

    cargo test --release                              # 6 tests
    cargo run --release --bin worldmap -- 7 out       # seed 7: prints stats, writes out/world_map.ppm

## What each file does

| File | Job |
| --- | --- |
| `plan.rs` | The world plan. Spawn plaza at the origin, 7 unique landmarks in two rings (about 600 and 1,300 blocks out), each sited where the land suits it, joined by trails. |
| `terrain.rs` | Height, climate and biome for any column. Landmarks flatten the ground around themselves; trails level small bumps. |
| `gen.rs` | Builds one chunk at any level of detail. Landmark shapes are functions, so they also appear in coarse far-away chunks. |
| `chunk.rs` | 32^3 blocks as a palette plus bit-packed indices. |
| `mesh.rs` | Greedy mesher. One packed `u64` per rectangle, the format the renderer will read. |
| `lod.rs` | Nested rings of chunks around the camera, each level doubling the cell size. |
| `world.rs` | Get or set any block. Chunks come from memory, disk or the generator. Least recently used chunks are dropped at the memory budget. |
| `region.rs` | Save files. Only edited chunks are written. |

## Measured here (seed 7, one thread, cloud VM)

- View from spawn: 2,401 chunks across 5 levels, reaching 3,584 blocks.
- Generating all of them: about 0.5 s. Meshing: about 2.3 s.
- Full-detail level: 477,349 visible faces merge to 215,391 rectangles.
- Full-detail voxels: 24 MB raw, 3.1 MB packed.
- Walking 500 blocks: 1,642 new chunks, 70,388 served from memory.
- A 305-block dig saves as a 2,692-byte file and survives a restart.

## Known limits

- The mesher is the simple version and copies each chunk before meshing. It is the slowest part. Swap in bitwise meshing and worker threads next.
- Water is stored as an ordinary block. The renderer will need to draw it separately.
- Landmark shapes are stand-ins written as code. Authored `.vox` models replace them later.
- Eviction scans every loaded chunk. Fine at thousands of chunks, not at hundreds of thousands.
- No renderer. Next step is a wgpu window that draws `Mesh::quads`.
