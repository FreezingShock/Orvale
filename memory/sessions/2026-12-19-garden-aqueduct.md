# Garden aqueduct rework (19 Dec 2026)

## Made
- `garden_water.rs::aqueduct`: new cross-section. Channel is two deep on a three-course floor; a one-block walkway on each side level with the water; a parapet (course + slab cap, posts and lanterns every 7 samples, taller posts at every weir and both ends); a two-step cornice under the deck (slab_top at surf-5 and surf-4); piers stand on a two-course grey-stone plinth and arch soffits are a dressed-stone ring; a sluice lintel over the reservoir mouth.
- Uneven drops (`AQ_DROPS`: 2, 3, 2, 3 blocks at samples 34/76/110/148) instead of a 2-block step every 52.
- `seal()`: carved-air stamps no longer count as holding water in, and plugs go last (found by the settle test when a 3-block fall leaked over a lower walkway).

## Round 2
- Piers are two pillars with the middle open and a crossbeam tie (airier where the viaduct stands clear of the mountain); boulders (stone, andesite) in the orchard lake round the spill and along the reservoir shallows, never beside a fall.
- Not done: weir stairs (a fall's sides are plugged up to its top by `seal`, so stepped walkways need a different approach).

## Verified
- `cargo test --release -p orvale_core garden_` passes (74), including `generated_water_is_settled`.
- Headless snap.sh captures (viaduct side, top, from below, mouth, spill) in /mnt/project-files/garden-aqueduct/.

## Not verified
- Not seen on a real GPU. Walkway steps down in one cliff at each weir (no stairs), so walking upstream needs a jump. Reservoir shore and the spill's plunge pool (rocks) not reworked. Mac build not run here.

## Next
- Stairs at weirs, plunge-pool rocks at the spill, reservoir rim detailing.
