# Session: Hearthbook freezes on an empty-area click (8 Dec 2026)

## Made
- Clicking the empty gap between the Hearthbook's bottom row and the bag greyed the book and stopped it taking clicks.
- Cause: the Pack's own `egui::Area` (`hud_pack`) covers the whole sheet, and an Area's background is a click-sensing
  widget. A click on any empty part of it moves that Area to the top (egui 0.31.1, `containers/area.rs`), so the Pack
  sat over the book and took its clicks.
- Fix: `hud_pack` is `.interactable(false)` in `crates/terrane_app/src/hud/pack.rs`. Its slots and buttons are their own
  widgets, so they still get their clicks.
- Regression script `docs/workflow/input-scripts/hearthbook_gap_click.input`: M, click the gap, click Options,
  `expect menu open`.

## Verified (and how)
- Linux, headless under `xvfb-run` at 1280x720 (seed 7, `XDG_CONFIG_HOME` pointed at a temp settings file with `cheats = true`).
- Before the fix: the gap click leaves Your Profile unclickable and the book dimmed; the regression script FAILs on
  `expect menu open (got closed)`.
- After the fix: the regression script PASSes; the book stays bright and undimmed in the shot.
- `cargo fmt --all -- --check`, `cargo test --release -p terrane_core` (245 passed), `cargo test --release -p terrane_app hud::pack` (9 passed),
  `cargo test --release -p orvale_game book` (6 passed).
- Built `orvale_game` and `orvale_launcher` in release mode with `--locked`.

## Not verified
- Not checked on Windows or macOS, and not on a GPU. The bug is in egui's layering, so the Windows and Mac runs in CI
  and the PC GPU check are still needed to confirm it is gone there.
- Only the bottom-centre gap at 1280x720 was clicked. Other empty spots inside the Pack sheet were not clicked.
- Other Areas with a full-size background and Order::Middle (for example `hud_book`) may hit the same move-to-front
  behaviour if clicked on empty space. Not checked.

## Next
- Confirm the GPU check's `hearthbook_gap_click` run once it lands. If another empty spot still freezes the book,
  look at which Area covers it, and check the same `interactable` behaviour.
