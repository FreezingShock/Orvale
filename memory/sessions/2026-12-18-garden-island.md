# Garden: one terraced island, entry on the south edge (18 Dec 2026)

## Made
- Replaced the eight satellites and flat disc with ONE island (radius about 205, border 256): value-noise coast, a bowl at y 64 stepping up to 2 blocks per plot toward the rim, a north rock rim with cliffs and spires (up to about y 120), plots flat per tile, paths take the lower neighbour. Columns now carry `top`.
- Entry on the south edge: `SPAWN` = `RETURN_PORTAL` = [0,68,198], clear 3 around and 12 blocks inward, `FACING` north, notice board beside the pad. Plaza at the centre is gone.
- Floats use only + - * / floor sqrt, so Windows and Mac agree.
- `bin/gardenmap` shades by height.

## Verified
- 15 unit tests (`cargo test --release -p orvale_core garden_layout`): determinism, arrival, clear line, border and height range, step <= 2, one connected island, zones, hooks. Looked at the top-down picture (/mnt/project-files/garden-map/island_topdown_v2.png).

## Not verified
- Not seen in 3D. Memory cost of about 135k columns with deep undersides is unmeasured (same budget as main world to be checked on the PC).

## Next
- Water: rivers, aqueduct, ponds, waterfalls off the edge. Buildings: windmills, barns. Custom hand-shaped trees. Stairs and bridges between terraces.
