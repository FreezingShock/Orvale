# Ocean gets basins and islands; valleys wait for a flow method

Status: Decided

## Decision
Deep ocean gets basins and islands from low-frequency noise, faded to zero at the shore. Mountain valleys are not
carved from contours of value noise: the result is closed rings. Valleys wait for a flow-based method.

## Why
Contour carving looked artificial on the top-down map. Basins read as real depth without breaking the coast.

## Consequences
- Islands are small. A bigger island field changes the look and needs a decision.
- Valleys stay missing until a flow method is chosen.
