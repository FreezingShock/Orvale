# Session: code and performance audit (7 Dec 2026)

## Made
- `docs/audits/AUDIT_2026-12-07.md`: boundary counts (28 KNOWN_BREAKS files, 249 mentions in terrane_app/src), duplicated
  bevel_points (3 copies), tab functions (4), slot painters (3), tooltip plate (already shared, 6 callers), zero TODO markers,
  test counts per crate (orvale_launcher has 0).
- No code changed.

## Verified (and how)
- `cargo test --release -p terrane_core --test boundaries`: 2 passed, guard green on 2b69594.
- Counts above from grep on origin/main 2b69594.

## Not verified
- Clippy and dead code: not run.
- Sound prewarm load time and ring copy frame cost: not measured. Needs the PC (GPU, audio). Toggles: `sound_prewarm`
  setting, `TERRANE_RING=off`.

## Next
- Ask for one PC slot for the two benches, after the seed-switch ring thread is done with the PC.
- Lane work: slot painter share, bevel_points share after a look check, glass tab rename, KNOWN_BREAKS reduction.
