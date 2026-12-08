---
name: village-trail-gate
description: Session 8 Dec 2026: trail gate hook (SpawnContent::approaches) and the village gate roads.
---
# Session: village overhaul V2b, trail gate (8 Dec 2026)

## Made
- `SpawnContent::approaches`, `APPROACH_RADIUS` (content.rs), `WorldPlan::trail_bearings` and the call in `with_spawn` (plan.rs).
- Village: `APPROACHES` store, `gate_road` in `path_edge`, `gate_post` in `block`; test; VILLAGE.md section.

## Verified
- `cargo test --release -p terrane_core -p orvale_core` passes (boundary guard too). Headless ground shots at 9 gates on seeds 12, 13, 2026, 7.
- Cost: `with_spawn` +0.3 to 0.9 ms (720 trail lookups); village `surface`+`block` over 121x121 about +10% (19.8/19.9 vs 17.8/18.1 ms).

## Not verified
- GPU look. A trail that bends away after r 34 meets its gate road at an angle.

## Next
- V4 stair roofs, porch steps, slope stairs (stairs PR #693), V6 ground arrival.
