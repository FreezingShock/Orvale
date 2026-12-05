# 2026-12-04: glass renderer (roadmap S5)

Thread: "Advance the rendering roadmap". Branch `claude/project-thread-jv4gna`, restarted from `main` at `cfa6ebd`
(#146 and #147 merged). The sprite PR had not landed yet, so this does not touch its files beyond the shared lines below.

## Changed
- `glass.rs` (new): `vertices(pos, quads)` turns the mesher's glass quads into triangles, alpha = face, colour = the
  glass block's colour. `Pass` holds the pipeline (alpha blending, depth tested, no depth write), one buffer per chunk,
  and draws chunks farthest first. Two unit tests: two triangles per quad with the face in alpha, and corners inside the chunk.
- `mesher.rs` `build_one`: `Extra.glass` is filled from `mesh.glass` next to the water. One line.
- `water.rs`: `Extra.glass`; `Renderer` owns `glass::Pass` and forwards upload, remove and clear. `draw` takes the eye
  position and draws glass after the surface and before the light shafts.
- `water.wgsl`: `vs_glass` and `fs_glass`. The tint is the vertex colour. At grazing angles (Fresnel) the pane shows
  the sky and gets more opaque, from alpha 0.3 to 0.7.
- `render/draw.rs`: passes the eye position to `water.draw`. `main.rs`: `mod glass;`.
- `docs/engine/RENDERING_ROADMAP.md`: S5 row updated.

## Verified
- `cargo test --release -p terrane_app`: 62 passed, 2 ignored. That includes the naga parse and validate of `water.wgsl`
  (now with `vs_glass` and `fs_glass`) and the two new glass tests.
- `cargo fmt --all -- --check`: clean.

## Not verified
- Not seen running. No GPU or Vulkan driver here.
- Nothing places glass in the world (worldgen and the hotbar do not), so there is no preset and nothing on screen.
  A preset needs glass in view first. Adding it is a worldgen or placement decision.
- Within one chunk the panes are not sorted. Chunks are sorted back to front.
- Cost is not measured.

## Next
- Glass in the world, then a preset that shows it.
- S11 seabed props onto `terrane_props`: waits on the sprite thread's wiring.
