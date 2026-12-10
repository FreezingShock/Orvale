# Options search (10 Dec)

## Made
- `orvale_game/src/menu/search.rs`: shared search. Bar (Ctrl+F, Up/Down, Enter), ranked list with matched letters in gold, `Provider` trait and `Search::register` so other menus add hits. Lives in the game crate because it uses the game theme (boundary guard).
- Options: a search bar in the header. Typing replaces the tab body with matching settings from every tab, including every keybind (a bind's current key also matches, so "shift" finds Run). Click or Enter jumps to the tab, scrolls the row into view and glows it for about 2 s. Esc clears the search before it leaves Options. Tab click clears it.
- `Rows::row(ui, label, ..)` replaces `reveal::element(ui, rows.next(), ..)` on every row; `SETTINGS` lists the non-bind rows and a test checks each label is also a row.
- Scripted input: `menu key enter|up|down` (`Act::MenuKey`, `Ui::inject_key`), script `options_search.input`. Presets `options+find_<words>`, `options+jump_<label>`.

## Verified (and how)
- `cargo test --release -p orvale_game -p terrane_app -p terrane_core` pass (ranking, spans, label list, boundary guard).
- Headless lavapipe captures and the input script (Xvfb, 1280x720, config dir in /tmp so no real settings): results list, jump to V-sync, sound query, Esc clear. Shots in /mnt/project-files/options-search/.

## Not verified
- Not on a real GPU or on the Mac. Ctrl+F and Up/Down are untested by script (only Enter and typing). Stone look checked only for `find_ctrl`/`find_sprint` (empty-results state).
- Hearthbook pages and recipes are not indexed yet: only the hook exists. The recipe viewer thread registers a `Provider` and reads `Menu::pending_jump`.

## Next
- Recipe viewer registers its provider; Hearthbook page names could be a second provider.
- Same bar on the pause page (not done: "Unify GUI styling" is editing pause spacing).
