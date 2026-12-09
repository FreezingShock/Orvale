# Village well and lampposts (9 Dec 2026)

## Made
- Well rebuilt: square kerb with cut corners (stone, cobble cap), 3x3 pool, two fence posts, gabled tile roof, lantern over the pool. Moved to (-5, 10) so it clears the planter's kerb and the corner post's arm.
- Lampposts step off road paving: `lamp_spots(seed)` moves a post that lands on a road core to the nearest verge cell with clear post and arm (cached per thread by seed and approaches). Plaza lamps stay.
- `state_block` now takes the seed (tests updated).

## Verified
- `cargo test -p orvale_core` passes (incl. lantern/window tests).

## Not verified
- No capture or gen bench yet; not seen running. GPU unchecked.

## Next
- Capture the well and a road lamp; bench `surface`/`block`; then fountain, leaves, market, stray logs, path-to-marble.
