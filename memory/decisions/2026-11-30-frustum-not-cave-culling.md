# Chunks outside the view frustum are skipped; cave connectivity culling is not built

Status: Decided

The main pass skips every chunk whose box lies wholly outside the camera's view (`terrane_app/src/cull.rs`).
The shadow pass is unchanged. Chunk-section connectivity culling (flood-fill which chunk faces join through air,
then walk from the camera) was built, measured, and dropped: on seed 7 it hides 0.0% of the quads at four camera
positions. The generator makes no caves, and underground stone already meshes to zero quads, so there is nothing
for it to remove.

**Why:** measured with the same view as `bench` (radius 6, 5 levels). Quads kept by the connectivity walk: 100.0%
at spawn, at 150 and 300 blocks up, and at (400, 64, -300). Quads kept by a view-cone estimate (sphere test, 60
degree vertical fov, pitch -0.2): 32 to 33%. Connectivity cost about 6 ms per frame on the render thread to save
nothing. Estimates from `terrane_core` code, not frame times.

**How to apply:** do not add cave or connectivity culling until the generator makes enclosed air (caves, tunnels,
overhangs). Recheck with the walk before building it. Next levers, in order: back-face culling of the opaque list
(needs a winding check in `expand`), and GPU-side culling (owned by the GPU-driven drawing thread).
