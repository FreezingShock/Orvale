# 2026-12-20 Garden Weaver's cottage

## Made
- `garden_layout/weaver.rs`: a 9x7 timber-and-stone cottage at (-24, 150), thatch gable roof with inverted undersides, a loom (the Weaver's job block) at the back wall, wool bolts, chest, crafting table, rug, purple bed along the east wall, a lantern on a chain, and a yard with a drying line of dyed wool (doorway kept clear), a lamp post and dye barrels. One `Kind::Weaver` line each in `buildings.rs` (enum, site, ground, cell).
- Weaver post "Maren" (`villagers/garden.rs`, `Role::Weave`): stands at the loom front, potters.
- `sim.rs post_home`: a post villager whose trade has a workstation within 6 blocks holds that block as its claim and the nearest bed within 8 as its bed. So the routine is the village one: work at the loom by day, idle and potter, sleep in the bed at night. Other trades' sibling threads get the same for free if their blocks sit beside their posts.
- PLACEMENT rule 32 (directional blocks audit) and test `directional_blocks_face_the_right_way`.

## Verified (and how)
- `cargo test -p orvale_core` all pass (1434), including the Garden audits (building touches ground, nothing in water, every placed block exists).
- Headless snaps (`DIM=garden tools/snap.sh`) in /mnt/project-files/weaver-cottage/: exterior, doorway, interior with the Weaver standing at the loom, bed.

## Not verified
- Sleep and work animations were not watched over a day cycle; night sleep relies on the existing bed claim path.
- Not run on a real GPU. No path network leads to the door yet (packed earth yard only).

## Next
- Path from the nearest Garden trail to the doorstep; a shop offer set for Maren; a spinning wheel model block.

## Follow-up (same day)
- Doorstep cobble now runs 6 blocks south and meets the Garden's path network at z 160 (the yard is packed path already; probed the zone map).
- Maren's shop: the existing Weaver offers in `villagers/trade.rs` apply to her (trades by job); nothing new needed.
- Test `a_post_holds_the_loom_and_bed_beside_it`. Night: captures at h=1 show the bed empty because a snapshot lasts seconds and she starts at the loom; the sleep walk was not watched. Still unverified.
