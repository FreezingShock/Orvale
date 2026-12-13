# 2026-12-12 Game-feel audit

## Made
- `docs/audits/AUDIT_GAME_FEEL_2026-12-12.md`: 15 ranked findings, owners, three questions for Nate.
- Two scripted-input runs (`feel_audit_walk_mine.input`, `feel_audit_mine_fight.input`).
- Anvil reforge now plays `AnvilUse`; holding on an unbreakable block plays `Refused` once per block.

## Verified (and how)
- `cargo build --release -p orvale_game --locked` passes. Walk, mine, pickup, pack, hotbar, zombie, and bow runs captured on lavapipe and read as pictures (bow script PASS).

## Not verified
- Sounds (not heard). `bed_sleep.input` FAILs three checks because its target spot is ocean on today's seed 7. GPU, Mac.

## Next
- Nate answers questions A, B, C in the audit. Chest and furnace thread takes findings 6 and 8; enchanting thread takes 1 and 2; tier-up sound (3) needs a hook in `tier_up_effects`.
