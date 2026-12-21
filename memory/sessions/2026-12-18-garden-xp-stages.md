# Stage XP, sprout drop, replant deduction
## Made
- garden_rules::xp_for: ripe 4, stage 6 = 3, stage 5 = 2, younger 1 (all crops); CropRules.xp removed.
- Sprout (stage index 0) drops exactly one crop (cereal row 0 now 1 wheat; roots already 1; unripe breaks never get extras).
- garden_rules::after_replant: in the Garden the replant takes one dropped crop (1 -> 0, 5 -> 4); applied to the item drop and the collection count. One subtract, no extra state (hud.auto_replant).
## Verified
- orvale_core lib tests; terrane_app cargo check.
## Not verified
- Not seen running. Grower reaps replant on their own and are not changed.
## Next
- Tell Nate if "stage 1" meant the seedling (index 1), not the sprout.
