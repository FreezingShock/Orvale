# 2026-12-10 Hearthbook Calendar page

## Made
- `orvale_core::calendar` (new, pure): events per day (season-end festival, season start, Market Day every 7 days, full moon from the moon phase), `upcoming`, `season_grid`, `when`, and the wheat ripening note. 8 tests.
- `orvale_game/src/menu/book/calendar.rs` (new): the Calendar page. A 24-day grid for the current season (today gold, past days dimmed, one dot per event kind), a "Coming up" list of the next four events with days away, and a crops line. Shared tooltip on every day and row. Registered in `Book::draw` ahead of the generic tile page. Header shows only the Time chip (the season is in the grid label).
- Reused: `head`, `footer`, `raised`, `hover`, `Cascade`, the shared `Tip`, `hub::now()` clock. No new painter.

## Verified (and how)
- `cargo test --release -p orvale_core` (685 pass) and `-p orvale_game` (13 pass), boundary guard passes.
- Headless captures (lavapipe, Xvfb): `hud_book_calendar`, `+tip123` (day 24), `+tip202` (Full moon row). Saved in /mnt/project-files/hearthbook-calendar/.

## Not verified
- Not seen on a real GPU or Mac. No click/hover script run. `check_drift` already reports one problem on main (`book.rs:tooltip` painter), unchanged by this PR.
- Crops are not season-bound in `crops.rs`, so the page shows ripening time, not harvest dates. Planted-field harvest times need field tracking that does not exist.

## Next
- Real field harvest timers once planted crops are tracked per profile.
- Click a day to pin an event; festival rewards when the festival system exists.
