# Islands are domes, not plates

Status: Accepted (6 Dec 2026). Replaces the island rule in `terrain.rs` that set every island top to sea level + 2.

## Decision
- An island is a dome from `terrain::island_rise`: one candidate per `ISLAND_CELL` (224 blocks) cell, chance `ISLAND_CHANCE` (0.45), centre jittered, radius 40 to 80, peak 9 to 21 blocks above the floor. The outline is warped and the hills scale with the dome.
- The island rises from wherever the sea floor is and fades out where the raw ground is at or above sea level + 16. It is added to the height, not set to a level, because a set level made a cliff at every outline.
- A dome lifts only what it rises above `ISLAND_MIN_RISE` (4.5 blocks), which removes the speck islands.
- Beaches come from the existing `shore_profile`, not from a new rule.
- Salts `ISLAND_WARP_X/Z`, `ISLAND_CENTRE_X/Z`, `ISLAND_SIZE`, `ISLAND_PEAK`, `ISLAND_HILLS` (0x5D to 0x64). `ISLAND` (0x5C) now rolls the cell.

## Consequence
- The world changes for every seed out past about 100 blocks from spawn, and coastal land up to 16 blocks above sea changes too. Nothing within 60 blocks of spawn changes (measured on the seed 7 map).
- Spawn-area digests change (see the session log for the new values). Re-baselined in a separate commit.
