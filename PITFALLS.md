# Pitfalls

Things that already went wrong, or nearly did. This file is the always-read core: rules that apply to every change. The
area files hold the rest and are read only when your task is in that area. Add a lesson with `tools/lesson.sh` (see
`docs/workflow/retro.md`); it writes to an area file, never here. A rule moves into this file only when it was broken in two
PRs (retro question 4), and then it replaces the area lines it came from.

| Area | File | Read it when you touch |
| --- | --- | --- |
| PRs, branches, CI, docs | `docs/pitfalls/prs-and-ci.md` | Opening or fixing a PR, auto-merge, the assigned branch, CI jobs, the drift check, a docs PR |
| Build and run | `docs/pitfalls/build-and-run.md` | Building, running the game or the launcher, Linux containers, benches and timings |
| Worldgen, biomes, landmarks, trees, plants | `docs/pitfalls/worldgen.md` | `terrane_core` generation, `terrain.rs`, `tree.rs`, `foliage.rs`, `gencache.rs`, landmarks, the spawn plaza ground |
| Chunks, LOD, edits, saves, player, window | `docs/pitfalls/engine-world-lod-player.md` | `world.rs`, `chunk.rs`, `lod.rs`, `edit.rs`, `region.rs`, `player.rs`, `cull.rs`, loading threads, the window loop |
| Look, rendering, captures | `docs/pitfalls/look-and-rendering.md` | Shaders, sky, shadows, glass, water, ground blend, menu looks, capture presets |
| Menus, egui, scripted input | `docs/pitfalls/menus-and-input.md` | egui widgets and clicks, Hearthbook and HUD layout, `TERRANE_INPUT` scripts |
| Blocks, items, recipes, drops | `docs/pitfalls/items-and-recipes.md` | The block table, `gameplay/`, `loot.rs`, `recipe.rs`, any new block, item or recipe |

## Code

- **Run the lint job's checks before every push.** CI's lint job runs `cargo fmt --all -- --check` and
  `cargo clippy -p terrane_core --release --all-targets`. Eight PRs went red on rustfmt alone, and #726 on a clippy
  `approx_constant`. Format only the crates you touched, then `git diff --stat`: main sometimes holds an unformatted file,
  and `cargo fmt --all` drags it into your PR. Reformat main in its own PR.
- **`terrane_core` must have zero dependencies and no graphics.** CI fails if one is added. Put anything needing a crate
  in `terrane_app` or a new crate.
- **The boundary guard fails `core-tests` on a game name in an engine file.** That includes a comment (#740 wrote a game
  word in `hud/hide.rs`). The live list of engine files that still name the game is `KNOWN_BREAKS` in
  `crates/terrane_core/tests/boundaries.rs`; never add to it. Run `cargo test -p terrane_core --test boundaries` before you
  push a change to any `terrane_*` file.
- **wgpu is pinned to 30, with egui 0.38** (#785, 9 Dec). Do not bump either in passing. Check with
  `cargo tree -p terrane_app -i wgpu`.
- **Generation must not depend on load order.** Never read a neighbouring chunk while generating; derive everything from
  the seed and world position.
- **A speed change that must not change the world needs a digest.** Compare digests for seeds 7, 2026 and 1 before and
  after (`docs/kb/engine/determinism-and-gencache.md`). Without them it is not known to be bit-identical.
- **A timing without its machine is not a result.** Write the core count, the seed and whether it was measured or read
  next to every number. The 4-core cloud box says nothing about thread counts above 4; use callgrind instruction counts
  there, and the PC for anything timed or visual.
- **Linux builds do not compile platform-gated code.** An import used only under `cfg(target_os = "macos")` looked unused on
  Linux; removing it broke `app-macos` (#734). Grep for `cfg(` blocks before you delete an item.

## Repo and parallel threads

- **The repo is public.** Never commit the @cezoram_ frames, contact sheets, saves, `.env` files, keys or tokens. Check
  `git status` before every commit.
- **Push only to the branch your session names.** Five threads pushed to a branch named after their task; the proxy refuses
  branch deletes, so each stray branch stays until Nathan removes it. Name the local branch after the assigned one.
- **Start from a fresh `origin/main`, never from an old or merged branch.** Run `git fetch origin main` before you read the
  docs or the code. A merged PR's branch is gone; a push to it after the merge lands in no PR. Check
  `gh api repos/FreezingShock/Orvale/pulls/<n> --jq .merged` before pushing more work to a ready auto-merge PR.
- **Two threads editing the same file collide.** Each thread owns its lane's files (`docs/workflow/lanes.md`). A change to
  a shared file (`app/mod.rs`, `render/mod.rs`, `worker.rs`, `lib.rs`, `block.rs`, `Cargo.toml`) stays small and the PR says
  so. When two PRs both add `mod` or `pub use` lines, keep both sides.
- **Open the PR ready, with squash auto-merge on, in the same step.** Cloud sessions use the REST routes in
  `docs/WORKFLOW.md`, section 4 (GraphQL is refused). `main` is protected: never push or force-push it.
- **Two green PRs can still break `main` together** (#283 and #286). The up-to-date rule is off (9 Dec), so `main`'s own CI
  is the guard: when it goes red, fix it with a follow-up PR from a fresh `origin/main`.
- **Check a PR number on GitHub before you call it merged or open.** Notes have been wrong (#163, 4 Dec).
- **The PC checkout `C:\dev\Orvale` stays on `main`.** It is the capture station. Work in a worktree, for example
  `C:\dev\orvale-<slug>`. `scripts/update_and_run.bat` runs `git switch main` in its own folder, so never run it in a worktree.
- **Never put `paths-ignore` on the whole CI workflow.** A skipped workflow reports no check, so auto-merge waits forever.
  Skip single jobs with `if:` (see `changes` in `ci.yml`).
