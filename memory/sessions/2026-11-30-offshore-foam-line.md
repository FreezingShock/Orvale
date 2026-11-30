# 2026-11-30: offshore foam line from the style lab (thread `claude/project-thread-xh97us`)

## Made
- `mesh.rs`: bits 52 to 55 mark the sides where the water beside a cell is one block deeper (water at the
  cell's level and one level below). `water.rs` packs the land mask in the low nibble of the vertex green
  channel and the deeper mask in the high nibble.
- `water.wgsl`: on depth-1 cells, a second thin line runs along each deeper side, at about half strength
  (0.55), as the lab's second line. It takes the same top-face-only rule as the shore line.

## Verified
- `cargo test --release --workspace`: pass, including `a_shallow_cell_knows_its_deeper_sides` and the naga
  validation of `water.wgsl`.

## Not verified
- Nothing seen on screen. The PC capture is the check.
- The lab's line is smooth. On the 1-block grid the offshore line steps where the contour turns, so it may
  read as a staircase on diagonal shores.

## Next
1. Coordinator captures the sea and a lake, then checks the staircase on diagonal shores.
