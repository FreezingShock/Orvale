# Pitfalls

Things that already went wrong, or nearly did. Read before starting. Add to it when you hit a new one
(one line on what happened, one on what to do instead). Add it in the section for your area.

Sections (every thread reads **Repo and parallel threads**; the rest by area):

- Build and run
- Code: the engine boundary, generation, recipes, the wgpu pin
- Repo and parallel threads
- Look: rendering, menus, captures
- Worldgen and landmarks (including the trees and the chunk cache)
- Culling and hidden geometry
- Biomes
- Found in the 30 Nov 2026 audit (history; the rules in it still hold)

## Build and run

- **`cargo build -p terrane_app` builds only the library, not the game.** The game exe `terrane_app.exe` is the binary of
  `orvale_game`. Build `-p orvale_game -p orvale_launcher` (what CI and `update_and_run` run) to get it. Captures need it.
- **`terrane_app` needs `libasound2-dev` on Linux with default features (sound, since #231 and the footstep PR).** The
  Linux containers and CI-like checks without ALSA fail in `alsa-sys`. Use `cargo check -p terrane_app --no-default-features`
  (or `cargo test --no-default-features`) there: the game then runs silent with no audio library.
- **A fresh Linux container has an empty apt index.** Run `sudo apt-get update` before `apt-get install libasound2-dev`,
  or apt reports "Unable to locate package".

- **`run.bat` ends in `pause`.** An automated run waits forever. Set `TERRANE_NOPAUSE=1` first
  (`set TERRANE_NOPAUSE=1 && run.bat` in cmd, `$env:TERRANE_NOPAUSE=1; .\run.bat` in PowerShell).
- **`run.bat` used `>/dev/null`**, which cmd treats as a real path and wrote a stray `C:\dev\null` file.
  Fixed to `>nul`. Batch files use `nul`, never `/dev/null`.
- **The app is a window that keeps running.** To check it yourself, start it in the background, wait,
  screenshot, then close it. Do not block a turn on it.
- **`build_log.txt` is overwritten each run** and is not committed. Read it right after a failed build.
- **The world generator is slow unoptimized.** `terrane_core` is built at opt-level 3 even in dev. Use
  `--release` for tests and runs anyway.
- **CI cannot see the screen.** Green CI means it compiles and `terrane_core` tests pass, nothing more.
  Say "not seen running" unless someone actually looked.
- **The launcher has no console on Windows.** Its errors do not print. It shows them in its own window, and
  the build's output is in `build_log.txt`. Run `update_and_run.bat` from a terminal to see the messages.
- **Linux test container needs two packages to see a window**: `libxkbcommon-x11-0` (or the launcher panics on
  start) and `mesa-vulkan-drivers` (or the game fails at surface creation). Run under `xvfb-run` and take the
  shot with `import -window root`. Software Vulkan is not the PC's GPU, so judge looks only roughly.
- **A Linux container needs ALSA headers for `terrane_app` tests.** `cargo test -p terrane_app` fails in `alsa-sys`
  without `libasound2-dev`, `pkg-config` and `libudev-dev`. Install them with `apt-get`, after `apt-get update`.
- **`Cargo.lock` lists wgpu 30 next to wgpu 24.** Optional dependencies get locked even when nothing builds them.
  Check what is built with `cargo tree -p terrane_app -i wgpu` (must show 24.0.5 only), not with the lock.
- **A timing without its machine is not a result.** Every number needs the core count, the seed and whether it
  was measured or read. The 4-core Linux box scales to 4 threads and nothing more: the cap of 16 mesh threads
  and the 22-thread numbers are waiting for the PC's `parbench` run. Say which is which.
- **`par_map` starts threads for every call (`std::thread::scope`).** A spawn costs about 33 microseconds a thread on the
  Linux VM, so a decode split over 22 threads in each batch loses its gain to spawns (2026-12-04 loading thread,
  `memory/sessions/2026-12-04-loading-thread-scaling.md`). Measure with `parbench` before moving small work onto threads.
- **The 4-core cloud box cannot measure thread counts above 4.** Its `parbench` rows at 8 to 22 threads show
  oversubscription only. The 8 to 24 thread numbers come from Nathan's PC and Mac.
- **A speed change that must not change the world needs a digest.** #162 (chunk decode, water faces, noise) was
  checked by an FNV digest over every chunk's blocks and mesh quads, on seeds 7, 2026 and 1. Do the same for any
  generation or meshing change, or it is not known to be bit-identical.
- **Lantern light and occlusion were judged on a software renderer.** The lantern pools and the AO creases look
  right in lavapipe captures; the PC GPU is the real check. Lanterns through walls have no occlusion yet.

## Code

- **The engine still names the game in 27 files (checked 4 Dec 2026).** `terrane_app` depends on `orvale` (see its
  `Cargo.toml`), and the files in `KNOWN_BREAKS` (`crates/terrane_core/tests/boundaries.rs`) name the game. The spawn
  village (S1) and the plant rules (S3) have moved to the game. The rest moves in the stages of
  `memory/decisions/2026-12-04-engine-game-split.md`. Do not add a file to the list: the guard fails the PR. Make the file
  generic instead. The live list is `KNOWN_BREAKS`, not this count.
- **Plants and props come from the seed and the column, never from neighbours.** `placement.rs` decides each plant
  from its seed and column only, and the tests check the result does not change with load order. A plant pass
  that reads the next chunk breaks that. The edge cleanup for clumped grass was left out for this reason.
- **Check fmt and clippy on the PR's own branch.** Run `cargo fmt --all -- --check` and the clippy command in this
  file on that branch before merging. A green run from an older commit says nothing about the new one.

- **A recipe is only real if its ingredients drop in play (4 Dec 2026).** The oak axe, cloak and charm needed sap and gem
  dust, and nothing in the world gave either, so the Pack could not craft them without the demo bag. Before adding a
  recipe, check each ingredient has a source in `loot.rs` (or a press), and check it in a real run.

- **wgpu is pinned to 24 on purpose.** The renderer was written against the 24 API without a compiler.
  Do not bump it in passing; it is its own task. Its history is in the frozen `memory/DECISIONS.md`, and the pin is in `Cargo.toml` (`wgpu = "24.0"`).
- **`terrane_core` must have zero dependencies.** CI fails if one is added. Put anything needing a crate
  in `terrane_app` or a new crate.
- **Generation must not depend on load order.** Never read a neighbouring chunk while generating; derive
  everything from the seed and world position. Landmark shapes are functions for the same reason.
- **Water is stored as an ordinary block.** The renderer must draw it in its own translucent pass.
- **rustfmt is clean on main; keep it that way.** Run `cargo fmt --all` before every PR. Do not mix a
  whole-repo reformat into a feature PR; do it as its own PR.
- **Clippy on `terrane_core` was clean on 3 Dec 2026, and two warnings in `anim.rs` were reported on 4 Dec** (from the animation work, not yet fixed; check before you claim zero). The old count of 23 is gone. Keep it at zero;
  check with `cargo clippy --release -p terrane_core --all-targets`. Lint fixes still belong in a small PR of their own.

- **A tiny move at a large coordinate can vanish from the sweep (4 Dec 2026).** A remainder sub-step of about 1e-8 s
  at y = 10 rounds `feet - d` back to 10, so the cell range came out empty: a body resting on the floor read as airborne
  and showed its falling pose. `sweep` now clamps the range so it always checks the cell it touches. Test
  `standing_still_stays_grounded_over_any_frame_length`.
- **Chunks are 32 blocks (`CS`), not 16.** A test that places a chunk by hand must use `CS` for its row sizes. Check
  `terrane_core/src/lib.rs` before writing the offsets.
- **Easing the camera's height lags a fall and snaps past its cutoff.** The ease trails a fall by speed / 18 blocks,
  which passes the 3-block snap cutoff at about 54 blocks per second, so the camera jolted every frame. The height ease is
  for steps on the ground only (`Player::eases_height`).

## Repo and parallel threads

- **The repo is public.** Never commit the @cezoram_ frames, contact sheets, saves, `.env` files, keys or
  tokens. `.gitignore` covers the known ones; check `git status` before every commit.
- **Two threads editing the same file collide.** Each thread owns the files of its part. If you must
  touch a shared file (`app/mod.rs`, `render/mod.rs`, `worker.rs`, `lib.rs`, `block.rs`, `Cargo.toml`), keep the change small and say so
  in the PR.
- **Branches are deleted after merge.** Start every task from a fresh `origin/main` (`git fetch origin main`), never from
  an old branch.
- **The boundary guard fails `core-tests` on a new game name in an engine file.** `boundaries.rs` lists the engine files
  that still name the game. A new `use orvale::...`, or the word "Orvale" in a new engine file, fails the PR. Rename it
  generically or move the code to the game crate. Adding a line to the list needs a decision file first.
- **A fix pushed after its PR has merged lands nowhere.** The branch is already in `main`. Open a follow-up PR from a
  fresh `origin/main` (`docs/WORKFLOW.md`, section 5).
- **Parallel PRs collide in `lib.rs`, `main.rs` and `mod.rs` lists.** Two threads each add a `mod` or `pub use` line in
  the same place. Rebase on `origin/main`, keep both lines, rebuild, then push. Do not resolve it by taking one side.
- **A cloud session's branch delete can be refused by the proxy.** GitHub already deletes head branches on merge. Do not
  retry the delete, and say so in the hand-back if it matters.
- **`update_and_run.bat` runs `git switch main` in the folder it is in.** Run it only in `C:\dev\Orvale`, never in a
  worktree, or the worktree leaves its branch. It skips the build only when its build stamp equals `HEAD` and the launcher
  exe exists. `update_and_run.sh` has no stamp and always builds.
- **`main` is protected.** Direct pushes and force pushes are refused. Use a PR with auto-merge.
- **Two green PRs can still break `main` together.** #283 and #286 each passed CI on their own branch and then broke
  `main` once both merged (fixed in #288). Merge queue is not available on this user-owned repo. The fix is "Require
  branches to be up to date" plus `update-open-prs.yml`. Do not merge a PR that is behind `main` by hand, and do not
  turn the rule off to get a PR through. See `docs/WORKFLOW.md`, section 9.
- **Open the PR ready, with auto-merge on, in the same step.** A draft left until it turns green sits there, and
  GitHub refuses auto-merge once a PR is already clean. Nathan then has to press merge by hand. Open it ready,
  turn on `gh pr merge --auto --squash` at once, and let the required checks decide.
- **Cloud sessions cannot use GitHub's GraphQL API.** `gh pr create`, `gh pr merge` and `gh pr view` fail there
  with a 403 that names the REST routes. Use `gh api repos/FreezingShock/Orvale/pulls ...` and the `ccr` routes
  for auto-merge (see `docs/WORKFLOW.md`).
- **Check a PR number before you call it merged or open.** On 4 Dec 2026 a coordinator note listed #163 as merged
  while it was still open, and the docs were then written against that. #163 merged later that day. Run
  `gh api repos/FreezingShock/Orvale/pulls/<n>` (or read `git log origin/main`) before you describe a PR.
- **The PC checkout stays on `main`.** `C:\dev\Orvale` is the capture station's checkout. A thread that switches
  its branch breaks the capture runs. Work in a worktree, for example `C:\dev\orvale-<slug>`.
- **Never put `paths-ignore` on the whole CI workflow.** A skipped workflow reports no check, so the
  required checks sit at "waiting" and auto-merge never fires. Skip single jobs with `if:` instead
  (see `changes` in `ci.yml`).

## Look

- **egui fades an Area in over its first frames.** A capture taken straight after a panel opens shows it faded (the Pack looked faded on the PC). Set `.fade_in(false)` on a panel that opens and closes with a key, as the Pack and the crafting window do.
- **Glass draws after the world, and egui draws after glass.** A figure inside a clear glass cutout is blurred if it is drawn in the world. Draw it with `Frame::preview_figure` (a pass after the glass) so it stays sharp.

- **A panel drawn into a reserved paint slot can vanish.** The title screen's button panel (`look::panel_frame`,
  which sets a slot after its content) never appeared in the capture, while the pause panel in an `Area` did. Use
  `look::panel_box` (a known size, shapes painted first) for a panel whose size you can compute, and keep the slot
  version for panels whose size is only known after their content.

- **Sky, light and fog live once, in `atmosphere.wgsl`.** `with_atmosphere!` puts it in front of `shader.wgsl`, `water.wgsl` and the actor shader. Do not add a `Globals` struct or a `sky()` to those files again. `shadow()` still exists twice (shader.wgsl and water.wgsl).
- **`g.sun` is the light, not the sun.** By night it points at the moon, and it never drops below 0.14. The true sun is `g.sky_sun`.

- **GPU-only bugs need the PC.** The LOD crossfade (#142) passed every headless capture, then broke the plaza views
  on the PC's GPU only. It was reverted in #145. Its re-land (open draft #148) must be checked on the PC before merge.
- **Headless captures are not the PC's look.** Software Vulkan (lavapipe) draws the right shapes, but the
  brightness, the transparency and the timing can differ. Say "seen on lavapipe" in the PR, not "seen running".
- **Glass renders, but nothing places it yet.** The glass pass (#149) draws the village's dark-house windows and
  build slot 2. A glass view with nothing in it looks like a broken renderer. Check the preset has glass first.
- **Capture poses move the world.** A pose moves the camera and streams chunks, so a frame log taken right after a
  pose includes loading. Use `TERRANE_FRAME_LOG_SETTLED=1`, which waits for a quiet window. For a timing run, add
  `TERRANE_CAPTURE_HOLD=<seconds>` (#163): it holds each pose without a resync, so the settle gate can fire.
- **Each capture pose starts from the default game mode (#143).** Before that, one preset's mode change leaked into
  the next shot.
- **The title camera is not the player's eye (#159).** It stands above the plaza cairn and turns slowly in place. A
  capture pins the yaw with `TERRANE_TITLE_YAW` (degrees) so two runs match.
- **Shade is blue-purple, never black.** Fog fades into the sky's own color, not grey.
- **No textures, ever.** Variation comes from per-block color jitter and lighting.
- **A hard shadow edge on the spawn centre line is not a shader fault.** The house east of the plaza throws its eave shadow onto x = 0 at the low sun angle. Check which casters cover the spot (disable shadow, then drop a chunk's quads) before changing `shadow()`. See `memory/sessions/archive/2026-12-03-plaza-seam.md`.
- **UI mockups said FARCAIRN** until the Orvale look rename (30 Nov 2026). Retitled; check any new mockup for the old name.

- **Per-voxel brightness jitter stops greedy merging.** `Canvas::done` gives most voxels their own brightness, so
  neighbouring faces rarely share a colour and `mesh_greedy` saves only about 7% on sprites. If merging matters more
  than the jitter, change the jitter (per face or per region) rather than expecting the mesher to fix it.

- **Compare captures against a baseline built from the same commit.** On 4 Dec an older binary made a pale ribbon
  across the meadow and a dither over the water and far hill look new. Both were already on main (b5250f9, and
  the same frames from #237). Build the baseline from the same commit, then judge. The rendering thread owns the
  ribbon and the dither. Both were seen only on llvmpipe under Xvfb, so check the PC before calling either a bug.

## Worldgen and landmarks

- **The spawn ground is forced to at least SEA + 6.** On coastal seeds the land around sits 10 to 19 blocks lower,
  so the plaza stands on a plateau with a cliff edge (seeds 2, 8, 21, 29 in a scan). Blend the land over a long ramp
  (`Kind::blend_outer`) and scan seeds (1 to 40) for the step at 55 blocks before changing a blend.
- **Landmark props do not reach far levels.** Leaves placed by a landmark are missing from levels 1 and up, which fails
  `far_levels_draw_the_near_canopy`. Keep canopies out of landmark props until far levels draw them.
- **Coarse levels never sample a layer that sits at an odd height.** Landmark blocks are sampled at each level's
  cell centres, so the spawn plaza's ground layer (`dy` 0) was missing at levels 2 and up, and the column top showed
  through (sand or dirt). Set the paving on the column (`terrain::column_with`, via `village::surface`) instead.
  Check with a probe at each level before changing a landmark's ground.
- **A square cut into a ramp reads as a pit.** The paving stopped at a square of 48 blocks, but the ground only
  flattens out to 40 blocks, so the corners sat on the blend ramp and the plaza looked sunk with dirt rims (seeds 2
  and 2026 had 922 and 271 columns off the plaza height inside the square). Make the flat area and the paving use the
  same circle (`Kind::blend_flat`, `terrain::village_top`).
- **One sample per coarse cell loses anything thinner than the cell.** A one-block wall or roof misses the sample
  point at levels 1 to 3. Give a coarse cell the topmost landmark block found in its cube (`gen::landmark_cell`).


- **Trunks showed through canopies at levels 1 and 2.** Trees wrote wood first and kept the first block in each coarse
  cell, so a trunk held its cell and the leaves beside it were lost. Leaves now take a coarse cell over wood
  (`plant_trees`, the `over` layer). After a tree change, check `treesheet` at level 1 for dark trunk spots in the canopy.
- **Full trees at far levels cost about 6x the generation time.** Each far chunk planted every tree at full size. Far
  levels now draw one leaf stack per forest column (`far_carpet`). Measure with `bench` before adding any per-tree work
  that runs in every chunk.
- **Tree candidates must stay within `MAX_REACH` of the chunk.** A canopy wider than the planting margin is cut at the
  chunk edge. Keep species within `tree::MAX_REACH` and check with the species test.
- **Changing generation code also clears the chunk cache.** `gencache::SOURCES` hashes the files that decide the blocks of
  a chunk, so a new module that `gen.rs` reaches must be added there. `tests/gencache.rs` fails if one is missing. Colour
  edits in `block.rs` also clear it (colours share the file); a cold load then costs about 2.5x a warm one for that run.

- **A per-thread cache of noise corners is not faster (4 Dec 2026).** A direct-mapped cache of the four lattice values per
  cell hit 95% of the time on a column set and was still no faster: the thread-local lookup costs about what the four hashes
  do. Each `value` call is bound by 64-bit multiplies, not by memory. For a real gain, compute the corners once per column
  set and pass them down, rather than looking them up per call (`memory/sessions/2026-12-04-speed-terrain-noise.md`).

## Found in the 30 Nov 2026 audit

- **A stale `origin/main` hides merged work.** The audit read docs that were 36 commits behind the remote.
  Run `git fetch origin main` before you read `docs/` or the code, and check `git log origin/main -1`.
- **The view is 14 by 6 by 14 chunks, not 13 by 5 by 13.** `lod::select` uses inclusive loops, so each level
  draws one chunk more on the + side and one more up. Comments that say 13 by 13 are wrong. Fix the loop or the
  comment on purpose (`docs/AUDIT_2026-11.md` finding 4). Do not "fix" one side only.
- **Edits show at coarse levels only on the corner voxels.** A coarse cell stands for the finest block at its corner,
  the point the generator samples, so an edit off that corner shows at level 0 only. Coarse chunks read the saves
  when they load (`World::apply_coarse_edits`); a coarse chunk already on screen is not re-cut when an edit lands
  in it. Check in the game that a broken block far away stays broken, and that a placed corner block shows.

## Culling and hidden geometry

- **There are no caves, so cave (connectivity) culling hides nothing.** The generator makes a heightfield: stone under
  the ground, air above, plus trees and landmarks. Measured on seed 7 at four cameras, a flood-fill walk through air
  kept 100.0% of quads. Underground stone already meshes to zero quads. What hides geometry is the view: use the
  frustum (`terrane_app/src/cull.rs`). Revisit cave culling only after the generator makes enclosed air.

- **`xvfb-run` can drop the app's stderr when called directly.** Wrap it: `xvfb-run -a sh -c "app 7 2>file"`. Otherwise `TERRANE_GPU_TIME` prints nothing, and the run looks silent rather than broken.

## Biomes

- **A new biome must be added in four places, or main breaks.** `terrain.rs` (enum, `grass_for`, top block, tree
  density, colour ramp), `tree.rs`, `foliage.rs`, and `gencache.rs` (`BIOMES` and the exhaustive
  `biome_table_lists_every_biome` test). PR 82 merged green on a branch cut before the cache's biome table existed,
  so main broke after the merge (fixed in PR 85). Rebase on current main and run `cargo test --release -p terrane_core`
  before merging a biome PR.
- **A high-ground rule must not override the moisture rule.** Highland was "above 70", which turned forested hills
  into bare grey stone (about 10% of seed 7). It now needs dry ground too. Check a rule's share with `worldmap`
  before merging.
