# Building kit (21 Dec 2026)
## Made
- `building_kit` (orvale_core): `Gable` roof with eave/drip edge/ridge/undersides/gable-end fill, and parts `window`, `door_frame`, `chimney`, `dormer`. `Piece` is neutral so the village can use it too. `stairs::stair_name` added; `garden_layout::kit::cell` adapts a piece; `mix` moved to the kit.
- BUILDING.md section 11.
## Verified (and how)
- `cargo test --release -p orvale_core building_kit` (9 tests): twin under every stair, one roof surface per column, slopes climb 1 per row, stairs face away from the ridge, gable fill never overlaps the roof, every emitted name is in `BLOCK_NAMES`, parts in all four facings. Run on Linux.
## Not verified
- No building uses it yet, so nothing changed in any capture. Nothing seen running.
## Next
- Convert Garden buildings one PR at a time (fletcher, grower, weaver, study, cookhouse, barns), each with a parity test and tools/snap.sh before/after, then the village `roof_stair`.
