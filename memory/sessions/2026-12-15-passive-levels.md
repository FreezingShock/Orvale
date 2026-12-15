# Session 15 Dec 2026: passive creature levels

## Made
- `level::Scale::passive`: health +2% a level, XP +3% a level, drops +0.5% a level (`DROP_PER_LEVEL`). `Scale.drops` is new (1 for hostiles).
- Every creature takes a level: `set_level` clamps for all kinds; spawns roll the level by distance from the origin.
- Passive drops: `drops::fortune_count` / `drops::fortune` (Fortune-style: whole part guaranteed, fraction is a chance). Wool too. Only when `scale.drops != 1`, so Lv. 1 draws nothing extra.
- Nameplates show the level tag for passives. `/summon <creature> [n] [lv]` respects the level for every kind.
- Preset `mob_levels_passive` (sheep Lv 1, hare Lv 24, deer Lv 51, fox Lv 88). Shot: /mnt/project-files/passive-levels/mob_levels_passive.png.
- Docs: CREATURES.md Levels section.

## Verified (how)
- `cargo test -p orvale_core`: 1115 passed (new: passive_creatures_take_levels_and_grow_health_xp_and_drops, passive_drops_average_the_level_multiplier).
- Changed three old assertions to the new rule: a fox drop test sets Lv 1 first; passive sheep no longer stuck at Lv 1; `set_level` on a passive now sets it.
- `cargo build --release -p orvale_game` ok; headless lavapipe capture of mob_levels_passive.

## Not verified
- No GPU or Mac run. Nameplate tags shown on lavapipe only.
- The XP/drops feel at high levels is untested in play.
- No spawn eggs exist in the repo; the spec's spawn-egg item is a no-op.

## Next
- Play-test passive drops at Lv 50+ on the PC.
