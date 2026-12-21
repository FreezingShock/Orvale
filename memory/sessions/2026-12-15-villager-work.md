# Villagers: work strokes at job blocks (2026-12-15)

## Made
- Job::stroke table, Event::Work, character_fx::chips and smoke, app fx + hit sound per stroke.
- Claims: nearest free Wanderer wins a new block; unreachable claims given up after 4 tries (shunned 90 s).

## Verified
- Tests a_claimed_block_is_worked_at_by_day, a_block_put_down_beside_a_wanderer_is_claimed; villager suite; boundary guard.
- Headless log: in the spawn village all 9 villagers claim house blocks within seconds and walk to them.

## Not verified
- Strokes and claim/change on screen: headless runs are too slow for walks to finish and the title click flaked twice. Needs a real-fps run.

## Next
- Real-fps clip of claim + work (PC); workday schedule (lunch at plaza).
