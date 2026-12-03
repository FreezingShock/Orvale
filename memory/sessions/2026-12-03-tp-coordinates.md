# 2026-12-03: /tp Minecraft coordinates

## Made
- `crates/terrane_core/src/coord.rs` (new): `Coord` (Absolute, Relative `~`, Local `^`), `Coord::parse`,
  `mixes_local`, `resolve` (from the feet, with the view's forward, right and up), `tidy` for the chat's numbers.
- `terrane_core::command`: `Arg::Coord`, `Value::Coord`, `Error::Mixed` ("/tp mixes ^ with ~ or plain numbers.
  Use ^ on all three, or none."). The first coordinate of a run offers four whole examples in the box:
  `~ ~ ~`, `~ ~10 ~`, `^ ^ ^`, `^ ^ ^5`. Later coordinates show the usage row.
- `orvale::commands`: `/tp` takes `Arg::Coord`; `Action::Teleport([Coord; 3])`.
- `terrane_app`: `run_action` resolves from the feet (`Player::body.feet`) and puts the eye `EYE_HEIGHT` above
  the target. The chat line prints the feet target with `tidy`. Capture preset `chat_tp` opens the box on `/tp `.

## Verified
- `cargo test --release -p terrane_core --lib`: 100 passed.
- `cargo test --release -p orvale --lib`: 99 passed.
- `cargo build --release -p terrane_app`: builds. `cargo fmt` clean.
- Capture `chat_tp` under `xvfb-run` on Linux: the four examples and hints show above the box, with the Tab
  autofill after `/tp `.

## Not verified
- Teleporting in the running game (no key play-test).
- The `^` origin against Minecraft's wiki wording. Chosen as feet, following Minecraft's default anchor.
- Windows and Mac captures.

## Choices
- Feet, not eye, for all coordinates. This changes `/tp 0 47 0` from placing the eye at 47 to placing the feet at 47.
- Local `^` uses the full view direction, pitch included, as Minecraft does.
- Mixing `^` with other forms is refused at parse time, so `resolve` never sees a mix.
