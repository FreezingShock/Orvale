# Docs reorganised: one home per fact, complete indexes, self-checks (21 Dec 2026)

## Made
- `docs/INDEX.md`: table of where each kind of fact lives. `docs/AREAS.md`: rows for buildings, Garden, farming,
  creatures, villagers, progression, water and weather, sound and music.
- Every `docs/` folder now has an index listing all its files (new: world, workflow, releases, research).
- `tools/check_drift.sh`: three new checks (unlisted doc, committed junk, start and pitfall file size budgets).
- `tools/module_map.sh`: code map generated from file headers.
- `docs/workflow/retro.md`: how the loop keeps itself healthy.
- Removed six generated map files, one save file and one `.pyc` that #1722 committed by mistake; `.gitignore` covers them.
- Fixed stale lines in `README.md`, `memory/README.md`, `APP_STRUCTURE.md`, `MODULE_MAP.md`, `RENDERING_ROADMAP.md`.

## Verified (and how)
- `sh tools/check_drift.sh --strict` passes; with a test file, a test `.ppm` and a padded `WORKFLOW.md` it failed on each.
- A padded pitfall file failed the budget check.
- `cargo test --release -p terrane_core --test boundaries` passes. No Rust changed.

## Not verified
- The new checks on macOS and Git Bash (plain sh, run on Linux and in CI only).
- Design docs were indexed, not re-read against the code.

## Next
- `docs/STABILITY_LEDGER.md` (5 Dec) and `docs/game/PRIORITIES.md` (10 Dec) are behind the current direction.
- `docs/kb/` subsystem files were last checked on 5 Dec.
