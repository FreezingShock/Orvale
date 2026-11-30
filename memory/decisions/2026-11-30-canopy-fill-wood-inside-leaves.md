# Coarse tree cells: wood inside the canopy becomes leaf

Status: Decided

## Decision
At levels 1 and 2, after leaves take their cells over wood, a wood cell becomes a leaf when it has leaves on
enough of its six sides: three for trunk and branch wood, two for birch (pale, so it is hidden sooner at the edge).
The test reads a copy of the chunk's tree layer, so the order of cells does not matter. Neighbours outside the chunk
are not counted.

## Why
Coarse cells leave small holes where wood sits at the edge of a crown. Trunks under a crown stay visible
(Nathan's trees should look like trunks below the leaves); only wood that sticks into the canopy is hidden.

## Consequences
- Trunk cells below a crown with air on most sides still show. That is the trunk, as at level 0.
- Some pale birch stubs at the crown edge still show, where the birch cell has fewer than two leaf sides.
- Chunk seams: a wood cell next to a leaf in the neighbouring chunk is decided without that leaf, so a seam can
  show one extra trunk cell. The generator stays deterministic and load-order free.
- New leaf blocks (leaf_* from the leaves PR) count as leaves because the test is "not wood and not air".

## Revisit when
Nathan decides how the remaining birch stubs should look, or the leaf cutout pass (roadmap S4) lands.
