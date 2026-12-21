# Pitfalls

Things that already went wrong, or nearly did. This file is the always-read core: rules that apply to every change. The
area files hold the rest and are read only when your task is in that area. Add a lesson with `tools/lesson.sh` (see
`docs/workflow/retro.md`); it writes to an area file, never here. A rule moves into this file only when it was broken in two
PRs (retro question 4), and then it replaces the area lines it came from.

| Area | File | Read it when you touch |
| --- | --- | --- |
| PRs, branches, CI, docs | `docs/pitfalls/prs-and-ci.md` | A PR, auto-merge, CI jobs, the drift check, a docs PR |
| Build and run | `docs/pitfalls/build-and-run.md` | Building, running, Linux containers, benches and timings |
| Worldgen, biomes, trees, plants | `docs/pitfalls/worldgen.md` | `terrane_core` generation, landmarks, the spawn plaza ground |
| Chunks, LOD, edits, saves, player | `docs/pitfalls/engine-world-lod-player.md` | `world.rs`, `chunk.rs`, `lod.rs`, `edit.rs`, `region.rs`, `player.rs`, loading threads, the window loop |
| Look, rendering, captures | `docs/pitfalls/look-and-rendering.md` | Shaders, sky, shadows, glass, water, ground blend, capture presets |
| Menus, egui, scripted input | `docs/pitfalls/menus-and-input.md` | egui widgets, Hearthbook and HUD layout, `TERRANE_INPUT` scripts |
| Blocks, items, recipes, drops | `docs/pitfalls/items-and-recipes.md` | The block table, `gameplay/`, `loot.rs`, `recipe.rs`, any new block, item or recipe |

## Always (details in the area files)

- **Lint before every push:** `sh tools/fmt_new.sh` and `cargo clippy -p terrane_core --release --all-targets -- -D warnings`.
  Format only the crates you touched; main may hold an unformatted file (`docs/pitfalls/prs-and-ci.md`).
- **`terrane_core` has zero dependencies and no graphics.** CI fails otherwise.
- **The boundary guard fails `core-tests` on a game name in an engine file, comments included.** Never add to
  `KNOWN_BREAKS`. Run `cargo test -p terrane_core --test boundaries` after any `terrane_*` change.
- **wgpu is pinned to 30, egui 0.38.** Do not bump either in passing.
- **Generation must not depend on load order.** Derive everything from the seed and world position.
- **A speed change that must not change the world needs digests** for seeds 7, 2026, 1 before and after; a world-changing
  toggle must be in the gen cache key (`docs/pitfalls/worldgen.md`).
- **A timing without its machine is not a result.** Give core count, seed, measured or read (`docs/pitfalls/build-and-run.md`).
- **The repo is public.** Never commit @cezoram_ frames, saves, `.env` files, keys or tokens. Check `git status`.
- **Push only to the branch your session names, from a fresh `origin/main`** (`git fetch origin main` first). Never push
  to a merged PR's branch; check `gh api repos/FreezingShock/Orvale/pulls/<n> --jq .merged`.
- **Never put `paths-ignore` on the whole CI workflow;** skip single jobs with `if:` (`docs/pitfalls/prs-and-ci.md`).
- **PC checkout `C:\dev\Orvale` stays on `main`;** work in a worktree. Never build in its `target\`.
