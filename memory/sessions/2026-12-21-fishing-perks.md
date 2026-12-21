# Fishing perks (21 Dec 2026)

## Made
- Keen Eye (3), Quick Recast (6), Live Bait (9), Grapple Line (12), Sunken Treasure (15) in `orvale_core::perks`.
- `fishing::{catch_baited, treasure, Line::recast}`, `Creatures::grapple`, `Hud::yank_drops`.

## Verified
- `cargo test --release` for `orvale_core` and `terrane_app`; `orvale_game` builds on Linux.

## Not verified
- Not played; no GPU or Mac run.

## Next
- Farming perks; bonus Reap after the Reap PR merges.
