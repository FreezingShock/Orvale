# Menu revamp, part 2: title, options, worlds, new world, updates, credits

## Made
- Title: Play, Options, then Updates and Quit sharing the last row. Four rows ran off the bottom at 1280x720. Play and
  Options keep their places, so the scripts that click them still work. Logo, wordmark and tagline are untouched.
- Options: choices sit against the right edge and wrap under the label at full size. The ten frame caps used to shrink to
  12 pt, run past the panel and push the switches below them out of sight. The mark slides to the chosen one, and the tab
  plate slides to the chosen tab (0.14 s each). Unchosen choices went from STONE to FAINT. Slider ticks moved under the rail.
- Updates: milestones are flat blocks with their accent down the left. The glass sheets ran out under the panel and Back.
  The whole header row folds a milestone, with a chevron that turns.
- Worlds: the list fits the window (5 worlds at 720p, 4 before), scrolls with the shared bar, says when a world was last
  played first, and lifts the dark blue glyphs until they read. New World: colour swatches across the full width.
- Credits: three groups; each font is shown in its own letters. New capture preset `credits`.
- Shared: `look::section`, `icons::lead_button`, `icons::lead_pair`.

## Verified (and how)
- Captures at 1280x720 of every page, and the title and worlds at 1920x1080, looked at.
- `title_menus.input` headless on lavapipe: tabs, a frame cap, a switch and the fold all took their click (by eye).
- Tests: terrane_app, orvale_game and the terrane_core boundary test pass.

## Not verified
- The feel of the sliding marks and the frame times on a real GPU.

## Next
- Part 3: Pack, Hearthbook, block menus. Then the Oathblade colours (`brand/STYLE.md`) through every menu and the Codex.
