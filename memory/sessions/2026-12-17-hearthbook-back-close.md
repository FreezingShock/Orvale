# Session: Hearthbook Go Back and Close tiles (17 Dec 2026)

## Made
- Hearthbook sub-page footers (Skills, Collections, Recipe Book, and every page that uses `footer` or `footer_slots`) now use home-row tiles: 50 by 50 with the name under each, the same as the home row's Options, Resume and Map.
- Go Back: Resume's glyph (E046) mirrored (rows reversed, `GO_BACK` in `menu/book.rs`), drawn in Chat green.
- Close: the existing `2716` cross glyph, drawn in Chat red. No new glyph was drawn.
- Paging arrows (Prev/Next) and the Track page's switch keep their line-drawn arrows, now at tile size with short labels.
- Track page level grid is 44 with 4 between (`TRACK_S`, `TRACK_GAP`), so its three rows clear the taller footer.
- `FOOT_H` is now S + label band + 4 (67), up from 46.

## Verified (and how)
- `cargo check -p orvale_game` clean; `cargo test -p orvale_game` 38 passed.
- Headless capture on Linux (lavapipe, Xvfb) with existing presets `hud_book`, `hud_book_skills`, `hud_book_collections`, `hud_book_recipes`, `hud_book_track_mining_2`. Screenshots checked by eye: footer tiles match home tile size, labels read, Track grid no longer overlaps the footer.

## Not verified
- Real GPU look (PC or Mac). Capture is lavapipe only.
- Collections with more than one page (the Prev/Next row of four slots) was not captured; only single-page Collections was.
- Hover and press states on the new tiles were not looked at.

## Next
- Capture a multi-page Collections page and check the four-slot footer.
- PC GPU check after merge.
