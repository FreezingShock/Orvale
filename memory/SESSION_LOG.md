# Session log

## 2026-11-29

Made
- Reference pack from two @cezoram_ clips (250 frames, 26 scenes). Two more clips failed to upload and are still missing; the water wheel is believed to be in one.
- Voxel Style Lab: browser study of the look (snapped shadows, fog, water, clouds, rain, dig and build).
- Voxel Engine Blueprint doc and three brand boards.
- `terrane_core`: world plan, 8 biomes, 8 landmarks, palette chunks, greedy mesher, 5 detail levels, LRU cache, region saves.
- `terrane_app`: window, sky, fogged flat-shaded terrain, streaming on a worker thread, fly camera, dig.

Verified
- `terrane_core` compiles and passes 6 tests. Seed 7: 2,401 chunks in view, generated in about 0.5 s and meshed in about 2.3 s on one thread.

Not verified
- `terrane_app` was written without being compiled. Expect compile errors on first build.
- Nothing has been profiled on the RTX 3060 Ti or the Mac.

Next
1. Get `terrane_app` building and on screen.
2. Grid-snapped shadow map (port from `reference/style-lab/voxel-style-lab.html`).
3. Water as its own translucent pass.
4. Bitwise mesher and more worker threads.
5. Skirts or stitching at detail-level seams.

## 2026-11-30

Made
- Put the folder under git and onto GitHub `FreezingShock/Orvale` (public) through a PR.
- Named the game Orvale; Terrane stays the engine; Farcairn is the look. Split docs into `docs/engine/` and `docs/game/`.
- Added `PITFALLS.md`, `docs/WORKFLOW.md` (parallel thread workflow, branch strategy), `docs/GITHUB_SETUP.md`
  (rulesets and settings for Nathan), `docs/game/GAME.md`.
- Copied the Farcairn UI mockups canvas (4 boards) into `brand/ui-mockups/`.
- CI: `core-tests` (Ubuntu), `app-windows`, `app-macos`, and an informational `lint`. Dependabot for actions.
- `run.bat`: fixed `>/dev/null` (it was writing a stray `C:\dev\null` file), skip frame extraction when the
  zip is absent, `TERRANE_NOPAUSE=1` skips the pauses. Added `update_and_run.bat` and `update_and_run.sh`.
- `.gitignore`: reference frames, contact sheets, saves, build log, env and key files stay out of the repo.
- Rewrote CLAUDE.md, the project instructions text and the decisions table for the Orvale/Terrane split.

Verified
- On the PC: `cargo test --release -p terrane_core` passes 6 tests; `cargo build --release -p terrane_app` builds.
- CI results are on the PR that carried this change.

Not verified
- No code changed, and nobody looked at the running game this session.
- `rustfmt --check` fails on about 70 files and clippy gives about 35 warnings; left for a separate PR.
- `update_and_run.sh` not run on a Mac.

Next
1. Nathan sets the `main` ruleset and settings in `docs/GITHUB_SETUP.md`.
2. Run the game on the PC, screenshot it, and compare with the reference.
3. Format and clippy cleanup as its own PR, then make `lint` required.
4. Then the priorities in `memory/PROJECT_INSTRUCTIONS.md`.

## 2026-11-30 (Clear lint debt: formatting PR)

Made
- Ran `cargo fmt --all` across the repo. Formatting only, no logic changes (14 files, about 2,160 lines added and 460 removed, 73 files were off format).

Verified
- `cargo fmt --all -- --check` passes.
- `cargo test --release -p terrane_core` passes 6 of 6 tests (Linux container, release).
- `cargo build --release -p terrane_app` builds (Linux container, wgpu 24.0.5).

Not verified
- Windows and macOS builds were not run here; CI's `app-windows` and `app-macos` are the check.
- Nothing was run on screen.

Next
- Clippy warnings in a second PR, avoiding LOD, meshing and worldgen files until those threads merge.

## 2026-11-30 (perf audit)

Made
- `docs/engine/PERFORMANCE.md`: a code-read audit of meshing, chunk loading, shadows and saves, with
  seven ranked findings and a suggested order. Nothing in code changed.

Verified
- Read the source at origin/main `c62fa7b`. Confirmed: all first-party code is Rust (no C or C++ files
  tracked); `terrane_core` has no dependencies; `World::flush` runs only on quit.

Not verified
- No timings were taken. Every ranking is from reading the code. A timing harness is the first item.
- Whether any crate in `Cargo.lock` compiles C (`cargo tree -i cc` on the PC).
- Shimmer in the shadow map is from the texel arithmetic, not from watching it.
- Doc-only change; no build or test was run.

Next
1. Timing harness in `terrane_core` so the ranking can be checked.
2. Fix the stale-chunk check (O(stale × queue) per loop).
3. Flush dirty edits to disk on a timer, not only on quit (edits are lost on a crash today).

## 2026-11-30 (timing harness)

Made
- `crates/terrane_core/src/bin/bench.rs`: times generation (no cache) and meshing (through `World`, as
  the app runs it) for the same view the app uses (radius 6, 5 levels). Std only, no new dependency.

Verified
- `cargo test --release -p terrane_core`: 6 passed.
- `cargo run --release -p terrane_core --bin bench -- 7` on the build machine (Windows, release):
  generation 5,402 chunks/s (2,744 chunks, 0.51 s). Meshing through `World` 827 chunks/s (3.3 s).
  755,368 quads in view, about 275 per chunk.

Not verified
- Only one seed and one machine. Not run on the Mac.
- Single thread. The numbers are a baseline for the worker-pool and quad-expansion work in
  `docs/engine/PERFORMANCE.md`.

Next
1. Fix the stale-chunk check (hash set) as its own PR.
2. Timer-based `World::flush` (edits reach disk before quit).
## 2026-11-30 (worldgen thread: column cache and exit check)

Made
- `Generator::columns` cache cap raised from 512 to 2048 sets (`COLUMN_CACHE_SETS`). The view needs about 845, so the old cap cleared the cache during normal movement (PERFORMANCE.md item 6). Output is unchanged; only the cache size moved.
- `Generator::generate_exact`: same chunk as `generate`, with the cheap sky and deep-rock exits switched off. Lets tests check the exits.
- Test `cheap_exits_never_change_a_chunk`: seeds 1, 7, 99, lod 0 and 1, a 16x16x6 chunk block each.

Verified
- `cargo test --release -p terrane_core`: 7 tests pass (6 old, 1 new), on the cloud Linux container.
- Scratch sweep, not committed: 5 seeds x 46,080 chunks (lod 0 and 1, 48x48 columns, 10 levels): 0 chunks differ between `generate` and `generate_exact`.
- Scratch timing, seed 7, 5 detail levels around spawn, one thread, cloud VM: about 0.55 s to generate all 2,401 chunks (lod 0: 190 us per chunk; lod 4: 730 us per chunk).

Not verified
- Not built on Windows or macOS. No GPU here, so nothing was seen running. The cache change is in `terrane_core` only.
- The spawn plaza is unchanged this session. Its geometry is checked by the existing test only, not by eye.
- Tree canopy at chunk edges from the neighbouring column is not proven safe by the sweep; it is only checked in the sampled area.

Next
1. Remove the duplicate `fbm` in `height` and reuse the `hills` value (same output).
2. Cache `plant_trees` heights per 7x7 cell (PERFORMANCE.md item 6, second half).


## 2026-11-30 (Clear lint debt: clippy PR)

Made
- Clippy fixes outside worldgen and LOD: `chunk.rs` (`div_ceil`), `region.rs` (`repeat_n`, a type alias for the per-region map), `bin/worldmap.rs` (parentheses where precedence was unclear). Same behavior.
- Formatted `bin/bench.rs`, which landed on main after the rustfmt PR and was not formatted (it broke `cargo fmt --check`).
- PITFALLS: rustfmt is clean; 23 clippy warnings left, in `gen.rs`, `plan.rs` and `lod.rs`.

Verified
- `cargo fmt --all -- --check` passes.
- `cargo clippy -p terrane_core --release --all-targets`: 23 warnings left, all in `gen.rs`, `plan.rs`, `lod.rs`.
- `cargo test --release -p terrane_core` passes 6 of 6 (Linux container).
- `cargo build --release -p terrane_app` builds (Linux container).
- `worldmap 7` runs to completion (Linux container).

Not verified
- Windows and macOS builds: left to CI.
- Nothing run on screen.

Next
- Worldgen and LOD threads clear the remaining 23 clippy warnings, then `lint` can be made required.
## 2026-11-30 (worker: stale check and timed save)

Made
- `terrane_app` worker: the stale-chunk check no longer scans the whole queue for every stale chunk.
  It tests against a hash set of queued chunks (`covered`), which is linear in the stale list. Before, it was
  stale × queue on every loop, which is quadratic.
- The worker writes edits to disk every 30 seconds (`World::flush`), not only on quit. A crash now loses at most
  30 seconds of edits, not the whole session.

Verified
- `cargo test --release -p terrane_app`: `covered_matches_the_box_test` passes. It checks the new test against the old box test on random sets.
- `cargo build --release -p terrane_app` builds with no warnings.
- Ran the game on the PC for 25 seconds with no input. Live window title reads x -52, y 63, z -52 the whole time,
  180 fps, 1260 chunks. Closed cleanly. Screenshot rendered correctly.

Not verified
- The 30-second save is not exercised in a running game: no block was edited, so nothing was dirty.
- No timing of the stale-check speedup. The win is algorithmic; the number is not measured.
- macOS build not run locally (CI `app-macos` will build it).
- Earlier screenshots showed the camera away from spawn (x 447, z 685; x 278, z 81). Not reproduced
  with no input. Most likely keyboard input during those runs. Spawn code is correct (x -52, z -52).

Next
1. Measure the worker loop cost with a timing run on a seed with a moving camera.
2. Shadows (`main.rs` draw path) and quad-to-vertex expansion, when the seams and shadows threads have merged.

## 2026-11-30 (fix detail-level seams, thread `claude/project-thread-3mz6r8`)

Made
- Side walls only where levels meet. `lod::open_faces` walls a chunk's face unless the same-level chunk beyond it is drawn. Same-level neighbours stay closed, which removes the walls between equal-level chunks (perf audit item 7).
- `World::padded` takes six per-face flags. `mesh_open` is replaced by `mesh_seams(pos, open)`. Open faces skip generating the neighbour, so fewer chunks are generated.
- The world thread re-meshes a sent chunk when a neighbour changes level, so a boundary never stays with a stale wall state. Per-chunk flags are dropped with the chunk.
- `mesh_padded` builds both sides' visibility masks in one pass per axis (perf audit item 7, mask note).
- Tests: `seam_walls_appear_only_where_levels_meet` checks every drawn face against the level across it, and the world floor stays closed. `open_walls_only_add_faces`.

Verified
- `cargo test --release -p terrane_core`: 8 pass (6 old, 2 new). Built on Linux, no GPU.
- `cargo build --release -p terrane_app` builds.
- Bench, seed 7, view radius 6, 5 levels, 2,744 chunks: quads 755,368 before, 711,661 after (about 6% fewer). Mesh pass 2.71 s before, 1.96 s after, one run each on the same box, so the time is rough. Chunks generated 3,724 before, 2,744 after.

Not verified
- Nothing has been seen running. This cloud container has no GPU, so there is no screenshot and no look at the seams.
- Pops from a ring swap are not removed. A swap still changes a chunk's shape. Removing those needs geomorphing in the vertex shader (a separate task that touches `shader.wgsl` and the vertex layout).
- Forest canopies: a level-0 tree is a trunk and crown, while a level-1+ forest is leaf cells on top, so a forest silhouette changes at the ring edge.

Next
1. Nate pulls on the PC and runs the game. Look at ring edges at the near/far boundary and the far edge of the view.
2. If a seam still shows, the next candidate is geomorphing or matching the far forest's canopy to the near trees.

## 2026-11-30 (shadows: texel snapping, culling, caching, thread `claude/project-thread-yqvu93`)

Made
- `terrane_app` `shadow_matrix`: the sun's box is snapped in the sun's own frame to whole steps of 16 shadow
  texels (16 × 0.146 blocks = 2.34 blocks). Before, the box was snapped in world space to 16-block steps,
  which does not line up with the tilted light's texel grid, so the edges slid as you moved (shimmer,
  PERFORMANCE.md item 4). Now a world point lands on the same texel lines whatever the camera does.
- Culling: the sun pass skips level 0–1 chunks whose box lies outside the light's clip volume (`chunk_in_light`).
- Caching: the depth map is redrawn only when the snapped box key changes or a level 0–1 chunk arrives or leaves
  (`shadow_dirty`). A still camera with no chunk changes draws no shadow pass.
- Depth range unchanged (±700 blocks along the sun, 1 to 1400 in light depth). Shadow map still 4096².
- `shader.wgsl` not changed. The shadow lookup already reads `g.light_vp`, which is the matrix the map is drawn with.

Verified
- `cargo build --release -p terrane_app`: builds, no warnings (Linux container).
- `cargo test --release -p terrane_app`: 4 pass, including new `shadow_texels_stay_on_the_same_world_lines`,
  `shadow_matrix_is_unchanged_for_small_moves`, `chunks_outside_the_sun_box_are_culled`.
- `cargo test --release -p terrane_core`: 9 pass.
- `cargo clippy --release -p terrane_app`: same 3 warnings before and after (none new).

Not verified
- Nothing seen running. No GPU in this container, so no screenshot and no look at shimmer or shadow edges.
- The redraw count while walking and the cost of culling are not measured.
- Shadow map size 4096 kept. Whether 2048 looks the same at 16 MB is still open; check on the PC.
- macOS build left to CI `app-macos`.

Next
1. Nate runs the PC build and walks around in daylight with shadows on. Look for shimmer on the ground and tree edges.
2. If the shadow map looks blocky at the reach edge, try a smaller `SHADOW_STEP` (fewer texels per step).

## 2026-11-30 (sea level 47, thread `claude/sea-level-47`)

Made
- `SEA` changed from 40 to 47 in `terrane_core/src/lib.rs`. The water surface is now block 48, a multiple of 16. Every level of detail up to 16 blocks per cell has an exact water surface, so the water no longer steps at a ring boundary.
- Cause of the lines (Nate's screenshot): with sea at block 40, the water top was block 41. A 2-block cell can only top out at an even block (40 or 42), so the coarse water sat one block off the fine water. That step showed as a dark line across the ring edge.

Verified
- `cargo test --release -p terrane_core`: 9 pass.
- `worldmap` runs for seed 7.
- `cargo build --release -p terrane_app` builds.

Not verified
- Not seen running. Shore, beach and spawn heights move up 7 blocks, so check the spawn plaza and beaches on the PC.
- Sand and slope steps at ring boundaries are not fixed by this change. Those need a crossfade or geomorph as a follow-up.

Next
1. Nate checks the water lines are gone and the spawn plaza sits above the water.
2. A follow-up PR for the sand and slope steps (crossfade or geomorph).

## 2026-11-30 (smooth v-sync matched to the monitor, thread `claude/project-thread-hp5l4z`)

Made
- `terrane_app/src/pacing.rs` (new, no GPU code): `present_mode` picks Fifo when vsync is on, and Immediate
  when it is off (Mailbox, then Fifo, if Immediate is missing). `Pacer` turns the measured frame time into the
  camera step. Frames near the running average use the average, so a wobbling clock does not wobble the camera.
  A stall or a real change of rate is shown as measured, and a new rate is accepted after six frames in a row.
- `main.rs`: surface starts on Fifo. The monitor refresh comes from winit (`current_monitor` then
  `refresh_rate_millihertz`, fallback 60 Hz), read at start and when the window moves. V toggles vsync.
  The title shows `vsync on|off at N Hz`. The old `dt.min(0.1)` is now `MAX_STEP` inside the pacer.
- Present mode is kept in the surface config. Toggling reconfigures the surface only when the mode changes.

Verified
- `cargo fmt --all` clean.
- `cargo build --release -p terrane_app`: builds with no new warnings.
- `cargo test --release -p terrane_app`: 7 pass (6 new pacing tests: present-mode choice, steady jitter,
  first frame, stall, rate change, set_hz).
- `cargo clippy --release -p terrane_app`: 2 warnings, both in code this change does not touch (`expand`, one
  `clone` in pipeline setup). Pre-existing.

Not verified
- Nothing has been seen running. This cloud container has no GPU and no display. No screenshot, and no look at
  whether motion is smooth at 144 or 165 Hz.
- Windows and macOS builds: left to CI (`app-windows`, `app-macos`). `monitor_hz` uses the public winit API,
  which compiles on every platform, but the returned value is only checked on the PC.
- Whether Fifo holds 165 fps in the real scene. If the frame takes longer than one refresh, Fifo drops to half
  rate, which judders. FifoRelaxed would avoid the halving but tear. Choose after timing on the PC.

Next
1. Nathan runs the game on the PC and presses V. Check the title shows `vsync on at 165 Hz` (or the monitor's
   real rate) and that walking is even. Note whether the fps stays at the refresh rate in the scene.
2. If it still judders with fps at the refresh rate, the next step is to measure frame times in the title.

## 2026-11-30 (trees: six species, placed from the seed, thread `trees-species`)

Made
- `terrane_core/src/tree.rs` (new): six species (spruce, oak, birch, maple, acacia, willow), each a silhouette
  plus block types. `grow` turns one planted tree into blocks; every roll comes from the seed and the tree's cell.
  `choose` picks a species from the biome. New block `Birch` (pale bark), appended so existing block ids keep their meaning.
- `gen.rs`: `plant_trees` uses the species. Levels 0 to 2 plant the same trees; levels 3 and up use `far_carpet`
  (one leaf stack per forest column, leaf from the species table). Old carpet code removed.
- `docs/game/TREES.md` (new): species, palette mapping to the Farcairn colors, placement, far-level rule, cost, open items.
- Tests in `tests/core.rs`: `every_species_grows_within_its_reach_and_is_stable`, `far_levels_draw_the_near_canopy`.
- `bin/treesheet.rs` (new): offline PNG renders of the species and a forest at levels 0 and 1, from the generator.
  No window, no input.

Verified
- `cargo test --release -p terrane_core`: 11 pass (9 old, 2 new). Core has no dependencies.
- `cargo build --release -p terrane_app` builds (Windows, this worktree).
- `cargo fmt --all -- --check` passes. Clippy: only the existing `plan.rs` warning remains.
- Bench, seed 7, same view: merged main 0.45 s, with trees 0.61 s (about 35% more). Full-detail trees at every far level were 2.3 s; cut by the far-carpet rule.
- Renders from `treesheet 7`: `treesheet_species.png` shows six distinct species and a snowy spruce; forest lod 0 and lod 1 show the same canopy shape.

Not verified
- Not seen running in the game. No game window was opened: the headless capture mode is not on main yet, and launching
  the window would take focus from other work on the PC. The pictures are offline renders of the same generator output.
- Meshing time not re-measured after the tree change.
- Oak reads as a clump at block scale; its branches are short.
- Far carpets at levels 3+ carry no species shape. Ground height of far trees at levels 3+ is not used (no far trees there).

Next
1. Game screenshots of each species and the forest once the headless capture mode lands on main.
2. Nathan decides the Farcairn retune of the green foliage blocks (see `docs/game/TREES.md`).
3. If far seams show at level 2 to 3, the far carpet is the next candidate for a per-species stack.

## 2026-11-30 (leaves take the biome grass color, thread `trees-species`, PR for branch `leaves-biome-grass`)

Made
- Each biome has one grass block (`terrain::grass_for`): forest ForestGrass, autumn OliveGrass, pine forest PineGrass,
  meadow Grass. The ground top uses it, and broadleaf leaves use the same block. Shade blocks ForestLight, OliveLight,
  PineLight (new). Blocks appended to the table; existing ids unchanged.
- `Tree` carries its `biome`; `Species::leaves(biome)` and `far_leaf(biome)` replace the fixed palette.
  Maple and birch take the autumn olive; AutumnLeaf and GoldLeaf are no longer used by trees (kept for block ids).
- `worldmap` map colors follow the same grass block per biome.
- `treesheet` shows each species in its home biome, plus birch in autumn.
- `docs/game/TREES.md` palette section rewritten.

Verified
- `cargo test --release -p terrane_core`: 11 pass, including the far-level test (leaf list now covers the new blocks).
- `cargo fmt --all -- --check` passes.
- Renders: `treesheet_species.png` shows the biome tints (forest green, autumn olive, meadow green, pine, snow).

Not verified
- Not seen running in the game. The per-biome ground colors and leaves are checked only in the offline renders.
- Worldgen: the ground color change alters terrain colors in every biome with grass; saves keep old block ids.

Next
1. Nathan decides whether the ground grass should vary by biome too (terrain change).

## 2026-11-30 (spawn village overhaul, thread `Overhaul the starting village`, branch `claude/project-thread-ncf6fo`)

Made
- Terrain blend around spawn: the plaza's ground eases back to the land over 3.5 times its radius (was 2.4).
  `plan.rs` gets `Kind::blend_outer`, `Kind::clear_radius` (56 for spawn), `Landmark::tree_allowed` (soft edge to 86).
  `terrain.rs` changes one loop to use `blend_outer`; `gen.rs` uses `tree_allowed` for tree candidates.
- `village.rs` (new): stone disc with a cairn (kept: lantern at dy 10), a well, seven buildings in five kinds
  (tavern, smithy, chapel with a bell tower, two cottages of different roofs, small cottage, barn), winding stone and
  dirt paths from the disc to each door with trodden grass beside the dirt, lantern posts, barrels, a bench, a cart, a
  hay stack, flower beds, low fences. All doors face the plaza.
- `block.rs`: five blocks appended (Thatch, Tile, Rose, Wheat, WornGrass); COLORS is now 29 entries.
- `bin/villagesheet.rs` (new): offline oblique and top-down PNGs of the spawn area, from the generator.
- `docs/game/VILLAGE.md` (new), `PITFALLS.md` (two lines), `memory/DECISIONS.md` (three rows).

Verified
- `cargo test --release -p terrane_core`: 11 pass, including the spawn-plaza test and determinism and load-order tests.
- `cargo build --release -p terrane_app`: builds on Linux (no GPU run).
- `cargo clippy -p terrane_core`: no warnings in the new code. One existing warning in `plan.rs` (map_or) is left alone.
- Bench (seed 7, same machine): generation 0.934 s on the base commit and 0.934 s on this branch. No measurable cost.
- Terrain scan, seeds 1 to 40: the worst plateau gap is 8.5 blocks (was 18.8); the steepest step at 55 blocks out is
  0.3 per block (was 0.9). Seed 7 render: `village_oblique.png`, `village_top.png`, and a 30-block close-up.

Not verified
- Not seen running in the game. This cloud container has no GPU and no display. Pictures are offline renders of the
  generator's blocks with flat shading, not game screenshots.
- Windows and macOS builds: left to CI (`app-windows`, `app-macos`).
- The far levels (1 and up) of the village were not looked at. Landmark props are sampled coarsely there.
- The user's own spawn (their screenshot) may be a seed not in the scan; the pit it showed is not reproduced in seed 7.

Not done, on purpose
- Village trees and hedges: removed. Their leaves are missing at far levels and the far-canopy test caught it.
- Fine voxels for props: the engine has no fine-voxel layer yet. The prop lists are data for it later.
- Moving the village to `crates/orvale`: waits for that crate.

Next
1. Nathan runs the game on the PC and walks to spawn. Check the blend (no cliff at the plaza edge) and the village colours.
2. Fine-voxel layer (foliage thread): move fences, lanterns and flower beds to it.
3. Far rule for landmark props, then bring back village trees and hedges.

1. Check forest and autumn greens at sunset in the game; retune the values if they clash with the sky.

## 2026-11-30 (CI speed and auto-merge, thread `ci-speed`)

Made
- `.github/workflows/ci.yml`: new `changes` job lists the PR's files through the REST API. Docs-only PRs (`docs/`,
  `memory/`, `brand/`, top-level `*.md`) skip `app-windows` and `app-macos`; their check names still report.
  Any other change, a push to `main`, or a merge-queue run builds everything. `cache-on-failure: true` on every
  Rust cache. `merge_group` trigger added (inert until a queue is turned on). Job names unchanged.
- `.github/dependabot.yml`: action updates grouped into one monthly PR.
- `docs/GITHUB_SETUP.md`: docs-only rule, speed notes, merge-queue trade-off. `PITFALLS.md`: no workflow-level
  `paths-ignore`. `memory/DECISIONS.md`: one row.

Verified
- Baseline from the Actions API, last 30 runs: warm PR and main runs 55 to 82 s wall clock, `app-windows` the slowest job.
  Cold Windows cache 140 to 180 s.
- Locally, Linux 4 cores, cold: `cargo test --release -p terrane_core` 7 s; `cargo build -p terrane_app` 41 s; `--release` 74 s;
  warm release rebuild after a one-line edit 4 s. Debug build not adopted (see `docs/GITHUB_SETUP.md`).
- YAML parses; the job names and required-check names match the ruleset (`core-tests`, `app-windows`, `app-macos`).
- The file-filter logic was run against real PRs 12 and 14 (both code, `build app jobs: true`) and against sample paths.

Merged
- PR #15 (squash, `a66c8ba`) ran on GitHub with the new workflow: `changes`, `core-tests`, `lint`, `app-windows` and `app-macos`
  all green. Its run built the apps because the PR changed `.github/`.
- The ruleset was read through the API and is unchanged. Nathan changes nothing for this PR.

Not verified
- The skip-counts-as-passing behaviour for a docs-only PR. The docs-only check PR below is the test.
- Windows and macOS timings after this change. Measured only on Linux here, and the new run times on GitHub are not compared yet.

Next
1. Docs-only check PR (changes this log only): confirm `app-windows` and `app-macos` show as skipped and that it merges on its own.
2. Nathan decides whether to turn on a merge queue. Recommendation: wait until `main` breaks from parallel merges.

## 2026-11-30 (water lines at ring boundaries, thread `claude/water-ring-lines`)

Made
- A level-1 cell was solid sand at the water line where the fine column under it was water. Its side wall showed as a dark line across the water at every ring edge. Measured on seed 7 (`tests/water_levels.rs`): 8,542 level-1 columns were coarse-solid over fine-water before the change, and none after.
- Cause: each coarse cell took its height from one sample, so it could say land where the fine column was under water. Fix: a coarse cell is water if any fine column under it is under water. `Column` now has `low` (lowest fine ground under the column); the water test uses it.
- Level 1 uses the exact four fine columns. Levels 2 and up take the lowest of the 3x3 centre heights already computed, which is approximate and cheap.

Verified
- `cargo test --release -p terrane_core`: 12 pass, including the new `coarse_cells_are_water_wherever_fine_water_is`.
- Bench, seed 7, same machine, main vs this branch: generate 0.69 s vs 0.98 s; mesh 2.15 s vs 2.41 s; quads 887,471 vs 886,102. Generation is about 40% slower. The first version (exact 4x4 footprint on every level) was 5x slower and was dropped.

Not verified
- Not seen running. The water lines are expected gone at level 1 boundaries, but the coordinator's `ring_water` preset on the PC is the check. Levels 2 and up are approximate; a line there would point to the 3x3 estimate.
- 490 level-1 columns now show a blue water top over a sand column with the same top height. That is a colour edge at the shore, not a step.
- Sand and slope steps (solid top heights that differ between levels) are not changed here. That's the crossfade or geomorph follow-up.

## 2026-11-30 (memory log merge conflicts, thread `ci-speed`)

Made
- `.gitattributes`: `merge=union` on `memory/SESSION_LOG.md` and `memory/DECISIONS.md`.
- `docs/GITHUB_SETUP.md`: section on memory log conflicts, with the caveat below and the per-session-file alternative.

Verified
- `git check-attr merge` reports `union` for both files.

Not verified
- Whether GitHub's server-side merge honours `merge=union`. Not tested on github.com.

Next
1. Nathan decides whether to move to one log file per session if PRs still go dirty.
## 2026-11-30 (water pass: surface, seabed depth, props, shore, thread `claude/project-thread-xh97us`)

Made
- Water is meshed on its own (`terrane_core/src/mesh.rs`). Solid faces are kept where they touch air or water, so the seabed shows through. Water faces are kept where they touch air: one quad per cell, not merged, each carrying the seabed depth in bits 40-47.
- Depth comes from the generator's columns (`seabed::water_depths`), so it does not read neighbours. Digging a seabed does not update the depth tint until the chunk is regenerated.
- `water.wgsl` (new, own file): the surface waves (three travelling sines, damped to nothing at the shore), shallow-to-deep colour by depth, quarter-block caustics, shore foam on the first ring of water, sun glitter from the wave normal, fog into the sky colour. Surface sits 0.12 block below its block top (`WATER_DROP`) so sand tops at the sea line no longer z-fight with it. The same offset applies at every level of detail, so level seams stay closed.
- Seabed relief (`terrain.rs`): up to 5 blocks of rise and dip on the sea floor, fading out at the shore. Max change keeps every point under the sea below the sea.
- Shore profile (`terrain.rs`, `shore_profile`): land within 6 blocks of the sea is pulled down to a gentle slope (about 1 in 2 at the water's edge), so the beach is a wide band. Heights at or below the sea do not change, so the coastline does not move.
- Seabed props (`terrane_core/src/seabed.rs`): rocks on water 2+ blocks deep, seagrass on sand 3 to 12 blocks deep. Placed from the seed and the column only. Only the finest level has props. Rocks are fine-voxel ellipsoids sitting on the floor; seagrass is three one-voxel-wide blades that bend, with the root fixed and the tip swaying in the shader.
- `water.rs` (new): builds the fine-voxel meshes, owns the water and prop pipelines and buffers, draws props then surface after the solid world. `main.rs` changes are the hook only: `Msg::Mesh` carries the extra data, the worker builds it, the frame loop uploads and drops it, and the main pass calls `water.draw`.
- `world.rs`: `mesh_seams` passes the depth into the mesher. Nothing else in world.rs changed. `gen.rs` is not touched.

Verified
- `cargo test --release -p terrane_core`: 14 pass (9 old, 5 new: water meshed apart with the seabed showing through; plain mesh has depth 0; props stable and inside their chunk; props only at the finest level; water depths match the seabed; shore profile keeps the sea and never dips).
- `cargo test --release -p terrane_app`: 7 pass, including `water.wgsl` parsing and validating with naga (through `wgpu::naga`), whole triangles for props, and a rock's lowest vertex sitting exactly on its base.
- `cargo build --release --workspace`: builds (Linux container). `cargo fmt` applied to the changed files only.
- Counts, seed 7, lod-0 chunks in x and z -8..8 at y 0..1 (taken before the density bump below): 512 chunks, 6 with water, 3,336 water quads, 31 props (9 rocks, 22 seagrass clumps).

Not verified
- Nothing seen running. No GPU in this container, so no screenshot, no look at the waves, the shore band or the z-fight fix. The shader is checked for syntax and types only, not for how it looks.
- Pipeline and bind-group compatibility is only checked by reading. Validation errors would show at startup on the PC.
- Windows and macOS builds are left to CI (`app-windows`, `app-macos`).
- Rock density was raised from 0.6% to 1.2% and seagrass from 2% to 3.5% of eligible columns after the counts above. Expect a few more props than those numbers.
- Props do not cast shadows. Water does not reflect anything.

Next
1. Nate runs the PC build and walks the shoreline in daylight. Check: no flicker where sand meets water; beach width reads as a slope; puddles on the flats.
2. If the shore band looks too wide or too narrow, tune `shore_profile` (the 6-block reach and the 0.5 factor).
3. If seagrass or rocks are too sparse or too heavy, tune `ROCK_CHANCE` and `GRASS_CHANCE` in `seabed.rs`.

## 2026-11-30 (shore sand: slope and water distance, thread `claude/project-thread-xh97us`)

Made
- Sand is no longer "any land within 2 blocks of the sea". A column is sand only when water is within its sand reach (`terrain.rs`, `sand_reach` and `water_within`). Reach is about 2 to 3.5 blocks on gentle ground and falls to nothing at slope 2 and up. Noise patches widen or narrow it, a low-frequency exposure field widens it at spits, and a per-column dither breaks the edge so sand fades into grass.
- Steep shore banks (slope 3 and up) are stone at any height above the sea.
- Seafloor deeper than 10 blocks is bare stone; shallower seafloor stays sand (seagrass still uses sand, 3 to 12 blocks deep).
- Inland desert is still sand by biome.
- Water search uses four directions, out to the sand reach only, so a column far from water costs a few samples. Core test time went from about 2.0 s to 3.7 s; shore columns are the cost.

Verified
- `cargo test --release -p terrane_core`: 16 pass, including `sand_above_the_sea_is_always_near_water` (every shore sand column has water within 6.75 blocks; sand covers under a quarter of the sampled land).
- `cargo test --release -p terrane_app`: 7 pass. `cargo build --release --workspace` builds.

Not verified
- Not seen running. The band widths are a guess from the numbers, not from the screenshot's terrain. Look at them on the PC.
- River mouths are not handled: the engine has no rivers yet, so spits are the only wide-beach case.

Next
1. Nate checks the shore: beach a few blocks wide on gentle ground, grass or stone on banks, no hard sand line.
2. Tune `sand_reach` (base 2.0, patch 1.5, exposure 2.5, dither 1.5) and the slope factor 0.4 if the band is too wide or narrow.

## 2026-11-30 (shore search speed, thread `claude/project-thread-xh97us`)

Made
- The water search for shore sand skips trail levelling (a small change near paths, costly to compute). Its heights are memoized per thread in a bounded map keyed by (x, z, seed). The memo is a pure function, so it changes speed, not results.
- Water search samples are whole blocks, four directions, out to the sand reach only.

Verified
- `bench` (seed 7, same view as the app): generate 2.11 s before, 1.37 s after; with the search turned off it was 0.81 s. Mesh phase 4.27 s before, 3.65 s after (noisy single runs).
- `cargo test --release -p terrane_core` and `-p terrane_app` pass.

Not verified
- Not seen running. Sand edges can differ slightly next to paths, because the search ignores trails.

Next
- If more speed is needed: a height grid for each column set in `Generator::columns`, which needs a change to gen.rs (trees thread owns it). Not done.

## 2026-11-30 (rebase onto main, prop shapes as data, thread `claude/project-thread-xh97us`)

Made
- Rebased the water branch onto main (#10 to #15). Conflicts were in `main.rs` (added fields), the two docs, and `terrain.rs` (Beach ground now grass, not the old sand; main's `grass_for` kept for the other biomes).
- Prop shapes moved into core as data: `seabed::shape(kind, seed) -> Vec<Voxel>` (position in tenths of a block, block id, shade, sway). Pure and ordered. `water.rs` only draws them, so the foliage layer can draw the same data when it lands.
- Wave motion is unchanged from the earlier entries (three travelling sines, damped at the shore, exact normal for glitter). Not tuned by eye.

Verified
- `cargo test --release -p terrane_core`: 17 pass (new: prop shapes are data that sit on the floor, no repeats, ordered by seed).
- `cargo test --release -p terrane_app`: 13 pass. `cargo build --release --workspace` builds. `cargo fmt --all -- --check` clean.
- bench after rebase: generate 1.64 s, mesh 3.9 s (single noisy runs).

Not verified
- Not seen running. The wave motion has not been looked at.

Not done, and why
- A per-column-set height grid in `gen.rs`. The shore search already shares heights through its memo, so a grid would evaluate the same points and save little. The remaining cost is the terrain height evaluation itself.

## 2026-11-30 (water look and inland sand, thread `claude/project-thread-xh97us`)

Made
- Inland sand was the desert biome: `column_with` painted every desert column sand, which made the sand patches and terraced slopes Nate saw. Desert ground is now `Wheat` straw with `OliveLight` patches. Sand comes only from the shore rule. Seagrass is `ForestGrass` to `OliveGrass`, shorter, in tight clumps. Water caustics and prop tint are lower.
- The sand test no longer skips desert, so every sand column in the sample has water within reach. It passes.
- Water (`water.wgsl`): the shallow gradient is slower (`DEPTH_FADE` 0.2). Caustics are down to 0.12. Glitter is a wide lobe (pow 48, 0.35) instead of a tight one that striped. Foam is a thin line on depth-1 water only, broken up, at 0.7 strength, instead of a broad white band. A faint shimmer drifts over the shallows.
- `docs/game/TREES.md`: desert is no longer listed as sand.

Verified
- `cargo test --release -p terrane_core` and `-p terrane_app`: pass.

Not verified
- Not seen running. Nate's PC check is the test: the stripes and white band should be gone, and the terraces should read as grass.
- Dark outlines along grass steps are the voxel side faces in `shader.wgsl`. Not changed here.
- Shore preset in capture mode waits for PR #21.
## 2026-11-30 (grass and foliage: sprites and placement, thread `grass-foliage`)

Made
- `terrane_core/src/foliage.rs` (new): five plants as fine-voxel sprites (10 x 10 x 10 voxels per block).
  Tall grass (3 variants), short grass (3), fern (2), daisy (3) and poppy (3). Every variant is a fixed
  shape from its own seeded recipe. Grass colour is the biome's grass block (`tint`).
- `spot(seed, plan, x, z, column)`: which plant, if any, grows on one column. Grass biomes only, on the
  grass top block, above water, outside landmarks. Patches come from a fractal noise field, so plants cluster.
  Flowers only in meadow patches. Everything is a function of the seed and the world cell.
- `lib.rs`: one line, `pub mod foliage;`.
- `bin/foliagesheet.rs` (new): offline PNGs of every sprite and a meadow patch, plus counts.
- `docs/game/FOLIAGE.md` (new): plants, palette, placement, what is not done.
- `tests/foliage.rs` (new): 8 tests (shape and stability, variants, height, tint, biome rules, variant use,
  clustering, order independence).
- `gen.rs` is not touched. Nothing draws foliage yet, so there is no caller for a hook.

Verified
- `cargo test --release -p terrane_core`: 11 old tests and 8 new pass. Core has no dependencies.
- `cargo fmt --all` run. Clippy: no new warnings (the one `map_or` warning is in `plan.rs`, not new).
- `foliagesheet 7`: sprites look like distinct plants (`sprites.png`). The meadow patch shows clustered
  plants. Seed 7 window at (-300, 20), 160 x 160 columns: tall grass 2755, short 3437, fern 65, daisy 497,
  poppy 378. Ferns are rare in that meadow window; they were not checked top-down in a forest.

Not verified
- Not seen running in the game. Nothing draws foliage yet, so no in-game screenshot exists. The pictures are
  offline renders from the same functions.
- The blades in the tall grass overlap into near-solid tufts at this scale. Thinning them is a tuning pass
  once the fine layer is drawn.
- Look against the Farcairn palette at sunset: not checked.

Next
1. Renderer path: a per-chunk fine-voxel mesh drawn with the existing pipeline. Waits for the main.rs module split.
2. Then the `gen.rs` hook at level 0 (after `plant_trees`), with trunks winning over plants.
3. Sway in the vertex shader, and a distance cut-off for drawing.

## 2026-11-30 (fine-voxel render layer, thread `grass-foliage`, stacked on PR #18)

Made
- `terrane_core/src/fine.rs` (new, generic): `Voxel`, `mesh` (visible faces in block units, faces against the
  prop's own cells dropped), `coarse` (half detail), `Library` (props with a full and a half mesh), `Prop`,
  `Lod` (near 40, far 90 blocks), `band`, `distance_to_box`. `foliage.rs` now re-exports `Voxel` and `SUB` from here.
- `terrane_props/` (new crate, generic): `PropLayer` (wgpu 24). One vertex buffer for all meshes, one instance
  buffer per chunk grouped by prop, distance bands per chunk, chunks past the far band skipped. `fine.wgsl`
  uses the block shader's Globals layout, face shading and fog, no shadows yet.
- Root `Cargo.toml`: adds `crates/terrane_props` to the workspace. `Cargo.lock` gains the new package entry.
- `docs/engine/FINE_VOXELS.md` (new): layout, draw path, wiring steps, what is missing.
- `terrane_app/src/main.rs`: not touched. The hook waits for the split.

Verified
- `cargo test --release -p terrane_core`: 11 old, 8 foliage, 7 fine (new) tests pass.
- `cargo test --release -p terrane_props`: builds for wgpu 24.0.5 on Linux; the shader test parses and validates
  `fine.wgsl` with naga 24.0.0 (the one wgpu 24 uses). No warnings.
- `cargo fmt --all -- --check` passes. Clippy: no new warnings in the new code.

Not verified
- Nothing drawn. No GPU in the cloud, so the pipeline has not run and no picture of props exists from the layer.
  The renders from `foliagesheet` are from the CPU-side sprites, not from the GPU path.
- Windows and macOS builds of `terrane_app` are unaffected by this (no main.rs change), but CI has not run yet.

Next
1. After the main.rs split: wire `PropLayer` into the app (create, write globals, set chunks from the generator,
   draw after terrain), then the foliage hook in `gen.rs` at level 0.
2. Shadows for props: bind the shadow map as group 1 and reuse `shadow()` from the block shader.
3. Frustum culling if the chunk count makes distance culling too slow.
## 2026-11-30 (capture mode)

Made
- Headless capture mode in `terrane_app`: `TERRANE_CAPTURE=preset:<names>` or a script file draws camera
  poses to PNGs under `captures/` and exits. The window is hidden and no input is sent. New module
  `crates/terrane_app/src/capture.rs`, with small hooks in `main.rs` (a sync request to the world thread,
  a frame read-back, drawing from `about_to_wait` because a hidden window gets no paint events).
- Presets: `spawn`, `ring_water`, `far_view`, `shadow_close` (seed 7).
- `docs/WORKFLOW.md`: a screenshots section and the standing rule that each visual PR adds a preset and
  looks at the images before merging.
- Adds the `png` crate (pure Rust) to `terrane_app`.

Verified
- Release build compiles with no warnings.
- On the PC, `TERRANE_CAPTURE=preset:spawn,ring_water,far_view,shadow_close .\target\release\terrane_app.exe 7`
  wrote four PNGs and exited by itself. The window was hidden; no input was sent.
- Looked at each PNG. The spawn plaza, cairn and sun shadows render; the ring boundaries show as thin dark
  lines across the water in `ring_water` and `far_view`. Those lines are not explained or fixed here.

Not verified
- Not run on macOS. The capture path uses `wgpu` readback, not checked on Metal.
- Presets are seed 7 only.

Next
1. Look into the dark lines at ring boundaries over water (seams thread).

## 2026-11-30 (capture: frame-time readout)

Made
- Capture mode now times 30 frames after each shot and prints average and p95 frame times per preset
  (`frame time <name>: average ... p95 ...`), and appends the same lines to `captures/frame_times.txt`.
  Each timed frame drains the GPU, so the number includes the frame's GPU work. Vsync is off in capture mode.
- The saved picture is taken on frame 3, as before, so readback is not in the timing.

Verified
- `cargo build --release -p terrane_app` passes. The only warning is an existing one in `orvale`.
- On the PC, two headless shots (spawn, forest) printed frame-time lines and exited by themselves.
  Spawn: average 1.13 ms, p95 1.60 ms. Forest view: average 1.04 ms, p95 1.33 ms (30 frames each).

Not verified
- The dense-forest GPU frame time for the leaves work. That needs the leaves presets after PR #51 merges.
- 30 frames is a short sample, and the first frames of a pose may include shadow redraws.
