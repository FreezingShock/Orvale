# 6 Dec 2026: striped ground around spawn

## Made
- Found the cause: flat fake +y faces at chunk tops where a finer ring meets a coarser one (`lod::open_faces`). Removed.
- Seam walls (bit 56, `world::mark_seam_walls`) shade as ground (mode 6, `shader.wgsl fs_main`). Safety net.
- Test `seam_walls_appear_only_where_levels_meet` now also asserts top faces stay closed.
- Capture preset `spawn_top` (straight down over the village from 60 blocks).

## Verified
- Headless lavapipe, seed 2026, `preset:plaza`: stripes gone (before/after in /mnt/project-files/ground-stripes/).
- Toggle checks before the fix: culling, leaves, AO and shadows did not change the stripes. Disabling the top walls did.
- `cargo test --release -p terrane_core` (all green), `cargo test --release -p terrane_app` (182 passed), fmt clean,
  clippy: one warning left in plan.rs (already on main).

## Not verified
- Not seen on a GPU. Lavapipe only. Check `plaza` (seed 2026) and `spawn_top` on the PC.
- Digests not re-recorded. Mesh quads changed near LOD edges, so block digests may still match but mesh digests will not.
- Frame cost: top faces no longer walled, but the padding now reads the chunk above at its level. Not benched.

## Next
- PC check of seed 2026 plaza and spawn_top after merge.
- Height match (coarse top rounding) as its own PR, with digests and bench on the 4-core box, after PC confirms.
