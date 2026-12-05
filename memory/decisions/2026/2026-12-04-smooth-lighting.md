# Smooth lighting: occlusion in the mesher, lantern light in the shader

Status: Decided and built (PR "Smooth lighting: ambient occlusion and lantern light"). Planned for the sky thread: drive `night` from the world clock.

## Decisions
- **Ambient occlusion is computed by the mesher, per face corner.** `terrane_core::mesh::ao` gives each kept solid face four corner levels, 0 (deepest crease) to 3 (open), by the usual voxel rule: two in-plane neighbours and one diagonal in the layer outside the face. Two bits per corner, stored in bits 48-55 of the quad (`mesh.rs` doc comment has the layout).
- **Greedy merging respects occlusion.** A face cell carries its key with its block id, so faces merge only when their corners match. Flat open ground still merges into large quads; creases split.
- **Leaves neither occlude nor receive occlusion.** Canopies would split most merged terrain faces. Measured on seed 7 over the whole view: occlusion on leaves gave 2.1 million quads, leaves off gave 1.75 million, no occlusion at all gave 1.58 million. The 1.75 million is about +10% quads and +10% GPU vertex memory (145 to 160 MiB in the bench's whole-view count).
- **Glass and water take no occlusion.** Glass is see-through; water has its own pass.
- **Occlusion reaches the shader in vertex alpha bits 6-7** (face bits 0-2 and leaf mode bits 3-5 unchanged). The app splits each rectangle along the diagonal whose corners are darker in sum.
- **Occlusion darkens ambient light only, toward blue-purple** (`AO_SHADE` in `shader.wgsl`), never toward black, and not the sun term.
- **Lanterns are light sources.** `Mesh::lamps` lists the `Lantern` blocks in each chunk (finest level only, in the app). The frame passes the nearest 16 to the camera as `Globals::lamps`. Each adds warm light (`LAMP_COLOR`) that falls to nothing at `LAMP_REACH` blocks. Lantern light has no shadows: it passes through walls. Known limit.
- **Lantern strength and night are two uniforms** (`Globals::env`): x lantern strength (0.2 by day, 1.0 at night), y night (0 by default). Night tints ambient toward blue-purple and cuts the sun term by 80%. The game's sun is still fixed at golden hour, so the default is day; the sky thread should set night from `WorldTime`.
- **Capture pose `night`** (`night_village` preset) sets night to 1.0. `noon_village` uses the high noon sun.
