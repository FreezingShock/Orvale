# 7 Dec 2026: Your Profile page

## Made
- Mockups v1 to v3 at /mnt/project-files/profile/ (mockup2.png and mockup3.png are the approved layout).
- Data: armour is four pieces, four typed trinket slots, save v3 with a migration (see the decision file).
- The page: `crates/orvale_game/src/menu/book/profile.rs`, hooked into book.rs (`mod profile;`, a `Tile::Profile` arm,
  and a sprite fallback to `profile_page::icon`). Header, GEAR and ATTRIBUTES panels, gear columns, six skill slots.
- `crates/orvale_core/src/profile_page.rs`: attribute lines per skill (placeholder numbers), the 14 pixel icons, tests.

## Verified
- `cargo test -p orvale_core -p orvale_game -p terrane_app`: all pass (377 core tests, including the migration test
  and the inventory fuzz tests).
- `cargo check --workspace --all-targets`: clean, except an existing float-fallback warning in versions.rs.
- Headless capture `hud_book_profile` under Xvfb (`TERRANE_CAPTURE=preset:hud_book_profile`): the page fits the
  Hearthbook frame and the icons read.

## Not verified
- The hover list on a skill slot: headless capture sends no pointer input, so the tooltip has not been seen.
- The player figure in the preview gap: the frame is drawn, the figure is not wired.
- Gear equipping from the Pack for trinkets (see the decision file).
- Windows and macOS builds: only Linux was built here.

## Next
- Second Pack column for trinkets. Wire the preview figure. Attribute model from Nate (names and values are placeholders).
- Skill attribute subpages (rough for now, per Nate). The skill click opens the Skills page for now.
