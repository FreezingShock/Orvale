# 2026-12-04: launcher how-to-play card and orvale crate comment

Thread: "Update repo docs and knowledge" (coordinator asked for these two fixes after the docs PR, #169).

## Made
- `crates/orvale_launcher/src/main.rs` `CONTROLS`: "Left click / Dig" becomes "Left click / Hold to break" (breaking is a hold
  outside Creative, see `crates/orvale/src/breaking.rs`). "Esc / Free the mouse" becomes "Esc / Pause menu": Esc opens the
  pause menu in `app/input.rs` (it also frees the mouse as a side effect).
- The how-to-play card gets four missing rows: right click places a block, 1 and 2 pick the build block (`app/input.rs`),
  M opens the Hearthbook (rebindable; the card shows the default), and R changes the camera view (already there, kept).
  The card is now nine rows, `CONTROLS: [_; 9]`.
- The launcher window height goes from 620 to 700 px (`HEIGHT`). Nine rows do not fit in 620 px: the last two rows were cut
  off in a render. 700 px fits them all with the same layout above. This is a visible size change to the launcher.
- `crates/orvale/src/lib.rs` header comment: the crate has one dependency, `terrane_core` (fine-voxel types for the sprite
  templates), so "no dependencies" was wrong.

## Verified
- `cargo fmt --all -- --check`: clean.
- `cargo check -p orvale`: builds (Linux).
- `cargo build -p orvale_launcher` (debug) builds. Rendered the launcher under xvfb (Mesa, software GL) with
  `import -window root` at 960x700: all nine rows visible, nothing clipped at the card's bottom edge.
  The capture is in the scratch folder only, not committed.

## Not verified
- Not seen on a real GPU or a real desktop: the render is software GL under a virtual display.
- The M key shown is the default. Its binding can be changed in Options.

## Next
- Nathan to look at the launcher at 960x700 and say whether the taller window is right, or whether the card should shrink.
