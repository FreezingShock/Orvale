# Garden barns and silos overhaul (19 Dec 2026)

## Made
- New `garden_layout/barns.rs` owns the great barn, the two farm barns and the two silos (cells and ground). `buildings.rs` only dispatches to it.
- Farm barn: stone/cobble foot, trunk posts, glazed windows, real thatch-stair roof with slab ridge, loft with plank stair, hay hatch and hoist beam, stall, barrels, open door leaves, hitching rails, hay stacks, hay cart.
- Great barn: cross-gabled porch, vented cupola with lantern and vane, gallery lofts over both aisles with stair, bridge and rails, stalls south, hay bins north, tie beams with hanging lanterns, west hoist, east lean-to hay shelter, stone threshing floor.
- Silo: 18 high round tower, cobble foot, trunk hoops, glazed slits, framed door, plinth ring, conical thatch roof with finial lantern, grain inside.

## Verified
- `cargo test --release -p orvale_core garden_layout`: 39 pass (floating-block audit, real block names, doors open).
- Headless captures (tools/snap.sh DIM=garden) before/after in /mnt/project-files/garden-barns/.

## Not verified
- Not seen on a real GPU. Stair facings checked by eye on roofs only; lean-to and cart seen only from above. Great barn interior not inspected closely.

## Next
- Rebase on #1689 (windmill thread edits buildings.rs) once it merges. Check the barn interior on the PC.
