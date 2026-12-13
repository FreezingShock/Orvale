# Session: stairs in the game path (11 Dec 2026, follow-up to #979)

## Made
- Cause of the PC FAIL on #979: the game never gave the core a stair's real id. `Bits::from_chunk` in
  `crates/terrane_app/src/player.rs` only kept real ids for blocks with a single collider (slabs, fences). Stairs
  (shaped blocks) were read as solid stone, so the body met a full cube. The engine tests passed because they feed the
  real ids. Fix: keep the id for shaped blocks too (`terrane_core::block::is_shaped`, new).
- Regression test `a_stair_is_read_as_its_own_block_so_the_body_climbs_it` in terrane_app: chunk bits -> Collision ->
  core step. It fails without the fix.
- `stairs_walk_up.input` now also has a diagonal walk and an inner-corner walk (coordinates read from the lab code, not seen).

## Verified (and how)
- `cargo test --release -p terrane_core`: 286 passed.
- `cargo test --release -p terrane_app player::`: 7 passed, including the new test (fails without the fix).
- `cargo test --release -p orvale_core --test stair_walk`: 4 passed.
- rustfmt clean on the changed files.

## Not verified
- The PC rerun of `stairs_walk_up.input` (diagonal and inner-corner lines are new and their coordinates are unconfirmed).
- The cloud box is too slow for the timed script (about 2 fps under xvfb).

## Next
- Rerun the script on the PC through the coordinator, one job at a time.
