---
name: village-plaza-inlay
description: Session 8 Dec 2026: village V3, plaza marble inlay and the button avenue paving.
---
# Session: village overhaul V3 (8 Dec 2026)

## Made
- Marble cross and ring inlay in the disc (`ground`), pad rim dashes and flared mouth (`buttons/layout.rs`, `PAD_MOUTH_Z`).

## Verified
- `cargo test --release -p orvale_core` passes. Headless captures seed 0 (lavapipe). Paving only: gen cost unchanged in kind (a few compares per ground cell), not separately benched.

## Not verified
- GPU look. Shrines are still a straight row (rotated shrines would be a bigger change).

## Next
- Engine hook: plan passes trail-crossing bearings to the village for a gate. Then stairs roofs (V4).
