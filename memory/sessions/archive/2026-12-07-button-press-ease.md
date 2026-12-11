# Session: button press ease (7 Dec 2026)

## Made
- `terrane_app/src/menu/widgets.rs`: the press sink on stone and glass buttons uses an ease-out (`terrane_ui::motion::out_cubic`),
  so the button drops fast on the first frames and settles. Forced (captured) states still land on their end values.

## Verified (and how)
- `cargo fmt --check`; `cargo test --release -p terrane_app`; release build of game and launcher; `preset:pause` capture runs.

## Not verified
- Not seen on a GPU. The change is a curve, not a new visual, so no before and after pictures were taken in this PR.
- Title, pause and updates open and close transitions were not changed. Those already run on the shared morph and tween
  code (`morph.rs`, `motion.rs`), which is spring and tween based.
- PR #563 (menu close keybind fix) was still open when this was written; this branch starts from main without it.

## Next
- Capture before and after transition frames for title to pause to updates to decide whether anything there needs changing.
