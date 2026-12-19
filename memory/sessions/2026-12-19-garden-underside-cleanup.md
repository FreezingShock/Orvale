# Garden underside cleanup (19 Dec)
## Made
- underside.rs: removed hanging willow_log roots (only short moss drips near the coast remain); sharper two-scale stalactite spires (concave tips); palette cut to stone, andesite, dark stone, cobble, mossy cobble, ore, glow, moss (no clay, gravel, calcite).
## Verified
- `cargo test -p orvale_core --lib garden`: 74 passed.
## Not verified
- Not seen rendered; no capture taken. Run tools/snap.sh DIM=garden from below to judge spikiness and palette.
## Next
- Look at the underside from below and tune spire strength.
