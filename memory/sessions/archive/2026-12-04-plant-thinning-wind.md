# 2026-12-04: plant distance thinning and wind

Changed
- fine.wgsl: each prop has a fixed hash of its origin; between 24 and 64 blocks the kept share falls from all to a quarter. A prop leaving shrinks into the ground (height and width) over an eighth of the range instead of blinking, and one coming back grows. Shrunk-away props are moved off screen. THIN_START/THIN_END match PROP_LOD.
- fine.wgsl: wind. The top of a plant leans along a fixed direction by a sum of two sines (position-phased), weighted by height squared, quantised to 1/10 block so it moves in voxel steps. `g.sun.w` now carries the wave clock (the block shader does not read it). Captures use the fixed clock, so wind is a still in captures.
- Per-instance sway (instance buffer origin is now 16 bytes: xyz + sway). `PropLayer::set_sway`, `orvale::sprites::world_sway()`: tall grass, dry grass, wheat, reeds 1.0; flowers 0.8; short grass, ferns 0.55; everything else stiff.
Verified: build, tests, shader parses with naga; plants_autumn/forest render under lavapipe. Not verified: how the thinning and sway read in motion, and their frame cost, on a GPU. PC: run the game near a meadow, walk away and look at the thinning band (24-64 blocks); check sway is gentle.
