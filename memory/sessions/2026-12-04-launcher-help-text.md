# 2026-12-04: launcher how-to-play card and orvale crate comment

Thread: "Update repo docs and knowledge" (coordinator asked for these two fixes after the docs PR, #169).

## Made
- `crates/orvale_launcher/src/main.rs` `CONTROLS`: "Left click / Dig" becomes "Left click / Hold to break" (breaking is a hold
  outside Creative, see `crates/orvale/src/breaking.rs`). "Esc / Free the mouse" becomes "Esc / Pause menu": Esc opens the
  pause menu in `app/input.rs` (it also frees the mouse as a side effect).
- `crates/orvale/src/lib.rs` header comment: the crate has one dependency, `terrane_core` (fine-voxel types for the sprite
  templates), so "no dependencies" was wrong.

## Verified
- `cargo fmt --all -- --check`: clean.
- `cargo check -p orvale`: builds (Linux).

## Not verified
- `orvale_launcher` was not compiled or run here. The change is one string per row and the key chip is unchanged (92 px),
  so the card should lay out the same, but the text has not been seen in the launcher window.
- The card still does not list place (right click), build keys 1 and 2, or the Hearthbook key M. Adding rows would change
  the `[_; 6]` array and the card height; left for a decision.

## Next
- Decide whether the how-to-play card gets place, build and Hearthbook rows.
