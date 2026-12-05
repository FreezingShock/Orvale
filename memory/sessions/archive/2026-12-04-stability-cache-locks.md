# Stability: cache locks recover from a poisoned lock

## Made
- `gen.rs`: the column cache and the tree-column shards take their lock with `lock_cache()`, which takes the lock back
  after a panic poisoned it. Before, the next `lock().unwrap()` panicked, so one panicking worker would stop every later
  generation.
- Test `gen::lock_tests::a_cache_lock_poisoned_by_a_panic_is_still_usable`.
- `docs/STABILITY_LEDGER.md` row 10 marked fixed.

## Verified
- `cargo test --release -p terrane_core` passes on Linux (includes the boundary guard).

## Not verified
- Defensive only. No code path is known to panic while holding these locks, so the new test covers the helper, not a real
  crash. Not built on Windows or macOS (the change is std only).

## Next
- The quit-save failure (`worker.rs`, ledger row 3) waits for #290 to merge.
- Launch GPU-start panic (`render/setup.rs`, row 6) waits for #277.
