# 2026-12-13 Cloud cache (sky cost audit)

## Made
- `TERRANE_CLOUD_CACHE` (off by default): volumetric and flat clouds kept in an Rgba16Float cube map as one affine
  step per direction (`out = behind * a + rgb`), refreshed 2 faces a frame (5 faces filled; bottom never). Values `1`,
  `<size>`, `<size>x<faces>`. Stars, sun, moon, aurora, rainbow, bolt stay per pixel. Files cloud_cache.rs/.wgsl;
  atmosphere.wgsl `sky_full` split into sky_base / sky_clouds / sky_apply / sky_finish (old path unchanged in maths).
- The cache fill uses jitter 0.5 and twice the march steps (per-texel jitter showed as blotches when magnified).

## Verified (and how)
- Builds; `cargo test -p terrane_app cloud_cache` (config parse, naga validate).
- Lavapipe 1280x800, seed 7, preset sky_clouds, TERRANE_GPU_TIME=1: main 134 -> 39 ms, total 165 -> 127 ms.
  The sky lands in the "props" split (sky draws after the props stamp): 87.5 -> 11.1 ms.
- Captures: cached clouds lose the per-pixel grain of the jittered march; a faint layer ghost on big clouds.
  Sheets /mnt/project-files/sky-cost-audit/. Diff vs off: mean 1.2-2.1/255, p99 13-27.

## Not verified
- Real GPU cost and look (PC queued). Seams at cube face edges at speed of cloud drift. Time jumps (sleep) leave
  stale faces for 3 frames; `invalidate()` exists but is not called yet.

## Next
- Nate picks: smoother cached clouds vs current grain. If yes, default on and call invalidate() on time/seed jumps.
- The fill pass sits outside the timer's buckets; a "clouds" bucket would need gpu_time.rs (lighting thread lane).
