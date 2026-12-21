# 2026-12-21 The biome card takes turns with level cards and popups

## Made
- The biome banner drew over the Hearth Level card. `biome_entry::Turn` now holds it while a level card, a popup, a menu
  or the Pack is up, folds it away in 0.2 s if one arrives, brings it back if it was not read, and drops it if the
  player has left the biome.
- The block panel slides under the popup stack (it overlapped it), and popups move down with the taller season pill in a Hold.
- Capture preset `top_middle`.

## Verified (and how)
- `cargo test` for `biome_entry`, `terrane_app`, `orvale_game` and the boundary guard.
- `top_middle` on lavapipe (software renderer) at 720p and 1080p: only the level card shows.

## Not verified
- Real GPU, the 0.2 s fold-away in motion, popups over the block panel, the Hold pill, UI scales above default.

## Next
- Look at it in play on the PC.
