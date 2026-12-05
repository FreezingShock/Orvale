# Boundary guard: list three files that landed beside S0

## Made
- `KNOWN_BREAKS` lists `terrane_app/src/app/sky.rs`, `menu/versions.rs` and `menu/hub_storage.rs`. The decision file
  (`memory/decisions/2026/2026-12-04-engine-game-split.md`) records why and when each comes off the list.

## Verified
- `cargo test --release -p terrane_core --test boundaries` passes on the tree at origin/main (08eed5f).

## Not verified
- The full suite and both platform builds were not rerun on this PR; it changes only a test's list.

## Next
- #184 removes `hub_storage.rs`'s game name: remove its line from `KNOWN_BREAKS` when it merges.
- The village move (S1) is held on a local branch until this lands.
