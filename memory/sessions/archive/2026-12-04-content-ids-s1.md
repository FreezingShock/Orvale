# Content ids, stage S1: the generic id module

## Made
- `crates/terrane_core/src/ids.rs` (new): `ContentId` (parse a `namespace:name` or a bare name in a default namespace,
  canonical form), `Names` (a table of names in one namespace: `id_of`, `name_of`, `canonical_of`, `validate(max)`),
  and `append_only(legacy, current)`, the check that a table only grows at the end. It reuses
  `registry::valid_name`. It names no game and no block.
- `crates/terrane_core/src/lib.rs`: `pub mod ids;` (one line).
- Decision: `memory/decisions/2026/2026-12-04-content-ids.md` (S0, merged as #297) stays the design.

## Verified (how)
- Linux, 4 cores (not the PC): `cargo test --release -p terrane_core` passes (163 lib tests, the boundary guard
  included). The 7 new tests cover parsing, malformed ids, table lookups, validation and append-only.
- `cargo fmt --all -- --check` clean. `cargo clippy --release -p terrane_core --all-targets`: no warning in `ids.rs`.
- The boundary guard failed once because the new file used the game's name in its docs and tests. Fixed by using
  generic names (`shop`, `demo`, `other`). The rule holds: no new `KNOWN_BREAKS` entry.
- World digests equal on `origin/main` and on this branch (same target dir, `cargo run --release -p orvale --bin digest`):
  seed 7 `35402dc914b209fc`, seed 2026 `344c664462579be9`, seed 1 `b8f13eca0153ca6a`.

## Not verified
- Not seen running; this stage changes no behaviour, so no capture preset.
- Windows and macOS: CI's `app-windows` and `app-macos` are the check.
- No caller uses the module yet. S2 is the first.

## Next
- S2: `orvale::blocks` gets `LEGACY_V1` (the 66 names in index order at b26cd65) and tests: `append_only` against it,
  `Names::validate(256)` on `DEFS`, and the reference checks for recipes, loot, gear, hub tiles and sprites.
