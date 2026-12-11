# Full audit: baseline and start cost (11 Dec 2026)

## Made
- Phase 0 (#1009): `docs/audits/BASELINE_2026-12-11.md`, the before-state for the audit.
- Phase 5a: `PITFALLS.md` cut from 35,837 to about 5,700 bytes. The 80 retro lessons moved to area files, repeats merged
  (seven rustfmt lessons became one core rule; four stray-branch lessons became one). Two new area files:
  `docs/pitfalls/prs-and-ci.md` and `docs/pitfalls/menus-and-input.md`. Block-table lessons went to
  `items-and-recipes.md`, window-loop lessons to `engine-world-lod-player.md`, capture lessons to `look-and-rendering.md`,
  bench lessons to `build-and-run.md`.
- `tools/lesson.sh` no longer writes `PITFALLS.md` (new `ui` area); `docs/workflow/retro.md` and `docs/INDEX.md` point at the
  new files. Decision `memory/decisions/2026-12-11-pitfalls-core-split.md`.
- Stale core lines fixed: the "clippy zero" claim (it is 6), the 26-file count (use `KNOWN_BREAKS`), and the up-to-date rule
  (off since 9 Dec). One broken sentence in `docs/WORKFLOW.md` section 4 fixed.

## Verified (and how)
- `sh tools/check_drift.sh --strict`: no new problems.
- `tools/lesson.sh ui|repo` in a scratch copy wrote to the new files; an unknown area exits 2.
- `tools/memory_index.sh` and `tools/scoreboard.sh` run unchanged.
- Start files: 54,646 bytes before, 24,594 after (`wc -c`).

## Not verified
- The plan's target of 15 KB for the four start files is not met: `CLAUDE.md`, `docs/INDEX.md` and `docs/WORKFLOW.md` alone
  are about 19 KB. Cutting those is not in this phase.
- The plan asked for a pointer line per moved lesson; the core's area table points at each file instead, to keep it short.
- Lessons in the area files were not deduplicated beyond the ones moved here.

## Next
- Phase 1 (chunks, streaming, loading) findings: `docs/audits/AUDIT_CHUNKS_2026-12-11.md`.
