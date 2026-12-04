# 2026-11-30: soften voxel side-face shading (thread `claude/project-thread-yqvu93`)

## Made
- `shader.wgsl` `fs_main`: side-face falloff halved, from `0.07 * |n.x| + 0.15 * |n.z|` to
  `0.035 * |n.x| + 0.06 * |n.z|`. That darkening drew a hard dark line along each terrace step.
- `AMBIENT_GROUND` lifted and warmed from (0.36, 0.33, 0.42) to (0.42, 0.38, 0.50). Still blue-purple.
  The darkest lit side now sits near 0.38 per channel, never near black.
- No change to the sun term, the shadow pass or the sky.

## Verified
- `cargo build --release -p terrane_app`: builds.
- `cargo test --release -p terrane_app`: 13 pass.

## Not verified
- The WGSL is compiled only at runtime, when wgpu builds the shader module. The edit is arithmetic on
  existing expressions, but nothing ran on a GPU here.
- Nothing seen on screen. Step edges need a look on the PC.
- Nothing measured.

## Next
1. Nate runs the PC build on a terrace and compares the step edges with the earlier screenshot.
2. If the steps still read as outlines, the next candidate is shadow bias on side faces, not the ambient term.
