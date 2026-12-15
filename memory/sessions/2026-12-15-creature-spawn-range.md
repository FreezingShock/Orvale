# 2026-12-15 Creature spawn tables and range

## Made
- Biome casts: MapleSpruce deer 45 / hare 25 / fox 60% of the rest (sheep about 12%, was about 27%); Cherry (hare 30, deer 10, fox 15%) and OldGrowth (deer 55, hare 5, fox 30%) now spawn herds (they had none; both added to `grassy`).
- Wider range: SPAWN_RANGE 56 -> 88, DESPAWN 80 -> 120, caps sheep 16, hare/deer 10, HARD_CAP 64, crowd DRAW_FAR 96 -> 128. `TERRANE_MOB_RANGE=0` restores the old ranges and caps.
- Test `every_wild_biome_has_a_sensible_cast`.

## Verified (and how)
- `cargo test --release -p orvale_core` 1123 pass; terrane_app release build compiles (Linux).

## Not verified
- No GPU bench or capture. Cost of 64 creatures (far ones draw the coarse model past 22 blocks) is unmeasured; caps may need trimming.
- Hostile spawns untouched (biome-blind, night surface or dark; caps 6 zombies, 4 skeletons).

## Next
- PC bench of crowd draw with TERRANE_MOB_RANGE=0 vs default; GPU skinning in actor.wgsl for the 10x; a far-visibility cue (outline or minimum size) needs a look check on a GPU.
- Pigs and chickens thread edits `species`; merge order matters.
