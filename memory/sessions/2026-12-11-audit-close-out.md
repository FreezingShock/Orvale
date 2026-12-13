# 2026-12-11: full audit close-out

Thread "Run the full project audit", Phase 6.

## Made

- `docs/audits/AUDIT_FULL_2026-12-11-close.md`: before and after against the baseline, the eight PRs, measured
  versus read-only findings, what is still open and what it waits on, retro.
- `docs/audits/README.md`: index of every audit page with "read instead" pointers (the Phase 5b item); linked from
  `docs/INDEX.md`.
- Scoreboard row for 11 Dec (`tools/scoreboard.sh` on main 7ad716a).

## Verified (and how)

- Numbers in the close-out come from `tools/verify_cloud.sh` on main 5500bc8 and 7ad716a (no code changed between
  them) and from the baseline page. `sh tools/check_drift.sh --strict` passes.

## Not verified

- Anything on a GPU (see the verification plan, section 7).

## Next

- Run the PC batch when the PC is free. After #975 and #993: pinned digest test, `terrain.rs:269`, `near_ocean`.
