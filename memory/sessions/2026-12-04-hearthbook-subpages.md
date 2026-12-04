# 2026-12-04 Hearthbook sub-page polish

- Every page now has a banner (page sprite large, headline, line under it, progress bar where it tracks progress) from `orvale::hub::hero`, with empty-state lines when nothing is open.
- Page headers use an Esc keycap back hint (same keycap as the main screen's hints); rows on pages get a 20 pt gap; note space only when a page has a note.
- Storage body hook: `menu/hub_storage.rs::body` (owned by the inventory thread). Returns false today, so the default grid shows.
- Verified: cargo test (orvale 119, terrane_app 76), lavapipe captures of all 13 pages and a skill track. Not seen on GPU. Calendar still static until the sky clock (#140) lands.

## Calendar on the world clock
- Calendar page, its tile subtitle, chips and banner read the real `WorldTime` (#140): season, day of season, time, part of day, days until each season, the season's festival and Market Day (every 7 days). The menu copies `sky.time` into `Menu::hub_time` each frame; `orvale::hub::set_now` passes it to the data. Tested in `calendar_tests`; lavapipe capture checked.

## Storage on the real bag, real profile in game
- The app now lends its own `profile` and `hud` to the menu while it is open (not in captures), so the Hearthbook shows the player's real data; before this it showed an empty default profile in game.
- Storage page draws `hud::pack::bag_grid` under the banner and `bag_tooltip` for the hovered slot (`menu/hub_storage.rs`). Lavapipe capture checked; in-game clicks not verified on the PC.
- HUD button moved to the bottom right.
