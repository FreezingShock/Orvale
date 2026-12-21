# 2026-12-20 Garden Fletcher's Lodge

## Made
- `garden_layout/fletcher.rs`: a timber lodge (stone plinth, spruce walls, glass, thatch gable roof with an inverted stair under every roof stair), open three-wide doorway, workroom with the real `fletching_bench` (south-facing, north wall), crafting table, chest, barrel, a green bed (north-facing, shapes 6/7) and hanging lanterns. Yard: flagged doorstep, shooting stand with lantern post, straw target (red bullseye, white rings, hay corners and backing), feather drying rack, wood pile. Site (-23,125), r 11 (moved from (-50,182) after the cookhouse and weaver landed).
- Corin (Fletcher) gets his `HOMES` line and his post moved to the bench: work by day, idle/potter, sleep at night.
- Trees keep r+9 clear round the lodge. `building_cell` keeps looking when an overlapping site box returns nothing (the windmill box hid the target).
- Garden senses hold no beds, so a post's own bed is never "gone" (`claims`).

## Rebase note
- Rebuilt onto main after #1738/#1737/#1740 merged (squash left duplicate commits). Site moved to (-23,125): the cookhouse (-66,188) and windmill overlapped the old one, and the new spot is clear of water.

## Verified
- `cargo test -p orvale_core`: 1438 pass, incl. garden audits (ground, water, slopes), `homes_match_the_building`, new `a_post_with_a_bench_and_bed_works_by_day_and_sleeps_at_night`, `fletcher_blocks_face_the_right_way` (bench, bed shapes, every roof stair and its inverted twin).
- Headless captures (tools/snap.sh, DIM=garden): front, side, interior, yard, target. Corin seen at the bench.

## Not verified
- Not seen on a real GPU. Corin's walk to the bed at night and the climb through the doorway were tested on a flat mock world only, not in the Garden.
- Walls raised to 4 high to lighten the roof; the thatch still dominates from the front. A glazed dormer over the door breaks up the thatch.

## Next
- PC check of Corin's day and night loop; look at the lodge from the avenue.
