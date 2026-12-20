# Great barn undersides and declutter (20 Dec 2026)

## Made
- `with_undersides` wrapper in `garden_layout/barns.rs`: any empty cell under a roof stair (plank or thatch, dy >= 3) gets the inverted `_top` stair of the same facing. Applied to the great barn and the farm barns, so every roof reads as full from inside.
- Removed barrels (porch, west end, stools), porch bench, stall water troughs and feeders, north bin front boards. Stools became plank stairs facing the table.
- Flower boxes are full planks (a poppy on a bottom slab hovered half a block).

## Verified
- `cargo test --release -p orvale_core garden_layout`: 40 pass.
- Headless captures from inside looking up (tools/snap.sh DIM=garden): the roof underside is stepped and full on both slopes. Shots in /mnt/project-files/great-barn2/.

## Not verified
- Not on a real GPU. Farm barn undersides and the lean-to were not looked at closely. Chair facing seen from one angle.

## Next
- Look at the farm barn interior; chimney smoke if Nate wants.
