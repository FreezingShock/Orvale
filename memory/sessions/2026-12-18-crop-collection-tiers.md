# Crop collection tiers (18 Dec 2026)
## Made
Per-item tier thresholds and Hearth XP (`tiers_for`, `tier_of`, `hearth_xp_for`), `Reward::FarmingXp` (queued in `Collections`, paid in `farming_xp`), ladders for seven Farming items, hub pages/Hearth XP totals/tier card made per-item.
## Verified
`cargo test -p orvale_core` all pass (new test checks counts and that every recipe reward resolves); release build of orvale_game; headless captures of the material, reward and category pages (/mnt/project-files/crop-collections/).
## Not verified
No GPU run; no scripted `collect` run; old saves keep their claimed tier numbers while the thresholds changed.
## Next
Rice and mutton ladders when those items exist; Garden thread owns garden_rules XP (untouched).
