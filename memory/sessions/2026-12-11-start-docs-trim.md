# 2026-12-11 Start docs trim and warnings

## Made
- Always-read files 25,014 -> 14,996 bytes (CLAUDE.md, docs/INDEX.md, PITFALLS.md, docs/WORKFLOW.md).
- Area map moved to `docs/AREAS.md` (grep your row). PR, merge, log and up-to-date detail moved to `docs/workflow/pr-steps.md` (verbatim).
- PITFALLS: removed three repo bullets that duplicated WORKFLOW; table shortened. No rule lost.
- `TERRANE_BENCH_QUICK` added to REFERENCE.md; all other documented toggles exist in code, none stale.
- Warnings: PR #1038 (rustc warnings 0).

## Verified
- `sh tools/check_drift.sh --strict` passes. `wc -c` on the four files. Docs only: no code or world change.

## Not verified
- Clippy outside `terrane_core` still has about 120 style lints (not CI-gated). `cargo udeps` not run; rustc reports no dead code.

## Next
- Update the project instruction line "read docs/INDEX.md" is still valid (INDEX points to AREAS.md). tools/scoreboard.sh start-files list unchanged.
