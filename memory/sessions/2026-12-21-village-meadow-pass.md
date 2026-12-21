# Village meadow and Garden spawn, second pass (21 Dec 2026)

## Made
- Village meadow ring: `placement` now grows meadow grass and flowers from 41 to 82 blocks from the plaza, worn paths
  carry each road on and loop through the ring, and low turf mounds break up the flat ground.
- Garden entry plaza: smaller north cherries, shorter tall cherry, all four planters moved outward.

## Verified
- `cargo test --release -p orvale_core` (all pass; `garden` tests re-run after the last cherry change).
- Headless captures: village south approach and aerial, Garden spawn.

## Not verified
- No GPU check. The extra meadow plants were not frame-timed.

## Next
- PC captures and frame time of the village from the south and the Garden spawn.
- Chunk rebuilds near crop fields are one per growth step (at most one a second a chunk). Batching growth into
  10 s steps would cut that; not done, as the cost looks small.
