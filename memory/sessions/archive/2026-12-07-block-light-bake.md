# Block light baked into meshes (2026-12-07)

## Made
- `terrane_core::light`: `local_level` and `corner_level` (mean of four air cells at a block corner), plus a `#[ignore]` timing bench.
- `terrane_core::world`: `Shared::mesh_from(pos, open, padded)`, so the padded blocks are read once for both the mesh and the flood.
- `terrane_app::mesher::build_one`: when `TERRANE_BLOCK_LIGHT=1`, floods the padded chunk and passes the light to `expand`.
- `terrane_app::mesh`: `expand` multiplies each corner's colour by its baked light (`lit`, warm, never darkens). Colour only: the 16-byte vertex format is unchanged, and the shader is untouched.
- `terrane_app::app::frame`: with the toggle on, the per-pixel lantern strength (`g.env.x`) is 0, so lanterns are not lit twice.
- Toggle is off by default. Default output is unchanged.

## Verified (how)
- `cargo test` in crates/terrane_core: all pass after moving the word "village" out of light.rs (the boundary guard).
- `cargo test --lib` in crates/terrane_app: 210 pass, 4 ignored. Includes a test that baked light never darkens and warms.
- Headless timing on one synthetic padded chunk (release, cloud Linux box, 50 runs): flood 0.109 ms, `mesh_padded` 0.382 ms. Not a real-world number: no real terrain, no `expand`, no GPU.

## Not verified
- No GPU run: no look, no frame time, no load time, no night captures. This is the largest gap.
- The look of the baked gain (`BAKE_GAIN` 1.2, warm weights) is a guess until seen at night.
- Seams: the flood uses only the chunk's own padding (1 cell). A lantern in a neighbouring chunk does not light this chunk, so chunk borders can show a light edge.
- Greedy merges: rectangles keep one colour per corner, so a light edge across a merged face is smoothed over the whole rectangle, not stepped per block.
- Water, glass, plant cards and props are not lit by the baked light.
- Coarse LODs get the flood too (same padded layout), but nothing checks how far lanterns read at distance.

## Next
- Neighbour seeding across chunk borders (needs the neighbour's padded light or a wider pad).
- Per-chunk light cache and incremental re-flood on place and break.
- Lit water, glass, cards and props.
- PC: bench mesh, load and frame time with the toggle off and on; night captures under /mnt/project-files/lighting-overhaul/.
