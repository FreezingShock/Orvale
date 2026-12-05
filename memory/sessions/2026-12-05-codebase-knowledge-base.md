# Codebase knowledge base for threads (5 Dec 2026)

## Made

- `docs/kb/INDEX.md`: the map. Read-first order, rules for the files, a table from each area to its file, a one-screen
  crate map, and the facts every thread uses.
- 24 subsystem files, each with the same sections (Purpose, Key files and entry points, Data flow, Invariants and gotchas,
  Performance mechanisms and toggles, How to test, Related decisions):
  - `docs/kb/engine/` (7): world and chunks, worldgen, ids and blocks, saves, determinism and gencache, player and camera
    and picking, clock, toasts, chat and commands.
  - `docs/kb/rendering/` (5): pipeline, meshing and pool, LOD and culling, props and grass and leaves, capture and profiling.
  - `docs/kb/app/` (4): window loop and threads, menus and glass, HUD and Pack and readout, Hearthbook.
  - `docs/kb/game/` (6): items and recipes and loot, breaking and modes and mining, stats and buttons, player save and
    settings, spawn landmark and seasons and sea props, character and sound.
  - `docs/kb/tooling/` (2): launcher, and CI and tools and every `TERRANE_*` variable.
- `docs/INDEX.md` and `CLAUDE.md`: one added line each, pointing to `docs/kb/INDEX.md` for how the code works.

## Verified (and how)

- Every path cited in the KB was checked against `origin/main` at `c75a0b9` by reading the module headers, grepping
  definitions (`grep -n "pub fn\|pub struct\|const"`), and reading the key functions. The KB says which lines are inferred.
- The `TERRANE_*` table was built from `grep -rhoE 'TERRANE_[A-Z_0-9]+'` over the repo, then each variable's reader was
  found with grep. `TERRANE_CAPTURE_VSYNC` and the `TERRANE_MORPH_*` / `TERRANE_INTRO_AT` / `TERRANE_TITLE_YAW` units
  are marked as not confirmed.
- CI job names and commands were read from `.github/workflows/ci.yml` and `update-open-prs.yml`.
- Decision titles and statuses were read from `tools/memory_index.sh decisions`.
- Engine files were grepped for game names (`orvale`, `village`, `dwarf`, `hearthbook`, `cairn`, `plaza`): the remaining
  hits are file-path pointers into the game crate, or the capture preset list, which is noted as game content.
- No code was built or run. This PR changes docs only, so it has no compile or test result to report.

## Not verified

- Many "inferred" notes remain, marked in the files: the `atmosphere.wgsl` role, whether some hub and HUD caches exist,
  where a few tests live, and the exact `TERRANE_CAPTURE_VSYNC` behaviour.
- The stat model conflict is recorded in `game/stats-and-buttons.md`: the press model (8 families) and the button line
  (6 skills) disagree, and `gameplay/mod.rs` refers to `docs/game/STAT_GEAR_LOOP.md`, which is not in the repo.
- The KB has no separate page for the Orvale look or the brand assets. Those stay in `docs/game/`.

## Next

- Keep the KB in step: the PR that changes a subsystem updates its file. Start with the files marked inferred.
- Resolve the stat-model mismatch (press model versus button line) before the next tier or stat change. Then fix
  `game/stats-and-buttons.md` and the `gameplay/mod.rs` reference.
- Consider splitting this KB into smaller PRs later if it needs review, per the coordinator's note. It landed as one PR
  because the thread's branch is one branch.
