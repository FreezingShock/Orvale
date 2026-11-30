# Coarse tree cells: leaves win over trunk wood

Status: Decided

## Decision
At levels 1 and 2 (coarse cells of 2 and 4 blocks), a leaf block takes a cell over any trunk or branch
wood in that cell. Wood fills a coarse cell only when no leaf reaches it. Trees still only fill air, so
ground, paving and landmark blocks are never covered. Level 0 is unchanged (it is already block for block).

## Why
At coarse levels the trunk was written first and kept its cell, so a column of wood sat in the middle of a
canopy and leaves around it were lost. Dark trunk blocks showed through the canopy at level 1 in
`treesheet_forest_lod1.png`. Leaves are now the more visible of the two in a coarse cell, so the canopy stays
full and the trunk shows only below the crown.

## Consequences
- Far canopies are a little fuller and rounder than before; the silhouette now matches level 0 more closely
  (checked on the seed 7 forest patch in `treesheet`).
- Trunks inside a canopy are gone at coarse levels. The trunk still shows under the crown and above ground.
- Levels 3 and up (`far_carpet`) are unchanged.

## Revisit when
The leaf cutout pass (roadmap S4) lands. Holes in the canopy will then be drawn at the fine scale and this rule
may need to change.
