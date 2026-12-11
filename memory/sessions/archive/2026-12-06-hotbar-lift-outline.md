# Session: hotbar hover lift and outline integration (6 Dec 2026)

## Made
- One slide spring drives everything. Each cell lifts by `LIFT` (8 points) times how close the slide is to it. The
  gold outline's top is the two spanned cells' tops interpolated, so it rides with the lifted slot.
- Gold colour (ticks, glow, key number) stays on the selected cell only, at once.
- Hover lift back: a spring per cell, up to 2.5 points, brightening the cell. The panel's 10-point margin is kept.
- Selected slot lift is now `PANEL_PAD_Y + 4` (14 points), so the lifted slot breaks the glass top edge by 4 points.
  Margins stay equal above and below.
- Rarity edges fade out while the slide passes over a cell (`edge_alpha`: full on arrival, gone a fifth of a key away),
  so the gold outline is not fighting green and blue edges mid-slide.
- Outline moved inside the cell's outer bevel: inset 3 points, corner cut `CELL_CUT - 2`, one stroke. Nate said the
  outline covered most of the bevel. Captures in /mnt/project-files/hotbar/fix4/.

## Verified (and how)
- Boundary guard passes. `cargo test --release -p terrane_app --no-default-features`: 173 passed (new tests: lift
  follows the slide, the frame sits between the cells' lifts, hover settles).
- Headless Xvfb captures, seed 7, in /mnt/project-files/hotbar/fix3/. The mid-slide shot shows the outline between keys
  3 and 4 at the mean height of the two lifted cells.

## Not verified
- Not seen on a real GPU. The PC run is still needed.
- The 2.5-point hover lift stays inside the 10-point glass margin. Only the selected slot breaks the top edge. A hover
  poke would need a margin under 2.5 points, which would undo the padding Nate asked for.
- Under-glass hotbar (Pack open) uses the instant selection lift, not the slide.

## Next
- PC GPU run: the outline riding the lifted slot while scrolling, and the hover lift.
