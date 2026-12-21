# Block light on stairs and panes (21 Dec 2026)

## Made
- Shaped faces (stairs, walls and other box shapes, panes) now bake block light per corner (`mesh::shape_light`).
  They were meshed with light 0, so they stayed dark beside lanterns. A face on the cell edge reads the neighbour
  cell; a tread or riser reads its own cell.

## Verified
- `cargo test --release -p terrane_app` (435 passed), including two new tests: edge and inner faces, and no light
  through a solid cell. `cargo clippy -p terrane_core` clean.
- Cloud captures (software Vulkan), seed 7, before and after: the village archway, day rain and night.

## Not verified
- Real GPU look and frame cost. Poses (seed 7, `tools/snap.sh`):
  `arch -76 59.6 16.5 at -70.5 63 16.5 h=12 wx=rain` and `arch_night -76 59.6 16.5 at -70.5 63 16.5 h=22`.

## Next
- GPU check of the two poses.
