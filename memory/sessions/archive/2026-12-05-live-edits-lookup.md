# Session: look up in-memory edits per box for coarse chunks (5 Dec 2026)

Thread: "Audit code after today's merges", Finding 1 of `docs/audits/AUDIT_2026-12-merges.md`. Coordinator asked for it now: #76 (the draft that also touched `world.rs`) is abandoned, last updated 30 Nov, with merge conflicts.

## Made

- `crates/terrane_core/src/world.rs`: `live_edits_in` looks up each finest position in the box when the box has no more positions than there are in-memory edits. Otherwise it checks every edit, as before. The two give the same edits, and the cost is the smaller of the two.
- Unit test `lookup_and_scan_find_the_same_edits` in `coarse_tests`: a small box (per-position lookup), a huge box (scan), and an empty box.

## Verified

- `cargo test --release -p terrane_core`: all binaries pass, including the new test.
- `cargo run --release -p orvale --bin digest` on this change and on clean `origin/main` (d33c991): identical for seeds 7, 2026 and 1.
- Timing, release, temporary test (removed, not committed): 2,000 level-1 boxes against 171,824 in-memory edits. Old full scan 2,175.7 ms; new lookup 0.62 ms. Both found 2,187 edits.
- `cargo fmt --all -- --check`: clean.
- Clippy: the three remaining warnings in `terrane_core` were already on main (fixed by #295), none from this change.

## Not verified

- Windows and macOS builds: CI runs them.
- A real game session with a large edit set: the timing is a synthetic test, not a playthrough.

## Next

- After #295 merges, restart the dev branch from main and push this change.
- Finding 6 needed no code change: `transmute` cannot be replaced by an `as` cast (the lifetime cannot be extended), and idle pool threads cost no CPU.
