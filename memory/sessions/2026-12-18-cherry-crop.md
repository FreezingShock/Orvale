# Cherries as a Garden crop
## Made
- Garden: breaking a cherry bush (any stage) replants it young (worker break_block); bushes are Never rows in the respawn table; stage XP 1/2/3/4 (garden_rules::bush_xp); the replant takes one cherry (replanted_on_break covers crops and bushes). Fixed a #1630 slip: the collection count lost one for every block in the Garden, now only replanted ones. Fruit is exempt from the Garden's no-seeds rule (it is the bush's harvest).
- Cherry collection ladder (wheat tiers, hearth xp 4), Farming Sack membership (cherries are farmed here; the Foraging Sack holds logs and saplings).
- Bushes may stand on garden_turf, garden_soil and rich_soil.
- Layout: Plot::Cherry fields in the orchard ring (24% of ring plots, taken from Orchard): rows every 4th, bushes every 3rd, mostly ripe, every stage seen. Farm lab: a bush field and views farm_lab_cherry_field/_close.
## Verified
- orvale_core lib tests incl. layout audits and new cherry tests; release app capture of the lab field, looked at.
## Not verified
- Not seen in the real Garden (no capture entry into the dimension headless); not run on a GPU.
## Next
- Walk a cherry field in the Garden on the PC.
