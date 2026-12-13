# 2026-12-13 Talisman recipes, drop hook, Horn and Skep

## Made
- Recipes for every talisman (only 12 of 82 had one). Rank I: a theme material, gem dust (sigils: a flower or stone, gem dust, cobble). Rank II adds a gold ingot, rank III a glow steel ingot. Recipes are material-only (the crafting grid takes no gear), so ranks II and III are not "lower rank + materials"; each family's theme material is unique, and a test already forbids duplicate ingredient sets.
- `talisman::drop_pool(creature_level)`: hook for the bestiary's level-gated drops (rank II from level 10, III from 25; sigils and crests are crafted only). Not called yet.
- Two more families with models: War Horn (Strength, Attack Speed, Crit Damage, Combat Wisdom) and Skep (Farming Fortune, Farming Wisdom, Regeneration).

## Verified
- `cargo test -p orvale_core --lib` (1006 pass), including the recipe source, category and uniqueness checks. Models seen only in a CPU voxel preview.

## Not verified
- App build (not compilable in the cloud container), in-game look, whether the recipe book lists 80 new recipes sensibly.

## Next
- Call `drop_pool` when the bestiary drops exist; per-skill families for Foraging, Mining, Fishing; Nate to tune numbers.
