# Stability: damaged save files keep their bytes

## Made
- `region.rs`: `parse` now reports whether a save file was intact. A damaged file (wrong header, count past the end,
  record cut short) still loads its readable chunks, and its original bytes are kept in memory.
- Before a damaged region is rewritten, its bytes are copied to `d.x.y.z.trn.damaged` (then `.damaged.1`, `.damaged.2`, ...).
  A copy that exists is never overwritten. If the copy fails, the region is not written and the flush reports the error.
- Tests: three unit tests in `region.rs` (intact parse, cut-short file, copy-before-rewrite with a second damage).
- `docs/STABILITY_LEDGER.md` starts the ledger. It also records that audit finding 1 (unreadable save) was already fixed on main.

## Verified
- `cargo test --release -p terrane_core`: all suites pass on Linux, including the new unit tests and `region_read`.
- `cargo fmt --all` run; only `region.rs` changed.

## Not verified
- Windows and macOS were not built or tested here. The change uses only `std::fs`, so no platform code is touched.
- No game run. Damaged saves are not produced by normal play, so this path was only exercised by unit tests.

## Next
- Finding 3 in the ledger (quit save failure) needs `worker.rs` after #290 merges.
- Finding 4 (LOD edits) needs a playtest on the PC before any change.
