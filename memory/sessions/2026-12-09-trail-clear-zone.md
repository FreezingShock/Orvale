# Trail clear zone for steppe patches (9 Dec 2026)

## Made
- `trail.rs`: `CLEAR` (3 blocks) and `near_path`: true within 3 blocks past a trail's edge.
- `terrain.rs`: `Surface.trail_near`. The steppe and desert coarse-dirt patch cover is left out inside that zone, so the
  grass frames the path. Palette unchanged. Heights unchanged, so the LOD match guard is unchanged.
- `gen.rs`: blank surface gets `trail_near: false`.

## Verified
- `cargo test --release -p terrane_core`: all pass, including `lod_match`.
- Built `orvale_game`, captured `trail_s1` on this build: `/mnt/project-files/paths-natural/clear_after_s1.png`.
  Result: patches now dither in the open ground instead of matching the path. The path is still a broad brown band
  on this view, so the gain is modest.

## Not verified
- GPU look. Other steppe and desert views.

## Next
- The path colour against the open steppe is still close. If that matters, it is a palette decision.
