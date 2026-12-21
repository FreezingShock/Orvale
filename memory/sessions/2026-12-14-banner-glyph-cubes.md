# Session 2026-12-14: banner glyphs as cubes

## Made
- Glyph on placed banners was a flat decal 0.04 voxel off the cloth, drawn as boxes only 0.004 blocks deep. At range
  the depth buffer could not separate them, so the glyph broke into specks (Nate's screenshots, GPU only).
- Glyph now sits exactly on the cloth face and each pixel run is a cube one voxel deep (`banners::GLYPH_DEPTH`).
  `sign_view::DecalDraw` takes a `depth`; `decal_boxes` sends the five faces not against the cloth (merged runs).
- Same code path for standing and wall banners.

## Verified (and how)
- `cargo test -p orvale_core banner`: 10 banner tests pass.
- `cargo check -p terrane_app` and `cargo build --release -p orvale_game` build (warnings were already there).
- Headless lavapipe capture `preset:door_lab` before and after: /mnt/project-files/banner-glyph-cubes/.

## Not verified
- The specks are a GPU depth issue. The lavapipe "before" capture does NOT show them, so it cannot confirm the fix.
  A PC GPU check is needed.
- Bench: not measured. Five faces per run instead of one; per-frame box building is unchanged.

## Next
- PC GPU check of placed standing and wall banners with a glyph (one job at a time).
