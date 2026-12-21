# Rotatable blocks and the window part (21 Dec 2026, round 2)

## Brief
n/a (tooling; no building changed).

## Made
- `garden_layout/audit_rotate.rs` (own file): every registry block turns correctly under `turn_name`: composition (4 quarter turns = identity, 2 = half turn, South = identity, result is a real block) and "every direction-named block changes".
- The audit found blocks that never turned in a rotated building: trapdoors, fence gates, signs, wall lanterns, wall chains, eight of nine log woods (only `trunk` swapped x/z), and workstations (smoker, blast furnace, loom, lectern, fletching bench, whetwheel, stone saw, cutting board, map table). `rotate.rs::turned` now covers all of them.
- `building_kit::parts::window_set` + `WindowStyle`: glass, frame, sill, lintel, shutters (open trapdoors on the wall side), flower box; test runs all four facings.
- BUILDING.md section 12: the facing-relative rule, the table of what turns, the window part.

## Verified (and how)
- `cargo test --release -p orvale_core garden` and `building_kit`: pass. Nothing seen in a capture; no building uses the new window part or the newly turned names yet.

## Not verified
- `Cell::Hook` cells are not turned (fixed want/fallback strings). Gate leaf-side mapping and trapdoor hinge side were derived from the state docs and tested for self-consistency, not seen in a capture.
- The `_bed` family match would also catch a block named `<x>_bed` that is not a bed (none exist today).

## Next
- Capture a rotated building with a trapdoor, a gate and a loom (e.g. a house facing west).
- A building should call `window_set` instead of hand-placed panes; the kit thread owns conversions.
