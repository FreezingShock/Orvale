---
name: village-ring-road
description: Session 8 Dec 2026: village V2, closed ring road joining every path and any incoming trail.
---
# Session: village overhaul V2 (8 Dec 2026)

## Made
- `RING_R`, `RING_HALF`, `SPOKES` and the ring in `path_edge` (`village.rs`); a coverage test; VILLAGE.md section.

## Verified
- `cargo test --release -p orvale_core --test village` passes. Headless captures on seeds 0, 2, 7 (lavapipe).
- Bench `surface` + `block` over 121x121 (release, 3-run mean): main 18.9/18.8/18.5 ms, this change 18.3/19.2/18.1 ms on seeds 7/2/4. No measurable cost.

## Not verified
- GPU look. How the real world trail meets the ring was not checked on a seed with a visible trail.

## Next
- V3 buttons into the plaza; V4 stair roofs (stairs PR, then Nathan wants porch steps and path stairs too).
