# Block light across borders, and glass (2026-12-07)

## Made
- `terrane_core::light`: `flood_n` (flood on any cube side), `REACH` (13), `crop` (wide window to the mesher's padded view). Fixed a real bug found by the wide bench: the neighbour bounds check used the wrong axis, so light could wrap across the padded edge. Regression test added.
- `terrane_core::world::Shared::wide_padded`: the chunk with `REACH` cells of its 26 neighbours on each side, read as the world has them.
- `terrane_app::mesher::block_light`: finest chunks flood the wide window, so a lantern across a border lights this chunk. Coarser levels keep their 1-cell padding.
- `terrane_app::glass`: glass vertices take the same baked corner light as solid faces.

## Verified (how)
- `cargo test` in crates/terrane_core: all pass. `cargo test --lib light`: 16 pass, including a lantern-across-the-seam test and the wrap regression.
- `cargo test --lib` in crates/terrane_app: 212 pass.
- Headless timing, release, cloud Linux box, synthetic chunks: wide flood plus crop 3.5 ms per chunk (synthetic worst case, about 2000 lanterns); narrow flood 0.14 ms; `mesh_padded` 0.38 ms. Real terrain will differ.

## Not verified
- No GPU run, no look, no frame or load time. The 3.5 ms wide cost is a load-time risk until benched on real terrain.
- Water is not lit: its colour bytes hold depth and land data that `water.wgsl` decodes, so lighting it needs a shader change. Props are not lit: they use their own instanced colours in `terrane_props`.
- The wide gather generates the 26 neighbours if they are not in memory, so the first load of a chunk may cost more than the timing above.

## Next
- Speed up the wide window: skip the 26-chunk copy per cell, reuse flood buckets, and only flood where the window holds emitters.
- Light water (needs a coordinated `water.wgsl` change) and props (`terrane_props`).
- PC: bench mesh, load and frame time with the toggle off and on; night captures.

## Update (same session, later)
- Props are lit: `terrane_props` Origin gets one f32 (baked light, 0 when off), `fine.wgsl` warms the albedo, and `Msg::Props` carries each prop's light from the mesher. Seabed props stay unlit.
- Window cost cut: `Chunk::may_contain` (palette test) skips the dense copies when no lantern is in the 27 chunks, and rows are copied in runs. Generated-chunk bench: about 0.001 ms with no lanterns, 0.5 ms with 30 lanterns (chunks prepared first, as the mesher does).
- Found: the mesher's view did not include neighbour edits. It now reads the 26 neighbours when block light is on.
- Water still unlit (block-art shader coordination, tomorrow).
