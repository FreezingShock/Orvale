# 2026-12-13 Dropped items: 5x cheaper draw

## Made
- Block drops hide the board faces no view can see (`hide_shell_faces`, as held blocks do since #586). Cobble 7,668 -> 1,640 faces.
- Drop model faces are built once per item (`actor::cached_faces`, `Frame::faces_cached`) instead of every frame, each corner
  transformed once, and coplanar same-colour faces sharing a full edge merged.
- `drop_draw_bench` prints a vertex digest.

## Verified (and how)
- `drop_draw_bench` (256 drops, cloud CPU): 20.9 ms -> 4.1 ms a frame, 3.04M -> 0.88M vertices.
- Headless capture hud_drops_plank before/after (/mnt/project-files/item-perf/): blocks solid, no holes; spin angle differs by time so no pixel diff.
- `cargo test --release -p terrane_app`: 381 passed.

## Audited, left as is (fine)
- Held items 0.03-0.15 ms a frame; hotbar 0.015 ms; fences 295 ns a cell; pane lattice 3.6 ms only for a worst-case full chunk.

## Not verified
- Not on a real GPU.

## Next
- Remaining drop cost is CPU vertex streaming (3 heap copies each). GPU instancing of cached drop meshes would remove it.
