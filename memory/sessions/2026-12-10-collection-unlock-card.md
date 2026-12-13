# Collection unlock card (10 Dec 2026)

## Made
- `orvale_core::tier_card` (rules, timings, particles, queue, 7 tests), `orvale_game::tier_card` (drawing), `Game` hooks, M and click handling, `collect` and `expect card` script lines, six capture presets, recipe rewards on Cobblestone and Iron Bars, recipe names in the Collections reward text.

## Verified (and how)
- `cargo test --release` for terrane_core, orvale_core, terrane_app, orvale_game: all pass (boundary guard included). Clippy builds.
- Headless captures (lavapipe) of the six presets, and `collection_unlock_card.input`: 6 PASS, including M opening the book on Collections and a click dismissing the card.

## Not verified
- Real GPU, Mac, the feel of the timing at full frame rate. Mouse click swallowing was exercised with the scripted click only.

## Next
- PC GPU look; decide whether tiers should gate recipes; ladders for the other skills; recipe-only toast for single unlocks.
