# Session: block names in region files (stage C2, TRN4)

## Made
- `region.rs`: `MAGIC` is `TRN4`. `BARE_NAMES_MAGIC` (`TRN3`) is still read. `name_for` writes canonical names
  (`Names::canonical_of`). `parse` accepts `TRN4` or `TRN3`.
- Tests: the TRN2 test now expects `TRN4` on rewrite. A new test reads a hand-written `TRN3` file with the bare name
  `grass` and checks the rewrite has `demo:grass` in its palette.
- `docs/engine/ENGINE_NOTES.md`: storage line describes `TRN4`, and what `TRN3` and `TRN2` files do.
- Decision: `memory/decisions/2026/2026-12-05-region-names-trn4.md`.

## Verified (and how)
- `cargo test --release -p terrane_core`: all pass, including the new TRN3 test (`region` filter run separately: 7 pass).
- `cargo test --release -p orvale`: 279 pass.
- `cargo run --release -p orvale --bin digest`: seeds 7, 2026, 1 unchanged (`35402dc914b209fc`, `344c664462579be9`,
  `b8f13eca0153ca6a`).
- `cargo check --release -p terrane_app --no-default-features`: clean.

## Not verified
- Not run in the game. No real region file from a player's world was read.
- An older build reading a `TRN4` file: reasoned from the damaged-file path, not run.
- Windows and macOS: CI only.

## Next
- Block table keys in code stay bare. The literal rename of block keys is a later stage.
- Stats and actions after #285.
