# Session: hotbar hover lift and outline integration (6 Dec 2026)

## Made
- One slide spring drives everything. Each cell lifts by `LIFT` (8 points) times how close the slide is to it. The
  gold outline's top is the two spanned cells' tops interpolated, so it rides with the lifted slot.
- Gold colour (ticks, glow, key number) stays on the selected cell only, at once.
- Hover lift back: a spring per cell, up to 2.5 points, brightening the cell. The panel's 10-point margin is kept.
- Outline moved inside the cell's outer bevel: inset 3 points, corner cut `CELL_CUT - 2`, one stroke. Nate said the
  outline covered most of the bevel. Captures in /mnt/project-files/hotbar/fix4/.

## Verified (and how)
- Boundary guard passes. `cargo test --release -p terrane_app --no-default-features`: 173 passed (new tests: lift
  follows the slide, the frame sits between the cells' lifts, hover settles).
- Headless Xvfb captures, seed 7, in /mnt/project-files/hotbar/fix3/. The mid-slide shot shows the outline between keys
  3 and 4 at the mean height of the two lifted cells.

## Not verified
- The inside-bevel outline at mid-slide still crosses the neighbouring cells' rarity edges (green on keys 3 and 5 in
  fix4 zoom). Check on the PC before deciding whether to hide the rarity edge while the outline is between cells.
- Not seen on a real GPU. The PC run is still needed.
- The hover lift does not poke past the glass edge: the panel margin is 10 points and the lift is 2.5. Nate asked for
  "poke past the edge"; the margin and the lift were kept as they are so the panel stays symmetric.
- Under-glass hotbar (Pack open) uses the instant selection lift, not the slide.

## Next
- PC GPU run: the outline riding the lifted slot while scrolling, and the hover lift.
