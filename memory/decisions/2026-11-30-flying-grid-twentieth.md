# Flying animals on a 1/20 grid, library meshes greedy-merged

Status: Decided

Flying animals (birds, bats, butterflies) are authored on a 20-cell grid per block edge (`FLY_GRID` in
`crates/orvale/src/sprites.rs`), a twentieth of a block per cell. Ground templates stay on 10. `Library::add`
already takes a grid per prop, so one library holds both. Each flying animal has two wing poses (`_up`, `_down`);
the game swaps between them to flap.

`terrane_core::fine::Library` now bakes its meshes with `mesh_greedy` (same picture, merged rectangles). The naive
`mesh` stays for tests and the offline sheet.

**Why:** the finer grid gives the flying animals real shape at a small size, and the grid is per prop, so no
engine change is needed to add it. Greedy merging is kept because it is free at draw time and the library is
baked once.

**How to apply:** new small critters that need detail go on `FLY_GRID` (or a new grid) by passing the grid to
`Library::add`. Do not raise the ground templates to 20 without a look check and a vertex budget check. Note that
greedy merging only saves about 7% on these sprites, because the per-voxel brightness jitter in `Canvas::done`
rarely leaves two neighbouring faces the same colour (see PITFALLS). Measured with `spritebench`.
