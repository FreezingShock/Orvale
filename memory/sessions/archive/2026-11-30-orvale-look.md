# Session: Orvale look rename and refinement

## Made
- Renamed Farcairn to the Orvale look in `brand/` (file `Farcairn.dc.html` is now `Orvale-look.dc.html`; mockup titles and wordmarks), `docs/game/`, `README.md`, `CLAUDE.md`, `PITFALLS.md`, and the live decision file for in-game text.
- `crates/orvale/src/theme.rs`: refined tokens (see the decision file), type sizes, control sizes, and three contrast and colour tests. `lib.rs` and `Cargo.toml` doc lines renamed.
- New style doc `docs/game/ORVALE_LOOK.md`. Before and after swatches in `brand/orvale-look-before-after.png`.
- Mockup cairn redrawn from the code's `CAIRN` geometry.

## Verified
- `cargo test --release -p orvale`: 21 tests pass, including the three new theme tests (text 4.5:1, controls 3:1, shades blue-purple).
- `cargo fmt -p orvale -- --check`: clean.
- Swatch board rendered in headless Chromium at 2x and checked by eye.

## Not verified
- Not built on Windows or macOS through CI beyond what the PR's checks show. `cargo check -p orvale_launcher -p terrane_app` finished with no errors (warnings not reviewed).
- Not seen in the game, the launcher or the title screen. Colours are the same values, but nothing has been looked at in the running app.
- Mockups were edited by text substitution. Their layout was not re-checked in the canvas runtime.

## Not done (left for other threads)
- Launcher `crates/orvale_launcher/src/main.rs` and `ui.rs`, and `crates/terrane_app/src/menu.rs`: "Farcairn" comments, `RULE` outlines, `EMBER_SOFT` pressed state, sub-14 px text. The UI thread owns these.
- Engine shaders: `crates/terrane_app/src/shader.wgsl`, `crates/terrane_props/src/fine.wgsl` have "Farcairn golden hour" comments. Engine thread.
- `crates/terrane_app/src/seed.rs` test strings "farcairn": they are only hash inputs in tests. Left as they are.
- Frozen history (`memory/archive/DECISIONS.md`, `memory/archive/SESSION_LOG.md`, older session and decision files) still says Farcairn. That is correct for the time it was written.

## Next
- UI thread adopts the tokens and renames its comments (see `docs/game/ORVALE_LOOK.md`, "Where things stand").
- Capture the title screen and pause menu on the PC and look at them.
