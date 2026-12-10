# Session: widen block ids to u16

## Made
- BlockId u8 to u16 across terrane_core, orvale_core, terrane_app (see decisions/2026-12-08-widen-block-ids-u16.md).
- Region format TRN6; overrides 4 bytes; art table moved to a storage buffer.
- Merged origin/main (0e271b0) into the branch with no conflicts.

## Verified
- `cargo check --workspace --all-targets`: clean (after merge).
- `cargo test --workspace --no-fail-fast`: all pass (before and after merge). Includes the new `ids_past_the_old_byte_ceiling_work` test.
- Bench (release, seed 7, new vs main, one run each on this container): `bench` load times within noise (for example shipped-order level 0 0.97 s new vs 0.93 s main); `memwalk 7 60` ends at 34.7 MiB world memory both ways; RSS 277.8 vs 277.9 MiB.

## Not verified
- No GPU or headless render check of the storage-buffer art table. Needs the PC GPU check or a lavapipe capture.
- regionbench reported identical file sizes on both (310985 bytes; 804 bytes per one-chunk flush) despite the format change. Not explained yet. Check before trusting the region size numbers.
- Load and memory were measured once each, not averaged over runs.

## Next
- GPU check of the art table and crack overlay on the PC (one job at a time, Nate's game closed).
- Explain the regionbench size result.
- Stairs and doors can now take new ids.

## Follow-up (9 Dec)
- Merged as PR #681 (8cc3efd). Two CI fixes went in before merge: rustfmt, and a camera.rs import.
- regionbench byte counts: the pre-widening commit (0e271b0) gives the same numbers as the new build (310985 bytes, 804 per flush). The bench does not measure entry width, so the region size comparison is void. Lessons in PITFALLS.md.
- drift check: one pre-existing problem (painter in crates/orvale_game/src/menu/book.rs:tooltip), not from this change.
