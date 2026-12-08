# Light shafts underwater (roadmap U2)

Status: Decided

**Decided:** shafts are thin additive sheets of sunlight, built per chunk in `water.rs` (`shaft_vertices`) and drawn in
`water.wgsl` (`vs_shaft`, `fs_shaft`). Only chunks with water in them at LOD 0 and 1 get shafts, 12 per chunk. They are
drawn only when the eye is underwater (`g.cam.w`, read in `render/draw.rs` and passed to `water::Renderer::draw`).

**Why:** no cost above the surface, no neighbour reads (the roadmap's rule), no full-screen ray march (rejected in
section 5 of the roadmap), and the per-chunk count stays far under the 64 limit.

**How it is placed:**
- The top point of each shaft is a hash of the chunk origin and the shaft index (`mix32`), at height `SEA + 0.9`.
  The result does not depend on load order.
- The tilt comes from the sun in the vertex shader: the shaft runs along `-g.sun.xyz`, so it moves with the sun
  and needs no CPU work per frame.

**Deviation from the roadmap:** the roadmap said "deterministic from the seed and the column cell". The renderer does
not get the seed, so the hash uses the chunk origin only. Every seed gets the same shaft positions. If Nate wants
them to change with the seed, pass the seed into `water::Renderer::new` and mix it into `shaft_vertices`.

**Standing rule:** the preset `underwater_shafts` (seed 7) is the check for this look. The position is a guess from
the existing underwater presets. It has not been seen running.
