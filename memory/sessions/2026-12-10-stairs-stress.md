# Stairs stress test (10 Dec 2026)

## Made
- Found corner stairs mirrored: inner and outer corners put the step on the wrong side (away from the neighbour's high side). Swapped left/right in `stairs::shape_of`.
- Tests in `stairs.rs`: corners lean toward the neighbour's high side (all facings, inner and outer), chains stay straight, placement facing and half.

## Verified (and how)
- `cargo test -p orvale_core` (unit tests, geometry only).

## Not verified
- No capture grid or TERRANE_INPUT run, no GPU look, lighting and face culling next to slabs untested.
- Placement logic read, not run: top half from underside or upper half of a side face looks right in code.

## Next
- Run TERRANE_STAIR_LAB capture on the PC and compare corners with a roof; test stairs against slabs and full blocks.
