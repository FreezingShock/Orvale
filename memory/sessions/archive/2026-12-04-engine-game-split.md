# Engine and game split: plan and boundary guard (stage 0)

## Made
- Plan for the engine/game split, in `memory/decisions/2026/2026-12-04-engine-game-split.md` (status Planned). Stages S0 to S5.
- `crates/terrane_core/tests/boundaries.rs`: a guard that fails when an engine crate (`terrane_core`, `terrane_app`,
  `terrane_ui`, `terrane_props`) names the game in a `.rs` file or `Cargo.toml` that is not in `KNOWN_BREAKS`, and also
  fails when a listed file is fixed but still listed. It runs in `core-tests`.
- `KNOWN_BREAKS` lists the 31 files that name the game today: `terrane_app` (27 files, including `Cargo.toml`
  and `build.rs`), `terrane_core/src/command.rs` (a comment that points at `orvale::commands`) and
  `terrane_core/src/village.rs`.

## Verified
- `cargo test --release -p terrane_core --test boundaries`: passes on the current tree.
- Negative check: a probe file with the game's name added to `terrane_ui/src` made the guard fail, listing that file.
  The probe was deleted afterwards.
- `cargo test --release -p terrane_core` (all test binaries): every test passes on this branch.
- `rustfmt --check` on the new test file: clean.
- Linux only. Windows and macOS were not built; the test uses only `std` and forward-slash paths, so it should run on both.

## Not verified
- No engine or game code moved, so no world digests or capture presets were run. Those checks belong to S1 and later.
- `terrane_app` was not compiled in this session; the guard does not compile it.

## Next
- S1 (village and landmark content out of `terrane_core`) waits for PR #55, #52, #88 and #76 to merge.
- S2 (the `Game` seam and the move of menus and hub) waits for PRs #165, #167, #118 and #140.
