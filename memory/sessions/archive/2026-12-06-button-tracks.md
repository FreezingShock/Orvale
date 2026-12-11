# Button hub follow-ups: tiers aligned, level tracks

## Made
- Found that #325 (save, Hearthbook Skills page, chimes, tiers, perks, shrine and sidebar) is already on main. The
  roadmap's "open" note for it was stale.
- `buttons/tracks.rs`: grouped stat-row schedule, tier lookup and `next_unlock`, with tests.
- `TIERS` moved to the skill-stats 1c numbers (gain and cost x n, opens at 0/3/8/14). Decision file 2026-12-06.
- `docs/game/BUTTONS.md` updated.

## Verified
- `cargo test --release -p orvale_core`: 327 passed (tracks and tier tests included).
- `cargo fmt --all -- --check`: clean.
- clippy on orvale_core: the warnings left are in `save/codec.rs`, not this PR.

## Not verified
- No build of `orvale_game` in this session. No change to any signature the window uses, only table values.
- Nothing is on screen: no capture, no GPU check. Rows and tiers are not shown on the Skills page yet.

## Next
- Show the row schedule and "opens at level N" on the Hearthbook Skills page (coordinate with the menu-animation thread).
- Decide tier 2 layout and model, since it changes the pad and the digest baseline.
- Playtest the level gates (3, 8, 14).
