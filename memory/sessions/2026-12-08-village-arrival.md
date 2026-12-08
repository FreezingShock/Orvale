---
name: village-arrival
description: Session 8 Dec 2026: village V6, ground-level arrival at the plaza.
---
# Session: village overhaul V6, arrival (8 Dec 2026)

## Made
- `spawn_view` now stands on the west spoke at eye height instead of hovering 14 blocks up; the body test loads the eye's chunk column and checks the body stays on the ground.

## Verified
- `spawn_view_is_clear_and_the_paving_shows_at_every_level` and the body test pass. Headless `preset:spawn` shot, seed 7.

## Not verified
- On a GPU, and how the first seconds feel (load-in, camera settle). Seeds other than 7 only by the sight-line test (1, 2, 7, 99, 2026).
- A camera settle or fade-in was not added.

## Next
- Stair roofs, porch steps, path stairs once the stairs PR lands.
