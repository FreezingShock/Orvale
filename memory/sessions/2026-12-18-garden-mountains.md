# Garden mountains and snow (18 Dec 2026)
## Made
- `garden_mountains.rs` (child module of garden_layout): 13 warped, ridged massifs forming one horseshoe range round the island, foothills, snow line with patchy snow, scree and banded rock. Replaces the old `rock_top`.
- `gardenmap` now shades rock by surface, hillshades, and writes a side elevation (2nd arg).
## Verified
- `cargo test -p orvale_core --lib garden_` passes; top-down and side renders in /mnt/project-files/garden-mountains/.
## Not verified
- Not seen in the game on a GPU; the `snow` block look on slopes, walkability of foothills, trees on slopes.
## Next
- Trees/props on the foothills (map thread); underside and water threads blend with the rim.
