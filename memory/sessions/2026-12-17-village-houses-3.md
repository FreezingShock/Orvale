# Village houses round 3 (2026-12-17)
## Made
Banners lowered one block so none hang under roof stairs; door-side lamps skip banner columns; capture presets `house_*` moved to the cross-layout lots (plaza at origin offset), plus `house_miller_out`.
## Verified
cargo test -p orvale_core -p terrane_core passes; read-only audit (PR 1539 file, not committed): no panes beside doors, no banner under stairs, no furnace under stone. Headless captures (seed 7) of chapel, tavern, miller, plaza in /mnt/project-files/village-overhaul/houses/r3/.
## Not verified
Real GPU. One floating roof block at the miller's apex (19,10,-23 from plaza) still reported; logs over door tops are the door lintel.
## Next
Fix the miller apex; presets only show a village when run via a script with `seed 7` and the plaza offset.
