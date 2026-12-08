# Seabed rocks and seagrass are fine-voxel props on the prop layer (4 Dec 2026)

Status: Decided

**Decision.** The seabed's rocks and seagrass are drawn by `terrane_props` like plants, not by a pass of their own
in `water.rs`. The water pass's prop pipeline and its shaders are gone.

**Why.** One prop layer does the lighting, shadows, lantern light and underwater fog for every fine-voxel prop.
The seabed pass duplicated that, and it drew every seabed prop with a unique shape, which cannot be instanced.

**How it works.**
- A fixed pool of 12 forms per kind (rock, seagrass), built once from `terrane_core::seabed::shape` with fixed
  seeds. Each prop picks a form from its seed, and gets its own turn, mirror (negative size) and size 0.85 to 1.15.
- A form is a 24 x 24 x 24 box at the usual tenth-block cell, through `Library::add_box`. A rock is about two blocks
  across, so one cell is not enough. The box is the only way to keep the tenth-block voxel size.
- Seabed props are split from plant props by height (at or below `SEA`). They go to a second `PropLayer` with the
  engine's default reach (`SEA_PROP_LOD`, 40 / 90 blocks). Plants keep `PROP_LOD` (28 / 64) and their thinning.
- Props under the sea are not thinned by distance and take the water colour at 12 percent, as the old pass did.

**Not decided.** Frame cost of the extra instances and the longer reach. Headless captures cannot time the GPU, so the
PC measures it (`TERRANE_FRAME_LOG` with `TERRANE_FRAME_LOG_SETTLED=1`, main against this branch).
