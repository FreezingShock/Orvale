# Coarse tree cells: wood with three leaf neighbours becomes leaf

Status: Decided

## Decision
At levels 1 and 2, after leaves take their cells over wood, any wood cell with leaves on at least three of its six
sides becomes a leaf. The test reads a copy of the chunk's tree layer, so the order of cells does not matter.
Neighbours outside the chunk are not counted.

## Why
Coarse cells leave small holes where a trunk sits at the edge of a crown, and the pale birch trunks show through them.
Seed 7 level 1 forest: the dark spots inside the canopy top are mostly gone. The spots at the canopy base and the birch
stubs at the edge remain (see Consequences).

## Consequences
- Trunk cells that sit below a crown and have air on most sides still show. They are the trunk, not a hole, and
  hiding them means changing what a tree looks like from below.
- Birch trunks at a canopy edge still show as pale stubs.
- Chunk seams: a wood cell next to a leaf in the neighbouring chunk is decided without that leaf. A seam can show
  one extra trunk cell. The generator stays deterministic and load-order free.

## Revisit when
Nathan decides how trunk bases under a crown should look, or the leaf cutout pass (roadmap S4) lands.
