# Garden greenhouse (21 Dec 2026)

## Made
- `garden_layout/greenhouse.rs`: a glass greenhouse as a pure function of the site offset (15 wide, 11 deep, door south).
  Stone foot, log posts, glass panes, glazed gable roof with plank-stair eaves and a log ridge, four beds of ripe corn,
  rice, carrots and potatoes on wet tilled dirt, cherry bushes against the back wall, tie beams with hanging lanterns,
  a flagged walk, flower boxes and lantern posts at the door.
- `Kind::Greenhouse` wired into `buildings.rs` (ground, cells, interior check) and the audit and door tests.

## Verified
- `cargo test --release -p orvale_core garden_layout`: 51 passed. `the_greenhouse_is_whole` checks every block name exists,
  the doorway is open, roof stairs face outward and the ridge runs the length.
- Boundary guard passes.

## Not verified
- Never seen in a capture: the site is not placed on the map, so nothing renders it yet.
- No orchard, no fruit trees, no shaking yet.

## Next
- The Garden has no field-free flat ground left (probe found none), so the site comes from the site plan
  (docs/game/GARDEN_SITE_PLAN.md): add `site(Kind::Greenhouse, X, Z, R)` to `BUILDINGS`, then capture three views.
- Orchard: needs apple and pear fruit blocks and items, a shake action, and its own site.
