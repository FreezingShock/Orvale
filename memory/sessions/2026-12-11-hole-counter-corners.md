# Hole counter checks corners (11 Dec 2026)

## Made
- `worker.rs` `opens_hole` tests the centre and the eight corners (pulled in one block) of a dropped chunk, not only the
  centre. Audit finding 5 in `docs/audits/AUDIT_CHUNKS_2026-12-11.md`. Check tool only: the stream order and the drops
  are unchanged; only the `holes` count (and `expect holes`) can rise.
- Test `a_drop_that_bares_one_corner_is_a_hole`: centre covered, one corner bare, so only the new test catches it.

## Verified (and how)
- `cargo test --release -p terrane_app --no-default-features --lib worker::`: 26 pass.
- Headless lavapipe run of `stream_checks.input` (seed 7, `TERRANE_STREAM_LOG=1`): every `expect holes 0` passed (7 of 7),
  no "hole opened" line. One `wait_settled` timed out on the far teleport at 40 s; that is the lavapipe frame rate, not
  this change (the counter does not touch streaming).

## Not verified
- PC run. A PC script that passed before can now report holes; that would be a real partial hole the old count missed.

## Next
- If the PC gate run shows holes, read the stream log for which drop opened them.
