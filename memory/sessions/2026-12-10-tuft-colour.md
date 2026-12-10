# 2026-12-10 Per-tuft leaf shade

## Made
- Each leaf tuft takes its own shade of the leaf colour (0.86-1.08, warmer when lighter, cooler when darker) from the cell hash. No extra quads.

## Verified
- Release build; headless captures col_*.png in /mnt/project-files/bushy-leaves/ (left before #845's crowns, so tree shapes differ).

## Not verified
- GPU look. A tuft right at the camera shows big flat texel squares (col_leaves_edge.png top right); next candidate.
