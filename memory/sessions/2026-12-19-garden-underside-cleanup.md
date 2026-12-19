# Garden underside cleanup (19 Dec)
## Made
- underside.rs: shallower cone so spires are not clamped at the floor, fewer moss and glow patches; removed hanging willow_log roots (only short moss drips near the coast remain); sharper two-scale stalactite spires (concave tips); palette cut to stone, andesite, dark stone, cobble, mossy cobble, ore, glow, moss (no clay, gravel, calcite).
## Verified
- `cargo test -p orvale_core --lib garden`: 74 passed.
## Not verified
- Captured with tools/snap.sh DIM=garden from below (shots in /mnt/project-files/garden-underside/v2). Lavapipe only, heavy fog; not seen on a real GPU.
## Next
- Look at the underside from below and tune spire strength.
