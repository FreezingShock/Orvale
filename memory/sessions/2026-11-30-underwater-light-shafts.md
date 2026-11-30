# Underwater light shafts (roadmap U2)

## Made
- `water.rs`: `shaft_vertices` reads a full-detail chunk's upward water quads and starts a shaft in about 1 cell in 18
  (hash of the cell's world coordinates only, so no neighbour reads and no load order), water at least 3 deep, at most 64
  per chunk, length up to 22 blocks. Strips are 6 vertices each (`ShaftVertex`). New additive pipeline, depth tested, no depth write.
  No `main.rs` change: shafts are built inside `Renderer::upload` from the water list already passed in.
- `water.wgsl`: `vs_shaft` / `fs_shaft`. Camera-facing strip along the sun's refracted direction; fades along its length,
  with distance (like the murk) and near the eye; slow shimmer. Teal-white `SHAFT_COLOR`. When `cam.w < 0.5` the vertex stage throws
  every strip off screen, so nothing is shaded from above (the draw calls still issue, one per chunk with shafts).
- `capture.rs`: preset `underwater_shafts`.

## Verified
- `cargo test --release -p terrane_app water` passes (shader validates; shaft test: deterministic, whole strips, capped, none in shallows).

## Not verified
- Not seen running (no GPU). Strength (0.28), density (1 in 18), width and the preset angle need a PC look:
  `TERRANE_CAPTURE=preset:underwater_shafts,underwater,underwater_up`.
- Shafts ignore the shadow map, so trees or cliffs over water do not block them.
