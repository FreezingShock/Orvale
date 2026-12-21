# Garden greenhouse (21 Dec 2026)

## Made
- `garden_layout/greenhouse.rs`: a glass greenhouse as a pure function of the site offset (15 wide, 11 deep, door south).
  Stone foot, log posts, glass panes, glazed gable roof with plank-stair eaves and a log ridge, four beds of ripe corn,
  rice, carrots and potatoes on wet tilled dirt, cherry bushes against the back wall, tie beams with hanging lanterns,
  a flagged walk, flower boxes and lantern posts at the door.
- Orchard: `garden_layout/orchard.rs` (12 apple and pear trees, three rows of four, centre walk, lantern posts, `Kind::Orchard`),
  `orchard.rs` (fruiting leaf blocks `apple_leaf_fruit`/`pear_leaf_fruit`, apple and pear items with fine-voxel art, foods).
  Right click on a fruiting leaf shakes one fruit down and leaves a plain leaf (`worker.rs`, same path as cherry picks).
- `Kind::Greenhouse` wired into `buildings.rs` (ground, cells, interior check) and the audit and door tests.

## Verified
- `cargo test --release -p orvale_core garden_layout`: 51 passed. `the_greenhouse_is_whole` checks every block name exists,
  the doorway is open, roof stairs face outward and the ridge runs the length.
- Boundary guard passes.

## Not verified
- Never seen in a capture: the site is not placed on the map, so nothing renders it yet.
- Orchard and greenhouse not placed on the map; the shake action and item art never seen running. 
- `cargo test -p orvale_core --lib` 1458 passed; `cargo check -p terrane_app` ok.

## Next
- The Garden has no field-free flat ground left (probe found none), so the site comes from the site plan
  (docs/game/GARDEN_SITE_PLAN.md): add `site(Kind::Greenhouse, X, Z, R)` to `BUILDINGS`, then capture three views.
- Place both from `garden_layout/sites.rs` once PR 1789 merges (greenhouse (54,110) west, orchard (64,84) west); capture with tools/snap_site.sh.
- Shaken leaves become `*_leaf_bare` and bear again after about 20 minutes (`orchard::regrow`, `worker::regrow_fruit`); apple and pear have collection entries and sack slots.
- Switch the greenhouse roof to PR 1782's Gable helper once it merges.

## Placed (later 21 Dec)
- Greenhouse at (54,110) and orchard at (64,84), both facing west, from `garden_layout/sites.rs`. 108 garden tests pass,
  including `audit_buildings.rs`.
- Brief: greenhouse = spruce-and-oak timber frame, stone foot, glass walls and glazed gable roof, ripe beds; orchard = twelve
  apple and pear trees on turf with a flagged centre walk.
- Seen with `tools/snap_site.sh` (contact sheets in /mnt/project-files/greenhouse-orchard/, v4 greenhouse, v2 orchard).
  First captures showed floating roof glass (a ring of roof cells outside the walls) and fruit that vanished into the
  autumn tint; fixed, fruit leaves are now saturated red and gold.
- Still weak: the greenhouse keeps a dark log band over the windows and reads more timber than glass; interior and the
  shake action not seen running; the pear and apple leaves are full cubes, not hanging fruit.
