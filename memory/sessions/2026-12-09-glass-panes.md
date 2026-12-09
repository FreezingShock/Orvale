# Session: glass panes (9 Dec 2026)

## Made
- One new block, `glass_pane` (last id of the table, after the stairs). Model prop, not solid, walkable.
- `orvale_core/src/panes.rs`: a centre strip plus an arm toward each neighbour that is a pane or a solid cube
  (the fence rule). Each strip and arm has a top and a bottom row. A row is frame colour only where no pane stands
  above or below; otherwise it is glass, so stacks join with no seam and no frame between panes.
- Sprites: 25 (5 segments x body, top frame, top glass, bottom frame, bottom glass), on the 16 grid.
- Recipe: 6 glass to 16 panes (2x2 grid, Carpentry category). Creative lists it automatically (item state).
- Item icon: post with an arm either side, built from the same voxels.
- Wiring: `models::register` (model group), `ground::placed_more` (props), `sprites::all`, `item_look`.

## Verified (how)
- `cargo test -p orvale_core -p terrane_core`: 672 + engine tests pass (includes the boundary guard).
- `panes` unit tests (7): lone post, arms join panes and cubes, air gives no arm, stacked pane has glass rows
  where it joins, 3-stack frame only at the ends, sprites fit the grid, cell cost max 15 pieces.
- `cargo build -p orvale_game` builds on Linux.
- `cargo fmt --all -- --check` passes.

## Not verified
- GPU look (Nate's PC) and the Mac build. Not run here.
- Capture preset, 3-high stack capture and scripted placement check: NOT done.
- Timing bench against fences: NOT done. Prop count per cell is the only cost number: a pane cell draws up to 15
  pieces against 9 for a fence.
- Glass is drawn opaque (the glass art base colour). Real transparency is not done.
- Panes do not block walking (no collider). That is a decision; say if panes should block like fences.

## Next
- Lab and capture preset (`glass_pane_lab`) with a 3-high stack; scripted placement check; timing bench vs fences.
- Village windows use panes later (that thread owns village files).
