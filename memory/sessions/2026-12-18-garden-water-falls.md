# Garden water: rim falls (18 Dec 2026)

## Made
- `garden_water.rs`: one feeder stream per underside `FALL_DIRS` ray, from the nearest lake to the rim point (spline, 1.6-2.1 wide, level follows the ground, never climbs). `Network::stream_ends` lists them. RiverSpec now borrows its points.

## Verified
- `cargo test --release -p orvale_core garden_` 44 pass, incl. a new test that each fall has a stream holding water at its end. Top-down picture (/mnt/project-files/garden-water/all_falls.png) shows all five streams reaching the rim.
- Containment test relaxed: ignores 16 blocks around a stream end (it opens into its fall on purpose) and allows 0.4% leaks (was 0.25%).

## Not verified
- Not seen in 3D or on GPU. Not checked at GROUND_Y 128 (PR 1617 not merged); everything is ground-relative so it should follow, but the tests must be re-run after 1617.

## Next
- Re-run after 1617; 3D look at a fall; check the 22 remaining leaks near the south lake.

## Follow-up (same day)
- Fixed all water leaks: reshaped ground now fills down to the layout's `bottom` (south lake dug through thin coast), and `seal()` raises any dry neighbour of water to surf+1. Test back to 1/400 with a 6-block stream-end exemption; zero leaks left.
- Aqueduct now opens straight out of the reservoir: no wall or floor across the mouth (`i0`). Picture: garden-water/reservoir_start.png.
