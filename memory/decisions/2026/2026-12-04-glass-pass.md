# Glass is its own translucent pass (roadmap S5)

Status: Decided

**Decided:** glass quads become triangles in `glass.rs`, built on the worker threads in `mesher.rs` `build_one`
(next to the water) and drawn by `glass::Pass` after the surface and before the light shafts.

**Why:** the mesher already splits glass into its own list (`Mesh.glass`, roadmap D3). A few planar panes are cheap to
sort, so each chunk is one draw and chunks are sorted back to front. Depth is tested but not written, so no order
problem with the opaque world.

**Not done:** no sorting inside a chunk (panes are small and rarely overlap); no OIT (D4). Revisit if sorted glass
shows errors on the PC.

**Look:** tint from the vertex colour of the glass block; Fresnel gives a faint sky reflection at grazing angles
(roadmap open question 3, recommended). Nothing places glass in the world yet, so this has no visible effect.
