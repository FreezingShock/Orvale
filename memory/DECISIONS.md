# Decisions

| Date | Decision | Status |
| --- | --- | --- |
| 2026-11-29 | Plinky (2D pixel game) is retired in favor of this project | Decided |
| 2026-11-29 | Engine is named Terrane | Decided |
| 2026-11-30 | The game is named Orvale. Engine (Terrane) and game (Orvale) stay separate in code and docs | Decided |
| 2026-11-29 | The game's visuals and UI follow the Farcairn direction (sunset palette, Marcellus and Spectral type, cairn mark). Farcairn is a look, not the game's name | Decided |
| 2026-11-29 | All Rust with wgpu. No C++ | Decided |
| 2026-11-29 | Engine first; what the game is comes later. A button simulator is one idea, not a commitment | Decided |
| 2026-11-29 | Every block editable at runtime. Editing at block scale, not fine-voxel scale | Decided |
| 2026-11-29 | Player spawns in a landmark plaza at the origin. Terrain is endless in all directions with other landmarks around it | Decided |
| 2026-11-29 | Current focus: procedural terrain, level of detail, caching, the custom engine | Decided |
| 2026-11-29 | Renderer pinned to wgpu 24 because it was written without a compiler. Move to 30 once it runs | Temporary |
| 2026-11-30 | Code lives in the public GitHub repo FreezingShock/Orvale. Changes land by PR with auto-merge (squash) into `main`; required CI checks `core-tests`, `app-windows`, `app-macos` | Decided |
| 2026-11-30 | One long-lived branch (`main`). No integration branch unless `main` breaks often (see `docs/WORKFLOW.md`) | Decided |
| 2026-11-30 | The @cezoram_ reference frames stay out of the public repo, on Nathan's machines only | Decided |
| 2026-11-30 | Work is done by parallel threads, each owning one part's files, following `docs/WORKFLOW.md` | Decided |
| 2026-11-30 | Game-only code moves into its own crate (`crates/orvale`) when the first game feature (UI, journal) is built | Planned |
| 2026-11-30 | Vsync is on by default (Fifo, locked to the monitor's refresh). V toggles to uncapped (Immediate, may tear). Camera movement uses a smoothed frame step (`terrane_app/src/pacing.rs`) so motion does not judder | Decided |

| 2026-11-30 | Trees are data: a species is a silhouette plus block types (`terrane_core/src/tree.rs`). Six species, placed from the seed. Theme and placement rules in `docs/game/TREES.md` | Decided |
| 2026-11-30 | Each biome has one grass block (`terrain::grass_for`); the ground top and broadleaf leaves use it. Leaves match the ground beside them | Decided |
| 2026-11-30 | Far levels 0 to 2 draw the same trees at coarse resolution; levels 3 and up use a leaf carpet, because planting every far tree cost about 6 times the generation time | Decided |
| 2026-11-30 | Ground foliage (tall and short grass, ferns, daisies, poppies) is fine-voxel sprite data in `terrane_core/src/foliage.rs`, placed from the seed by world column with noise patches. Not drawn yet: needs the fine-voxel layer in the renderer, which waits for the main.rs split. See `docs/game/FOLIAGE.md` | Decided (data); Open (drawing) |
| 2026-11-30 | The fine-voxel layer is generic engine code: meshing, half detail and distance bands in `terrane_core/src/fine.rs`, drawing in its own crate `terrane_props` (instanced, one draw per prop per chunk). Props use a grid of 10 cells per block. Wiring into `terrane_app` waits for the main.rs split. See `docs/engine/FINE_VOXELS.md` | Decided |
| 2026-11-30 | The spawn village is content in `terrane_core/src/village.rs` for now (like the tree species); it moves to `crates/orvale` later. Layout and rules in `docs/game/VILLAGE.md` | Decided |
| 2026-11-30 | Spawn ground eases back to the land over 3.5 times the plaza radius (was 2.4), and trees clear to 56 blocks with a soft edge to 86 | Decided |
| 2026-11-30 | Village trees and hedges are left out until far levels draw landmark props; the far-canopy test checks every leaf block | Decided |
| 2026-11-30 | Docs-only PRs skip the two app builds; required check names unchanged; app builds stay `--release`; merge queue off for now (`docs/GITHUB_SETUP.md`) | Decided |
| 2026-11-30 | Water is its own pass: solid faces are kept where they meet water, and water is a translucent surface with the seabed depth in each cell. Seabed props (rocks, seagrass) are fine voxels placed by `terrane_core/src/seabed.rs` | Decided |

## Open
- Which landmarks the game actually wants. The seven in code are stand-ins.
- Chunk size: 32 now; 62 if the bitwise mesher crate is adopted.
- Whether the far world needs more than 5 detail levels.
- What the game is beyond exploration.
- Whether the laptop is the Mac or a second Windows machine.
- Farcairn retune of the green foliage blocks (repaints the whole world; see `docs/game/TREES.md`).
- Fine-voxel (about 1/10 block) layer for props: foliage sprites exist as data; the renderer does not draw them yet. Trees are block-scale until it does.
