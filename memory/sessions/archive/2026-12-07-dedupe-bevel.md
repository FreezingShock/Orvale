# Session: one bevel helper (7 Dec 2026)

## Made
- `terrane_core::chamfer::chamfer_corners` (pure geometry, 3 tests) replaces four copies of the 45-degree corner
  points: `menu/plate.rs`, `menu/look.rs::chamfer_points`, `orvale_launcher/src/ui.rs`, `app/character.rs`.
- The launcher now depends on `terrane_core` (dependency-free) for this one function.
- Behaviour change: the clamp that plate and look had is now applied everywhere. It only changes a shape whose cut is
  deeper than half its box, which the grep of callers did not show.
- Not changed: the HUD `tab` in `hud/mod.rs` (one file, two callers, not a duplicate). Slot painters (book.rs is in #461).

## Verified (and how)
- `cargo fmt --all -- --check`: clean.
- `cargo test --release -p terrane_core`: 183 passed (includes boundaries, 2 passed).
- `cargo test --release -p terrane_app --no-default-features`: 206 passed.
- `cargo build --release -p orvale_game -p orvale_launcher --locked`: builds (Linux, after installing libasound2-dev).
  One warning in `orvale_game/src/menu/versions.rs:171`, present before this change.

## Not verified
- Looks: no screenshot compared. The launcher and menu bevels should match pixel for pixel for normal sizes; check on the PC.
- Windows and Mac builds: CI only.

## Next
- KNOWN_BREAKS, staged (the list may only shrink): S2 moves game names out of `terrane_app/src/hud/mod.rs` (60) and
  `app/mod.rs` (35) first, then `hud/model.rs` (20) and `app/character.rs` (19). Each file leaves the list in the PR
  that fixes it. Needs a decision file first (it is a rule change).
- Slot painter: one function for HUD, Hearthbook and profile, after #461 merges.
