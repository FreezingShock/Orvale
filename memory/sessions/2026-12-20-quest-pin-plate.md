# Pinned quest stays on the sidebar plate (20 Dec 2026)

## Made
- `quests_shown` now keeps a pinned quest as a candidate in any state (done or locked), not only Active; the first-open fallback is the first Active candidate. Before, a pinned quest that was not Active vanished and left only the fallback (or nothing).
- Tests: pin + rising taken errand shows two rows; a done or locked pin stays on the plate.

## Verified
- orvale_game 44 and orvale_core 1438 lib tests pass. Headless run (pin seed_money, give corn): pin row shows.

## Not verified
- The PC case itself (cause inferred: the pinned quest was not Active there; I could not reproduce the vanishing QUESTS section headless). Real GPU look.

## Next
- PC rerun of the pin + corn script on the new main.
