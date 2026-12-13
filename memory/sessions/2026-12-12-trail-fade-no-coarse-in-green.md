# Trail fade: no coarse dirt under green biomes (12 Dec 2026)

## Made
- `terrain.rs`: the trail's coarse-dirt fade (Cover::Coarse) now only becomes dirt/coarse_dirt outside Meadow, Forest, Autumn, PineForest and Marsh. There the fade goes path to grass.

## Verified (and how)
- Tally on seed 7, 80x80 around (-100,-100) (temporary test, removed): 578 trail-fade dirt/coarse_dirt columns (9%), 692 path, only 3 forest floor after #1102. So plants_autumn's brown is trail fade, not forest floor.
- `cargo test -p terrane_core --lib` (325) and `cargo test -p orvale_core` (945) pass.

## Not verified
- Not seen running. Cause is inferred from the tally and the shot; the capture seed/pose was not reproduced. The shot's path also looks wider than before; trail width code (trail.rs) was not changed here and I could not trace history (shallow clone).

## Next
- Check plants_autumn on the GPU check. If the path itself is too wide, tune `half_width` in trail.rs.
