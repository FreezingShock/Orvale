# Great barn undersides and declutter (20 Dec 2026)

## Made
- `with_undersides` wrapper in `garden_layout/barns.rs`: any empty cell under a roof stair (plank or thatch, dy >= 3) gets the inverted `_top` stair of the same facing. Applied to the great barn and the farm barns, so every roof reads as full from inside.
- Removed barrels (porch, west end, stools), porch bench, stall water troughs and feeders, north bin front boards. Stools became plank stairs facing the table.
- Flower boxes are full planks (a poppy on a bottom slab hovered half a block).

- Second pass: main roof reaches one block further on every side (eave at az 8, rafter ends and hanging lanterns moved out), porch roof and east lean-to eave likewise.
- Interior emptied: no stalls, bins, loft hay or hoist hay; only the hearth end, table, chairs and the gallery remain.
- Surroundings: fenced kitchen garden (carrot, potato, wheat, two water cells) east of the porch, stepped hay stack and loose bales west of it, bale rows along the back wall. The yard rect lies outside the site circle (a bigger circle cut the path network); the farm audit skips tilled cells that a building plants.

- Fix after Nate's comment on s2.png: the underside stairs faced the wrong way (now face inward so the underside climbs smoothly), and the extra drip row dropped a block too far (main az 8 and porch ax 5 now run level with the old eave, closed underneath by top slabs).

- Fix after Nate's comment on side.png: the extra level drip row along the main roof poked out one block too far at its end, so the main eave is back at az 7 and the gable ends run -10..10 (two blocks past the walls on both ends). The porch keeps its wider roof.

## Verified
- `cargo test --release -p orvale_core garden_layout`: 40 pass.
- Headless captures from inside looking up (tools/snap.sh DIM=garden): the roof underside is stepped and full on both slopes. Shots in /mnt/project-files/great-barn2/.

## Not verified
- Not on a real GPU. Farm barn undersides and the lean-to were not looked at closely. Chair facing seen from one angle.

## Next
- Look at the farm barn interior; chimney smoke if Nate wants.
