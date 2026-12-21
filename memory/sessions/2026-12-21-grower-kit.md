# Grower homestead on the kit (21 Dec 2026)
## Made
- `grower_homestead.rs` bunkhouse roof, chimney and front door come from `building_kit` (`ROOF`, `parts::chimney`, `parts::door_frame`). Lean-to, yard, walls and furniture unchanged (the lean-to's flat deck keeps priority over the gable overhang's underside).
- Kit fix: `Gable::at` skips the eave-row twin only where the wall plate is, so it now also adds one past an end wall (was missing; the old hand code had it).
## Verified (and how)
- Temporary cell-for-cell parity test against the old function over x/z -11..11, dy 0..14: only the 2 chimney blocks differ (now mossy). `garden_layout`, `building_kit` and villager garden tests pass.
## Not verified
- No capture. Windows stay full glass blocks (the kit's pane window would change the look).
## Next
- weaver, study, cookhouse, barns; then village.
