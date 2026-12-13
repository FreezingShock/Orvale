# 2026-12-12 Bow sounds

## Made
- Four `sound::Creature` variants for the player bow (PR #1103 wires them): BowDraw `bow_draw` (wood creak, once per
  stage reached), BowFull `bow_full` (tighter creak plus a thin string whine), ArrowPickup `arrow_pickup`, ArrowThud
  `arrow_thud` (dull hit on a creature). Release stays `bow_shoot`; a block hit stays `arrow_hit`.
- `limit::KEYS` 192 to 200 (creature keys now run 178 to 194).

## Verified (and how)
- `cargo test --release -p orvale_core`: 945 passed. terrane_app and orvale_game check clean.
- sound_preview: 214 sounds, 842 clips, 29.4 MB (was 28.0). Peaks: draw and full 0.14, pickup 0.12, thud 0.43.

## Not verified
- Not heard; WAVs in /mnt/project-files/sound-overhaul/creatures/. Main has unformatted files from other PRs (lint).

## Next
- Bows thread wires them in `bow_frame`. Tune by ear.
