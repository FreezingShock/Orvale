# Village plaza, fountain and gardens overhaul (17 Dec 2026)

## Made
- `village/plaza.rs`: tiered fountain with flowing-water falls, ring walk with benches, axis walks, quarter beds with lamp pillars,
  stone-family paving, four walled side gardens and flower strips along the avenues. Zone grid cached per seed and thread.
- `village.rs`: avenues and arches in stone brick / polished andesite (chain-hung lantern, stair corbels); old planter, bench, rose
  beds, bushes and plaza lampposts removed; eight ring-road lampposts added.
- Tests updated for the new plaza (paving now includes plain stone inside the ring road; lamppost test uses the (18, -12) post).

## Verified (and how)
- `cargo test -p orvale_core`: 1312 passed, 0 failed. New: `the_fountain_water_is_already_settled`, `every_garden_has_walls_lanterns_and_flowers`.
- Headless captures (lavapipe) before and after, day and 22:00: `/mnt/project-files/village-plaza-overhaul/`.

## Not verified
- Real GPU look, and load time (no bench run; the zone grid is cached so the added cost should be small, but not measured).
- Village presets in `capture.rs` aim at the origin; seed 7's plaza is at (-95, 16). Used a capture script instead.

## Next
- In-between spaces past the ring road (pocket squares between houses), a well or pergola nook, door pressure plates (other thread).
- The spout still reads as a solid blue block from far off; a thinner jet needs a fine-voxel water prop.

## Follow-up (same day)
- Benches out a block; wall-top lanterns on the gardens; fence lampposts removed (lamppost shape test dropped, none left on seed 7);
  paved farm-gate approaches. 1313 core tests pass. Captures in after2/.
