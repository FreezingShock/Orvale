# Simplify update log cards (17 Dec 2026)

## Made
- Removed the middle row (headline: "Changes not tagged yet", "Patch releases", card names) from the update cards in the launcher and the game's Updates screen.
- Dates now read `December 17th, 2026 4:05am` via `orvale_shell::updates::pretty_date`; the game card also drops the theme name from the caption (the launcher shows it beside the version).

## Verified
- `cargo test -p orvale_shell` date test passes; `cargo check -p orvale_launcher` passes.

## Not verified
- `orvale_game` was not compiled here (no alsa dev package in the container); CI builds it. Neither card was seen running.

## Next
- Look at both cards on a real GPU.

## Follow-up (centring)
- With the middle row gone the text sat high. Launcher: title and caption now sit at +-11 px around the row middle (TITLE_DY 20 -> 11). Game: header row uses `horizontal` (centred) instead of `horizontal_top`. Not seen running; the game crate is checked by CI only.
