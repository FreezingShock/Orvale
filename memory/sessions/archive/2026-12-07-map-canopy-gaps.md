# Map: white gaps under canopies (2026-12-07)

## Made
- Cause: #558 removed the foliage south face. A lifted canopy column then left the strip of ground under it undrawn, and undrawn pixels fall back to cloud, so the gaps showed lavender or white.
- Fix: a lifted foliage column fills that strip in a dim understory colour (leaf colour darkened and mixed with the shade) before its top face is drawn.
- Test: `a_tall_canopy_lifts_a_little_and_draws_no_wall` now also checks the understory is drawn, not cloud.

## Verified (and how)
- `cargo test --release -p terrane_core --lib map`: 14 passed.
- Headless capture, `docs/workflow/input-scripts/world_map.input`, seed 7, fullscreen zoomed in on the forest near spawn. Before (main with #558): lavender gaps. After: dark canopy with understory. Pictures in /mnt/project-files/map-canopy-gaps/.

## Not verified
- PC or Mac look. Headless only.

## Follow-up (Nate's pinned comment)
- The first fill was a dark tint of the canopy colour, which ran from canopy to ground and read as a block column. Nate: "it shows the blocks going all the way down to the ground".
- Fix 2: the understory takes the shaded colour of the open ground beside the tree (first known non-tree, dry neighbour), not a tint of the canopy.
- Trunks now count as tree (`terrane_core::block::is_tree`): no south wall and the same lift cap.
- Captures: /mnt/project-files/map-canopy-gaps/pinned_before_after.png (left: first fill, right: ground fill). Headless only.
