# Rendering roadmap: leaves, glass, sprites, underwater

Status: Planned (design only; see `docs/engine/RENDERING_ROADMAP.md`)

## Decisions
- Leaves stay solid blocks. Their holes come from a procedural mask on a 1/10-block grid, discarded in the fragment shader, fading to solid past 60 blocks. No fine-voxel canopy on every leaf block (about 240 times the triangles per block, estimate) (Planned)
- Glass is a real translucent pass, sorted per chunk and per quad when the chunk is small, depth write off. No OIT, no refraction, no planar reflection (Planned)
- The mesher emits separate lists (solid, cutout, glass, water) before any new pass is drawn (Planned)
- Underwater is the first priority (set by Nate, 30 Nov): depth fog, light shafts, caustics, surface from below. The underwater flag is `Globals.cam.w`, set in `main.rs` (Planned)
- Sprites are fine-voxel templates in `terrane_props`; game sprite data lives in `crates/orvale`, which gets a `terrane_core` dependency (Planned)

## Open
- Underwater colour: Nate asked for deep blue-teal; `CLAUDE.md` fixes the shade as blue-purple, never black. Needs Nate's answer before U1 merges.
- Whether leaves should be holes at all (changes how trees read from every distance).

**Why:** Nate wants detailed sprites, see-through leaves and glass, and better water, and the render code must stay fast to load.
**How to apply:** build each section as its own thread from its brief in the roadmap. Do not add a fine-voxel canopy without a budget test.
