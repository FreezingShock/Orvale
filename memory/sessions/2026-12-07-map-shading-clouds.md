# Session: map shading, procedural clouds, map motion (7 Dec 2026, cloud thread)

## Made
- Map shadows are a penumbra, not a hard cut: a shadow is darkest beside the block that casts it and fades with
  distance (`map.rs`, `raster`, `smooth01`). Shadowed colour darkens toward the blue-purple shade by depth, never black.
- Fog clouds are procedural (warped fractal noise, no repeat), sampled on a 33 by 33 grid (#526).
- Fullscreen map unravels on open and folds on close, accepts input while opening (#528).
- Minimap shrinks into its corner when the inventory opens and grows back out when it closes (#529, stacked).
- Right-click menu is in the plate style (#524).

## Verified
- `cargo test --release -p terrane_core`: 211 passed, boundary guard included. Build clean.
- Headless world_map.input, seed 7: the shadows read deeper and the cast edges are soft (compare
  /tmp shots, before and after on the same save).

## Not verified
- Timing. The before and after map logs were on different cold-cache runs, so they do not compare. The shadow loop
  is the same cost as before; the change is only the arithmetic per cell.
- Look on a real display, and whether the blue-purple reads in the shadows on the PC or Mac.

## Next
- Tint shadows with more of the in-game blue-purple (the world's shadow colour), and check a close view.
- Bench the raster with a fixed warm cache (same tiles drawn twice) to get a real before and after.
