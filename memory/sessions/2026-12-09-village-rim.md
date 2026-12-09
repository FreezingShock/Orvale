# Path to marble transition (9 Dec 2026)

## Made
- Where a road meets the plaza disc, the marble rim now gives way to the road's cobble (`mouth` in `ground`), so the road runs into the plaza with marble edging both sides.
- A cobble apron past the rim (2 blocks, thinning outward by a hash roll) so marble no longer stops against turf or dirt. Nate: "work on this path to marble transition for all".

## Verified
- `cargo test -p orvale_core` passes. Headless captures (lavapipe, seed 7): /mnt/project-files/village-overhaul/v11/.

## Not verified
- Only seed 7 looked at; not benched (rim cells and apron cells call `path_edge` once each); not on GPU. The button pad's own edge and the gate roads were not changed.

## Next
- Houses: stair roofs, slab eaves, doors, furniture; block proposals.
