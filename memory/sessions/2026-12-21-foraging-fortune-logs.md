# 2026-12-21 Foraging Fortune on every log

## Made
- `loot::fortune_skill` covers every log of any wood, standing or lying (it matched only the upright oak `Trunk`).

## Verified
- `cargo test -p orvale_core`.

## Not verified
- Not seen in game.

## Next
- Placed blocks still take Fortune, so placing and re-breaking a log or stone with Fortune over 100 multiplies it.
