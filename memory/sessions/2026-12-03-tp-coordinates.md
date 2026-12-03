# 2026-12-03: /tp Minecraft coordinates

## Made
- `crates/terrane_core/src/coord.rs` (new): `Coord` (Absolute, Relative `~`, Local `^`), `Coord::parse`,
  `mixes_local`, `resolve` (from the eye and the view's right and up), `tidy` for the chat's numbers.
- `terrane_core::command`: `Arg::Coord`, `Value::Coord`, `Error::Mixed` ("/tp mixes ^ with ~ or plain numbers.
  Use ^ on all three, or none."). The first coordinate of a run offers four whole examples in the box:
  `~ ~ ~`, `~ ~10 ~`, `^ ^ ^`, `^ ^ ^5`. Later coordinates show the usage row.
- `orvale::commands`: `/tp` takes `Arg::Coord`; `Action::Teleport([Coord; 3])`.
- `terrane_app`: `run_action` resolves the coordinates against the eye and the view, and the chat line prints the
  result with `tidy`. New capture preset `chat_tp` opens the box on `/tp `.

## Verified
- `cargo test --release -p terrane_core --lib`: 100 passed (new tests for parsing, mixing, resolve in all
  facings, examples in the box, and the error text).
- `cargo test --release -p orvale --lib`: 99 passed.
- `cargo build --release -p terrane_app`: builds. `cargo fmt` clean.
- Capture `chat_tp` under `xvfb-run` on Linux: the four examples and their hints show above the box; the Tab
  autofill shows `~ ~ ~` after `/tp `. Copied to `/mnt/project-files/chat-command-box/chat_tp.png`.

## Not verified
- Teleporting in the running game (no key play-test). The resolve math is unit-tested, not run in the world.
- Windows and Mac captures.

## Choices
- `~` counts from the eye, because `/tp` has always set the eye. Minecraft counts from the feet.
- Local `^` uses the full view direction, pitch included, as Minecraft does.
- Mixing `^` with other forms is refused at parse time, so `resolve` never sees a mix.
