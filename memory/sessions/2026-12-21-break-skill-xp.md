# 2026-12-21 Mining and Foraging XP on break

## Made
- Breaking a `MINING_BLOCKS` block gives 2 Mining XP and a log of any wood (felled ones included) 2 Foraging XP
  (`loot::break_xp_skill`, `BREAK_XP`). Wisdom and XP Gain apply through `award_skill_xp`. This was in #1378, which
  never merged; its other parts reached main through #1669 and #1673.

## Verified
- `cargo test -p orvale_core`.

## Not verified
- Not seen running. App crate checked by CI only.

## Next
- Placed blocks give XP too, so place-and-break farms it. Decide with the balance pass.
- `loot::fortune_skill` still matches only the upright oak `Trunk`, so Foraging Fortune misses other logs.
