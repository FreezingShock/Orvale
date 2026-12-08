# Session: chat command suggestions overhaul (8 Dec 2026)

## Made
- The suggestion list shows every match and scrolls: 8 rows visible (`plate::LIST_ROWS`), the window follows the highlight, a thin scroll bar on the right, and the footer counts "n of m". Before: 6 rows, no scroll bar, no count.
- The mouse wheel moves the highlight one row a notch while the box shows suggestions (trackpads count 40 px a notch). Before, the wheel stepped the hotbar even with the box open.
- Later-argument rows show the whole command: `/give oak_log 16 swift`, not `swift`. The label is the typed command plus the value. Usage rows (`/tp <x> <y> <z>`) are unchanged: they offer no value to fill.
- The suggestion list is built once per change to the line (`Chat::suggestions`, a cache keyed on the text). Keys and drawing read the same copy. The window lays out and draws only its visible rows.
- `Typing::scroll_selection` (clamped, for the wheel) in `terrane_core::chat`.
- Scripted input: `chat type` keeps a trailing space (the line was trimmed before, so `chat type /give ` opened the command list, not the argument list).
- Capture presets `chat_give`, `chat_give_later`, `chat_give_scrolled`.
- Script `docs/workflow/input-scripts/chat_suggest_scroll.input`.

## Verified (and how)
- `cargo test --release -p terrane_core`: all pass, including the new `a_later_argument_row_shows_the_whole_command`.
- `cargo test --release -p terrane_app`: 259 pass.
- Captures, Linux, Xvfb (lavapipe): `TERRANE_CAPTURE=preset:chat_give,chat_give_later,chat_give_scrolled`. Read the PNGs: rows, the scroll bar and the "n of 211" count look right. Pictures in /mnt/project-files/chat-suggest/.
- Script `chat_suggest_scroll.input`: all 3 expects pass (`chat open`, `selected 0` (the wheel did not step the hotbar), `chat open`). Shot 02 reads "11 of 211" after `scroll -10`.
- Bench `chat_draw_cost` (release, cloud 4-core Linux, not the PC):
  - Small list (`/tp ~`): run 0.011 ms before, 0.013 ms after; tessellate 0.012 ms before, 0.018 ms after. Eight rows cost a little more than six. Within noise at this size.
  - Long list (`/give `, 211 items): run 0.091 ms before, 0.016 ms after (cache hit). Tessellate 0.015 ms before, 0.020 ms after.

## Not verified
- Not run on the PC or Mac. The GPU check is pending after merge; the lists are plain plates, so a difference is unlikely.
- Not checked by hand in the game: wheel feel on a trackpad (the pixel-to-notch rule is a guess; 40 px a notch matches the map zoom).
- Clippy on terrane_core: 7 warnings, none in the files this PR touches (content.rs, plan.rs, terrain.rs, waterprobe.rs).

## Next
- Hand-check the wheel on the PC and Mac: does a trackpad step a sensible number of rows?
- If long lists need a true viewport scroll (not tied to the highlight), the window would take its own offset.
