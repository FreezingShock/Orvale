# Fletcher's Lodge on the kit (21 Dec 2026)
## Made
- `fletcher.rs` roof, dormer and chimney now come from `building_kit` (`ROOF` Gable, `parts::dormer`, `parts::chimney`). Walls, yard and interior unchanged.
## Verified (and how)
- Cell-for-cell parity against the old hand-built function over x/z -9..9, dy 0..14 (temporary test, removed): only 2 cells differ, both chimney stack blocks that are now mossy stone brick (the kit's weathering). Fletcher tests and `garden_layout` tests pass.
## Not verified
- No snap.sh capture (cloud build not set up here); parity makes the roof identical, the 2 mossy blocks unseen.
## Next
- Convert grower_homestead, weaver, study, cookhouse, barns; then village.
