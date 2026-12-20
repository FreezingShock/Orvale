# Start here

Every thread reads four things, in this order, and nothing else until it knows its area:

1. `CLAUDE.md`: rules, fixed points, how changes land.
2. This file, then your area's row in `docs/AREAS.md` (grep the row, do not read the table): the files to read, decision
   keywords and what to run before merge.
3. `PITFALLS.md`: the always-read core. Its table says which `docs/pitfalls/` file to read too.
4. `docs/WORKFLOW.md`: the steps; full PR and merge detail in `docs/workflow/pr-steps.md`.

Everything else is read on demand. How the code works: `docs/kb/` (listed in `docs/kb/INDEX.md`, one file per subsystem) and
the module map `docs/kb/MODULE_MAP.md`. Cheap reading and running (grep first, quiet builds): `docs/workflow/read-cheaply.md`.
The code wins over any doc: if a path has moved, fix the doc in your PR.

## Before you write new code, and after a merge

- Reuse before you write a painter or helper: `docs/kb/PATTERNS.md`.
- After a merge, five questions, one line per lesson: `docs/workflow/retro.md`, `tools/lesson.sh`.
- Drift (stale paths, a second tooltip painter, the old name, a decision with no Status): `sh tools/check_drift.sh`. CI runs it in `core-tests`.
- Lane table (who owns which folders): `docs/workflow/lanes.md`.

## Decisions and sessions

```sh
tools/memory_index.sh decisions <keyword>   # decision files whose name, status, title or text match
tools/memory_index.sh sessions <keyword>    # session logs, newest first, archive included
```

Read the matching files, never the whole folder. PowerShell: `Select-String -Path memory\decisions\*.md -Pattern <keyword> -List`.

## Reference and history

- `docs/world/`: world-building rulebooks (PLACEMENT, DETAIL, TERRAIN, BUILDING). Read the one for your area before terrain, placement or detail work. **Any building, house, barn or structure: read `docs/world/BUILDING.md` first** (block states, roof undersides, mistakes list).
- `docs/REFERENCE.md`: every `TERRANE_*` variable, capture preset, bench tool and constant.
- `memory/archive/DECISIONS.md`, `memory/archive/SESSION_LOG.md`: frozen history. Read, never append.
- `docs/audits/README.md`: audits record what was found on their date, not the current state.
- Engine-game split: `memory/decisions/2026/2026-12-04-engine-game-split.md`; files that still name the game: `KNOWN_BREAKS` in `crates/terrane_core/tests/boundaries.rs`.
