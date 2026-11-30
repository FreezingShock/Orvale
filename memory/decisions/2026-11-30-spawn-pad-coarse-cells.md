# The spawn plaza is a circular flat pad, and coarse cells take the topmost village block

Status: Decided

The spawn plaza's ground is exactly its own height out to 1.4 radii (56 blocks, `Kind::blend_flat`). The paving
covers the same circle (`terrain::village_top`), so there is no square edge on the ramp. At levels 1 and up the
spawn plaza gives each cell the topmost block its landmark puts anywhere in the cell's cube (`gen::landmark_cell`).
Other landmarks keep one sample at the cell centre.

**Why:** the paving used to stop at a square of 48 blocks, but the ground only flattened to 40, so the corners sat
on the ramp and the plaza read as a sunken square with dirt rims. Single-point sampling at coarse levels dropped
one-block walls and roofs, which left floating fragments and missing houses.

**How to apply:** keep the flat pad and the paving on the same radius (`blend_flat` and `village_top`). If the
village grows past 56 blocks, widen `blend_flat` rather than cutting the paving. A new landmark that needs thin
features at far levels should use `landmark_cell` too, by adding its own arm, not by sampling the centre.
