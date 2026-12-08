# Lantern light is blocked by walls through an occupancy grid in the shader

Status: Decided

## Decided
- Nate chose "Shader occupancy grid" (4 Dec 2026) over a light-volume flood fill and a shadow map for lanterns.
- Lantern light is tested against the blocks between the lantern and the surface. Each lantern is sampled
  along 8 points on that path. The share of unblocked samples scales its light.
- Occlusion uses the mesher's rule (`terrane_core::mesh::occludes`): air, water, glass and leaves let light through.
- The grid is a 32-block cube of bits centred on the camera, sent in the globals (`occ`, `grid`). It is packed on
  the CPU from the collision bits, and only when the camera moves a 4-block step or a chunk arrives or leaves.
- Surfaces outside the cube count as open, so lanterns past its edge light as they did before.

## Why
- Nate picked it on the decision card. The alternatives were a light-volume flood fill and a shadow test. The grid
  costs a packed 4 KB uniform (a 32-block cube) and up to 8 lookups per lantern per lit fragment. Its cost on the GPU
  and the repack cost on the CPU are not benched yet.

## How to apply
- The sampling start is the centre of the air cell in front of the face. Starting at the exact fragment gave curved
  bands on the cairn. Keep it grid-snapped.
- To reach lanterns farther out, change the size in light_grid.rs and in shader.wgsl together: `SIDE`/`OCC_SIDE`, the
  `256` array length, and the `32u` / `1024u` strides in `occupied()`. The repack cost grows with the cube's volume,
  so bench it first.
