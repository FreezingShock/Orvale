# 2026-12-13 Trim the thread start docs

## Made
- Moved the long lessons out of `PITFALLS.md` (lint, branches, PC checkout, paths-ignore, timings, cfg, determinism, gen cache) into `docs/pitfalls/prs-and-ci.md`, `build-and-run.md` and `worldgen.md`; the core keeps one line each.
- Dropped the duplicated `gh` / REST command bullets from `docs/WORKFLOW.md` (they live in `docs/workflow/pr-steps.md`).
- Start-file size (CLAUDE.md, INDEX, PITFALLS, WORKFLOW): 15,308 bytes -> 12,9xx bytes (`wc -c`).

## Verified
- `sh tools/check_drift.sh --strict` passes. Byte counts by `wc -c`.

## Not verified
- No code touched; nothing built.

## Next
- Re-measure after the next batch of lessons; new lessons go to area files via `tools/lesson.sh`, never the core.
