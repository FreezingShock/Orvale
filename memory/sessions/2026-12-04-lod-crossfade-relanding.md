# 2026-12-04: LOD crossfade re-landed with the radius floor (PR #148)

## Made
- Ring radius raised to at least 6 (`lod::MIN_RADIUS`, in `select`, `Hold::select` and `bounds`). Fixes the full-screen dither at view distance 2.
- Six ring slots (`RING_SLOTS = 6`), shaders use `RINGS`. Test: `shaders_declare_the_ring_slots`.
- `TERRANE_CROSSFADE=off` sends zero ring boxes (diagnostic).
- Leaves take no crossfade (`fs_leaf`).
- Merged main (#150 lamps/env, #168/#171 mesher) into the branch. Ring boxes come before `lamps` and `env` in `Globals`. `water.wgsl` declares up to `rings`.

## Verified
- `cargo test --release -p terrane_core` and `-p terrane_app`: pass (127 core, 72 app).
- Headless (Xvfb, lavapipe): plaza at view 2 is clean. Far views (sea_high, ring_band) are clean at a glance after the merge.
- Partition test: each fragment is drawn exactly once at radius 6, from 200 camera spots.

## Not verified
- Not seen on the PC. Round 4 is needed: plaza, forest distance, sea_high, dwarf_run.
- Band dither on far hills and water is still a question. Fog fade of the dither was tried (it leaves pale seams) and was reverted.
- Pop-in of props and actors was not checked.
- Bench after the merge not re-run.
