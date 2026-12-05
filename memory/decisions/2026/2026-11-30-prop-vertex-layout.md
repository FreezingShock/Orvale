# Prop vertex layout: indexed quads, 8-byte vertices, far density

Status: Decided

Props are stored and drawn as indexed quads: four vertices and six u16 indices per quad (`terrane_core::fine::pack`).
A vertex is 8 bytes: position in 1/60 of a block (`QUANT`) and the face direction in four bytes, then the colour
(`rgb`, alpha 255). 60 divides the grids in use (5, 10, 20), so cell corners are exact; other grids round to 1/120.

Far chunks draw the half-detail mesh and every second prop (`plan::far_subset`, the first of each pair kept), so the
far band draws about half the instances. The choice is per prop, so it does not change as the camera moves.

The draw plan (spans, runs, the cost of a frame) lives in `terrane_props::plan` with no GPU, so it is tested and
benched alone. `PropLayer` draws from the same plan.

**Why:** the library's bytes fell to 46% of the old layout (sprites: 1368 KiB to 627 KiB). Far props were the
biggest draw cost, and half of them are enough at distance.

**How to apply:** new prop data goes through `Library::add` and gets the packed layout for free. Do not add per-vertex
data without checking the 8-byte budget. Far density changes what is seen at 40 to 90 blocks: check it with a capture
before judging it.
