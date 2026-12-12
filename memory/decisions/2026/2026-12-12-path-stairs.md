# Path stairs on climbing trails
Status: accepted (12 Dec 2026)

Where a trail climbs along one axis (profile slope >= 0.12 per block along it, <= 0.06 across), a path slab becomes a path stair, low front facing downhill, for about one row in three (hash of seed, row and 16-block stretch, so a whole row across the path agrees). Elsewhere it stays a path slab. New stair material "path" (STAIR_BASES, 8 states); `Palette::path_stairs` = bottom stairs facing south, north, east, west. A stair replaces a slab in the same cell, so heights, adjacency and coarse LOD are unchanged.
