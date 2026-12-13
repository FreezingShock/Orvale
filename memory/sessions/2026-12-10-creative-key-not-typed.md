# 10 Dec 2026: creative key not typed into search

## Made
- The Pack or Hearthbook key press that opens or turns the Pack is hidden from egui (`App::pack_key_press` in
  `app/input.rs`, used in `window_event` in `app/mod.rs`), so its letter is not typed into the creative search box.
- The press is still typed when a search has the letters (creative search with text, recipe search, book search).
- New script `docs/workflow/input-scripts/creative_key_not_typed.input`.

## Verified (and how)
- `cargo fmt --all -- --check`: clean.
- `cargo build --release -p orvale_game --locked`: passes (one existing warning, unused `Mat4` in frame.rs).
- `cargo test --release -p terrane_app` (297 pass) and `-p terrane_core` (283 pass).
- `TERRANE_INPUT` run of `creative_key_not_typed.input` under xvfb-run: all checks pass (exit 0).
- `creative_search_focus.input` still passes.

## Not verified
- The leak itself was not reproduced. Scripted keys skip egui, so the script cannot show a typed letter. The cause is
  from reading the code: the Text event of the opening press reaches egui in the same batch.
- No real keyboard run on Windows or Mac. Nathan's PC GPU check is pending.

## Next
- Confirm on the PC that pressing the Pack key no longer leaves a letter in the search.
- If a letter still shows, check held-key repeats (repeat presses are not filtered).
