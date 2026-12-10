# Session: connected ground, fringe moved to a page table (part 3 rework)

## Made
- Vertex is back to 16 bytes. The fringe no longer rides in the vertex.
- Each GPU page has a fringe table: one u32 per 6 vertices, bound as group 2 for the chunk draws. Quad k of a chunk
  reads word `vertex_index / 6`. Chunk spans round up to whole quads, so every quad starts on a multiple of 6.
- The table is written only with `TERRANE_BLEND=1`. Off, each page holds a 4-byte dummy and the shader skips the read
  (bit 25 of the air entry's flag word). Distant rings carry zero words.
- Shader band is 3 to 4 texels deep (was 2 to 4).

## Verified
- `cargo fmt --all -- --check` clean. `cargo test --release` passes for terrane_core, terrane_app (incl. shader
  validation) and orvale_core.
- Headless capture, preset `blend_lab`: toggle off is pixel-identical to the pre-fringe capture (PIL diff, no bbox).
  Toggle on shows the grass overhang over sand with the forest floor outline, in the right place.
- Real-terrain mesh bench (`blend_world_mesh_cost`, ignored, seed 7, 576 chunks): plain 255.9 ms, 85619 quads; blend
  258.5 ms, 87218 quads (+1% time, +1.9% quads).

## Not verified
- Not seen on a GPU (lavapipe only). The PC GPU check comes after merge.
- Table upload and vertex memory on a live session are not benched. Memory with the table on: 4 bytes per 6 vertices
  (about 4% of vertex memory), zero with it off.
- Bench covers meshing only.

## Next
- PC GPU check with `TERRANE_BLEND=1` on the blend lab and a real walk.
- Decide whether to turn the toggle on by default.
