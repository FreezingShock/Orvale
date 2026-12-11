# Session: credits screen, icon-only button, updates icon (7 Dec 2026)

## Made
- `orvale_game/src/menu/credits.rs`: Credits page (Orvale, makers, Terrane engine, font licences), Back returns to its caller.
- `Page::Credits` wired into the pause family, morphs, Esc and the title panorama backdrop.
- Title: an icon-only credits button in the bottom right corner (stone face, lifts on hover, sinks on press).
- Title icons: `draw_icon` takes a centre and a scale; Updates icon redrawn as an arrow lifting off a tray; new
  Scroll icon for credits.
- `docs/workflow/input-scripts/title_credits_icon.input`: click the icon, expect the menu open, shot of the page.

## Verified (and how)
- `cargo fmt --check`, `cargo test --release -p orvale_game` (11 + 2 pass), release build of game and launcher.
- Input script run under xvfb: click opens Credits (PASS), page shot checked for layout.
- Title capture (`preset:title`): icon sits bottom right; Updates icon checked at 3x zoom.

## Not verified
- Not seen on a GPU. Software rendering only.
- Credits Back button click path is not in the script (Esc path shared with other pages).
- Pause screen has no credits entry yet.

## Next
- Pause and Updates screen transitions and press feel (still open).
- More icon-only buttons on pause if Nathan wants them.
