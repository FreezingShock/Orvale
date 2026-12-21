# Weaver's cottage on the kit (21 Dec 2026)
## Made
- `weaver.rs` roof, dormer and chimney come from `building_kit` (`ROOF`, `parts::dormer`, `parts::chimney`). Walls, loom, bed and yard unchanged.
## Verified (and how)
- Temporary cell-for-cell parity test against the old function over x/z -9..9, dy 0..14: only the 2 chimney blocks differ (now mossy). `garden_layout` and `building_kit` tests pass.
## Not verified
- No capture.
## Next
- study, cookhouse, barns; then village.
