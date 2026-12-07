# Save tests: a blocked region does not stop the others, and a panic sweep

## Made
- `tests/region_read.rs`: `one_region_that_cannot_be_written_does_not_stop_the_others`. Two regions, one blocked. The
  other region's edit is written in the same flush, and the blocked one is written once it clears.
- Panic and unwrap sweep of the orvale crates and the engine's production code. Result in ledger row 12: no reachable
  panic on a player's path outside GPU start-up, which is handled. The `plan.rs` unwrap is an invariant and was left alone.
- Ledger rows 12 and 13 added. Row 13 lists the speed items and why they are not started (`world.rs` belongs to the audit
  thread until #76 closes; the region rewrite needs a format change and a bench).

## Verified
- `cargo test --release -p terrane_core --test region_read`: 4 pass, including the new test.

## Not verified
- No speed change, so no bench was run. The digest for seeds 7, 2026 and 1 was taken before and not changed (no generation code touched).

## Next
- Ask the coordinator whether #76 can close, so `world.rs` is free for the `to_dense` and cache-read items.
