# Full audit: chunk findings and docs pass (11 Dec 2026)

## Made
- Phase 1 findings: `docs/audits/AUDIT_CHUNKS_2026-12-11.md` (callgrind on `bench 7`, 12 ranked findings).
- Phase 5b: `docs/REFERENCE.md` now lists every `TERRANE_*` name the code reads (51 added, with defaults). The only name
  left unlisted, `TERRANE_SHAFTS`, no longer exists in code.
- Phase 5b: 213 session logs from 6 to 8 Dec moved to `memory/sessions/archive/` (rename only; no file linked to them).
- `docs/STABILITY_LEDGER.md` row 4 and `docs/game/PRIORITIES.md` item 9 marked stale with the reason.

## Verified (and how)
- `sh tools/check_drift.sh --strict`: no new problems.
- Names: `comm` of the names grepped from `crates/`, `scripts/`, `tools/` against `docs/REFERENCE.md`.
- `tools/memory_index.sh sessions` still finds archived logs.
- Callgrind numbers: one run, main at `9015ef8`, 4 cores; Ir is stable between runs.

## Not verified
- Nothing on the PC. The gate run is queued through the coordinator.
- Defaults in the new REFERENCE tables were read from the code, not run.

## Next
- Write pass for Phase 1: the hole counter (finding 5) first; `near_ocean` and the chunk-scoped height memo after #975
  and #993 land, behind toggles, with digests and a PC load bench.
- Phases 2 to 4 findings.
