# Pitfalls

Things that already went wrong, or nearly did. Read before starting. Add to it when you hit a new one
(one line on what happened, one on what to do instead).

## Build and run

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
- **`Cargo.lock` lists wgpu 30 next to wgpu 24.** Optional dependencies get locked even when nothing builds them.
  Check what is built with `cargo tree -p terrane_app -i wgpu` (must show 24.0.5 only), not with the lock.

## Code

- **wgpu is pinned to 24 on purpose.** The renderer was written against the 24 API without a compiler.
  Do not bump it in passing; it is its own task, tracked in `memory/DECISIONS.md`.
- **`terrane_core` must have zero dependencies.** CI fails if one is added. Put anything needing a crate
  in `terrane_app` or a new crate.
- **Generation must not depend on load order.** Never read a neighbouring chunk while generating; derive
  everything from the seed and world position. Landmark shapes are functions for the same reason.
- **Water is stored as an ordinary block.** The renderer must draw it in its own translucent pass.
- **rustfmt is clean on main; keep it that way.** Run `cargo fmt --all` before every PR. Do not mix a
  whole-repo reformat into a feature PR; do it as its own PR.
- **Clippy on `terrane_core` is clean (0 warnings, 3 Dec 2026).** The old count of 23 is gone. Keep it at zero;
  check with `cargo clippy --release -p terrane_core --all-targets`. Lint fixes still belong in a small PR of their own.

## Repo and parallel threads

- **The repo is public.** Never commit the @cezoram_ frames, contact sheets, saves, `.env` files, keys or
  tokens. `.gitignore` covers the known ones; check `git status` before every commit.
- **Two threads editing the same file collide.** Each thread owns the files of its part. If you must
  touch a shared file (`app/mod.rs`, `render/mod.rs`, `worker.rs`, `lib.rs`, `block.rs`, `Cargo.toml`), keep the change small and say so
  in the PR.
- **Branches are deleted after merge.** Start every task from a fresh `main`
  (`git switch main && git pull`), never from an old branch.
- **`main` is protected.** Direct pushes and force pushes are refused. Use a PR with auto-merge.
- **Never put `paths-ignore` on the whole CI workflow.** A skipped workflow reports no check, so the
  required checks sit at "waiting" and auto-merge never fires. Skip single jobs with `if:` instead
  (see `changes` in `ci.yml`).

- **Trunks showed through canopies at levels 1 and 2.** Trees wrote wood first and kept the first block in each coarse cell, so a trunk held its cell and the leaves beside it were lost. Leaves now take a coarse cell over wood (`plant_trees`, the `over` layer). After a tree change, check `treesheet` at level 1 for dark trunk spots in the canopy.
- **Full trees at far levels cost about 6x the generation time.** Each far chunk planted every tree at
  full size. Far levels now draw one leaf stack per forest column (`far_carpet`). Measure with `bench`
  before adding any per-tree work that runs in every chunk.
- **Tree candidates must stay within `MAX_REACH` of the chunk.** A canopy wider than the planting margin is
  cut at the chunk edge. Keep species within `tree::MAX_REACH` and check with the species test.

- **Changing generation code now also clears the chunk cache.** `gencache::SOURCES` hashes the files that decide
  the blocks of a chunk, so a new module that `gen.rs` reaches must be added there. `tests/gencache.rs` fails if one
  is missing. Colour edits in `block.rs` also clear it (colours share the file); a cold load then costs about 2.5x
  a warm one for that run.

## Look

- **A panel drawn into a reserved paint slot can vanish.** The title screen's button panel (`look::panel_frame`,
  which sets a slot after its content) never appeared in the capture, while the pause panel in an `Area` did. Use
  `look::panel_box` (a known size, shapes painted first) for a panel whose size you can compute, and keep the slot
  version for panels whose size is only known after their content.

- **Sky, fog and shadow code exists twice.** `shader.wgsl` and `water.wgsl` each have a copy of `sky`, the fog and `shadow`, because WGSL has no include. Change both or the water will not match the world.

- **Shade is blue-purple, never black.** Fog fades into the sky's own color, not grey.
- **No textures, ever.** Variation comes from per-block color jitter and lighting.
- **A hard shadow edge on the spawn centre line is not a shader fault.** The house east of the plaza throws its eave shadow onto x = 0 at the low sun angle. Check which casters cover the spot (disable shadow, then drop a chunk's quads) before changing `shadow()`. See `memory/sessions/2026-12-03-plaza-seam.md`.
- **UI mockups said FARCAIRN** until the Orvale look rename (30 Nov 2026). Retitled; check any new mockup for the old name.

- **Per-voxel brightness jitter stops greedy merging.** `Canvas::done` gives most voxels their own brightness, so
  neighbouring faces rarely share a colour and `mesh_greedy` saves only about 7% on sprites. If merging matters more
  than the jitter, change the jitter (per face or per region) rather than expecting the mesher to fix it.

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


## Found in the 30 Nov 2026 audit

- **A stale `origin/main` hides merged work.** The audit read docs that were 36 commits behind the remote.
  Run `git fetch origin main` before you read `docs/` or the code, and check `git log origin/main -1`.
- **The view is 14 by 6 by 14 chunks, not 13 by 5 by 13.** `lod::select` uses inclusive loops, so each level
  draws one chunk more on the + side and one more up. Comments that say 13 by 13 are wrong. Fix the loop or the
  comment on purpose (`docs/AUDIT_2026-11.md` finding 4). Do not "fix" one side only.
- **Edits may not show past the finest ring (from code reading, not yet seen in the game).** Levels 1 and up never
  read the save files, so a dug hole may revert once you walk out of the six-chunk ring. Check it in the game before
  fixing; the fix belongs to the saves thread, not the renderer.

- **An egui area fades in on its first frames, so a capture of it can come out at half brightness.** The Hearthbook's
  pages and the stone hub looked dimmed in some runs and not others. Cause: `Area` fades up from clear when first shown.
  Set `.fade_in(false)` on menu areas (`menu/hub.rs` `area`). Before calling a look wrong, check its title brightness in
  the capture; a page that is the first of its kind in a run is the one to suspect.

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
