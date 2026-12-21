# Garden crop rules and respawn table (18 Dec 2026)
## Made
- `orvale_core/src/garden_rules.rs`: designer respawn table (`INSTANT_BLOCKS`, `respawn_table(reg)`, unknown names skipped so rows can land before their blocks), per-crop data (`CROP_RULES`: rich-soil growth, soil, Farming XP, hoe bonus, fortune, free replant), helpers `xp_for`, `ticks_per_stage`, `tool_bonus`.
- Crops are never respawn rows; a ripe crop replants at stage 0.
## Verified (how)
- 5 unit tests pass, incl. generated cell comes back with no edit and a player-edited cell never respawns. Boundary guard green.
## Not verified
- Nothing reads the table yet: the break hook and the growth/XP rules are not wired into the worker (worker thread owns that). Numbers are guesses. No capture (no visible change).
## Next
- Wire `respawn_table` into the Garden world's break path; wire `ticks_per_stage` (needs rich_soil block from the blocks thread).
- New crops (pumpkin, melon, berries, sunroot, frostbloom, gilded maize): each needs 8 stage blocks + art; own PR(s).
