# 2026-11-30: offshore foam line boosted

## What changed
- `water.wgsl`: the offshore line (depth-1 cells beside deeper water) now uses a band twice as wide (0.14 share units plus fwidth, against 0.06 for the shore line) and strength 0.9, up from 0.7. Shore line unchanged.

## Why
- PC capture of #62 (coordinator): the shore reads smooth, but the offshore line was not visible from above. The old band was about 0.06 of a cell wide and at 0.7 strength, so it fell between pixels from a distance.

## Verified
- Not yet. Needs `cargo test --release --workspace` and a PC capture.

## Not verified / not done
- The seabed step faces under water (solid faces in `shader.wgsl`) were not given depth fog. That file belongs to the side-face shading thread, so the change was left out to avoid a conflict.
