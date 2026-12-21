# Engine docs (Terrane)

Notes on the engine, Terrane. Engine code (`crates/terrane_*`) never names the game. The rule and the guard are in
`BOUNDARY.md`. Start at `docs/INDEX.md` for the area row.

| File | What it covers |
| --- | --- |
| `BOUNDARY.md` | What belongs in the engine and what belongs in the game, and the guard test. |
| `APP_STRUCTURE.md` | `crates/terrane_app`: modules, threads and the render path. |
| `ENGINE_NOTES.md` | Short form of the engine design, with the stack and crate versions. |
| `WORLDGEN.md` | How the world is made: deterministic from the seed. |
| `FINE_VOXELS.md` | Props on a grid finer than the block grid (about 1/10 block). |
| `MODEL_BLOCKS.md` | State blocks drawn as fine-voxel models. |
| `WATER.md` | The water surface, underwater look, ramps and water level of detail. |
| `WEATHER.md` | Rain, fog, lightning and wind. |
| `GROUND_BLEND.md` | Connected ground (`TERRANE_BLEND`). |
| `LIGHT.md` | Light sources: registering a level, the flood fill, baked pools, edits and switches. |
| `PERFORMANCE.md` | Loading, meshing, shadows and saves: the measured numbers. |
| `RENDERING_ROADMAP.md` | Rendering work: transparency, sprites and underwater. Its status lines are dated. |
| `REFERENCE_DISSECTION.md` | Notes from the reference clips, for technique only. |

Files here describe the engine as it was on the date in each file. Check the code before you act on a path or version.
