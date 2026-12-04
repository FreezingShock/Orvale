# Title screen and options (session)

**Changed**
- `crates/terrane_app/src/menu.rs` replaced by `menu/`: `mod.rs` (pages, state, presets), `look.rs` (colours,
  type, sunset, cairn), `widgets.rs` (stone button, switch, slider, tab, heading), `title.rs`, `pause.rs`
  (pause and seed), `options.rs` (Graphics and Controls), `gallery.rs` (control states, two captures).
- `main.rs`: the game opens on the title screen, except in capture mode. Esc opens the pause page.
- `capture.rs`: the new presets.
- `orvale_launcher/src/main.rs`: "Farcairn" comment renamed to "Orvale look".
- Merged origin/main (includes PR #67's look tokens). Adopted them: STROKE outlines, EMBER_PRESSED, SIZE_* and
  MIN_TEXT, control heights and radius.

**Verified**
- `cargo build --release -p terrane_app -p orvale_launcher --locked`: clean (one pre-existing warning in orvale).
- `cargo test --release -p orvale --locked`: 21 passed (includes the contrast rules).
- `cargo fmt --all -- --check`: clean.
- Headless captures under Xvfb with lavapipe, all seven presets, viewed.
- Interactive run under Xvfb: title shows at start, Options opens and Back returns, Play closes the title, Esc
  opens the pause menu, Options opens from it, Esc steps back, and a second Esc closes the menus.

**Not verified**
- On a real GPU or on the PC. Captures came from software rendering (lavapipe).
- Dragging a slider and flipping a switch by mouse. The gallery shows those states with forced visuals only.
  The Seed page was captured but not driven by clicks.
- Keyboard: no focus ring, and Tab does not move between controls.
- Windows and macOS builds: CI will report these on the PR.
