# 2026-11-30: seabed props draw through `terrane_props`

**Decision.** Rocks and seagrass are fine-voxel props in the `terrane_props` library, instanced per chunk, with distance
bands. `water.rs` no longer builds prop vertices. One fine-voxel path now (audit finding 7, roadmap S11).

**Why a variant library.** The core makes a new shape for every seed, but a library holds a fixed list. `terrane_props::seabed`
builds 24 rock variants and 16 seagrass variants; a placement picks its variant from its seed, so a spot always shows the
same prop. Placement, patches and density are unchanged (`terrane_core::seabed::props`).

**Why `add_scaled`.** `fine::Library::add` ties the cell size to the box (`1 / grid`). A rock is about 2 blocks wide, so it
needs a 32 cell box with 0.1 block cells. `Library::add_scaled(voxels, grid, cell)` keeps tenth-block cells in a bigger box.

**Sway.** Moved from a per-vertex float to a 5 bit weight packed in the high bits of the face byte, computed from height
within the prop (`PropLayer::new_with_sway`). The lean formula is the old one. No new vertex format, no new core type.

**Seagrass height.** Cut about 40%: blades were 14 to 24 voxels (1.4 to 2.4 blocks), now 8 to 14 (0.8 to 1.4). Placement
depth rules are unchanged. Rocks stay at the bigger sizes from PR #33, and the Perlin rock and meadow patches stay.

**Cost.** Props no longer take the sun's shadow map (the old path did). Props beyond 90 blocks are not drawn, and from 40 to
90 blocks they use the half-detail mesh. If shadows on seagrass matter, bind the shadow map in `fine.wgsl`.
