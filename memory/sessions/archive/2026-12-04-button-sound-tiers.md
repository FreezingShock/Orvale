# Button press sound and tier groundwork (4 Dec 2026)

## Made
- `Sound::Press(i)` (thunk under a per-button pentatonic chime) and `Sound::Refused`, through the voice limiter.
  `limit::KEYS` 64 -> 72.
- `buttons::TIERS`, `buttons::button(skill, tier)`, `Ledger::tier_open`. Only tier 1 stands in the world.

## Verified (and how)
- `cargo test -p orvale` (new press-sound and tier tests).

## Not verified
- Not heard on a real device.

## Next
- Tier 2 row in the world; level tracks for button skills.
