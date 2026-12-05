# Content ids, stage S2: the game's block names are checked

## Made
- `crates/orvale/src/ids.rs` (new): `NAMESPACE` (`orvale`), `LEGACY_BLOCKS_V1` (the 66 block names in id order as of
  b26cd65, frozen), `BLOCK_NAMES` (read from `blocks::DEFS` at compile time), `BLOCKS` (a `Names` table), and
  `resolves(key)`: a key is a material, an item or a block.
- `crates/orvale/src/lib.rs`: `pub mod ids;` (one line).
- Tests: the block names only grow from the legacy list (`append_only`); the table is valid, unique and fits a byte;
  every block resolves by bare and canonical name to its id; every recipe ingredient and product, every yield, every
  block drop and bonus drop, and every gear recipe ingredient resolves.
- No behaviour change. `blocks.rs` is not touched.

## Verified (how)
- Linux, 4 cores (not the PC): `cargo test --release -p orvale` passes (261 lib tests, plus the bins' tests).
  `cargo fmt --all -- --check` clean. `cargo clippy --release -p orvale --all-targets`: no warning in `ids.rs`.
- The legacy list was copied from the table at b26cd65. The test proves it matches `DEFS` in order, so a typo in the
  list fails CI.

## Not verified
- Not run: the append-only test against a real reorder of `DEFS` (the rule is tested in `terrane_core::ids`; a
  deliberate reorder in the game table was not tried).
- Hub tiles and sprite names are not checked yet: `hub::sprites::get` is the lookup and its missing-name behaviour
  is not read yet.
- Items' and materials' keys are checked against each other only through `resolves`; no duplicate check across them yet.
- Not seen running: no look changes.

## Next
- S3: the gencache version covers the block table (`terrane_app/src/worker.rs` passes the table text with the spawn source).
- Then S4: region edits as `TRN3` with a name palette; `TRN2` read through `LEGACY_BLOCKS_V1`.
