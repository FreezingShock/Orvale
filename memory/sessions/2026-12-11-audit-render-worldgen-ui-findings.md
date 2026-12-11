# Full audit: render, worldgen and UI findings (11 Dec 2026)

## Made
- `docs/audits/AUDIT_RENDER_2026-12-11.md`, `AUDIT_WORLDGEN_2026-12-11.md`, `AUDIT_UI_2026-12-11.md`: phases 2 to 4,
  read-only findings.
- Corrected `AUDIT_CHUNKS_2026-12-11.md` row 2: "shape runs about 7 times per column" was wrong (it divided total calls
  by columns built). The real cause is the shore grid's 7-block ring, about 2,116 height reads per 1,024-column set.
- `docs/kb/PATTERNS.md`: the one baseline painter (`book.rs` `tooltip`) is described as it is, built on the shared pieces.
- Digests on main recorded: seed 7 `713d3068711b6b1a`, 2026 `95f1ce610c770752`, 1 `f85db4b29f84eb34`.

## Verified (and how)
- Call counts from `callgrind_annotate --tree=calling` on the `bench 7` profile.
- Closed items (lamp early exit, leaf hash order, seed-switch copy) checked by reading the lines named in the pages.
- `sh tools/check_drift.sh --strict`: no new problems.

## Not verified
- No GPU numbers. The PC run (leaf A/B, creative menu, stream scripts) is queued; the render and UI pages rank only after it.

## Next
- Phase 3 write pass after #975 and #993: the ring-from-cache toggle (worldgen #1), then the pinned digest test (#3).
- Phase 2 and 4 write passes after the PC numbers.
