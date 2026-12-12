# 2026-12-12 Perf audit of wind and juicy feedback

## Made
- docs/audits/AUDIT_FEATURES_2026-12-12.md; fine.wgsl calls touch_push once per plant vertex.

## Verified (and how)
- Pixel diff of plants_meadow+push+wind=0.8 before/after the shader edit: identical (PIL getbbox None).
- particles_bench: 0.0035 ms step, 0.069 ms draw at 600 particles.
- Lavapipe A/B (TERRANE_WIND on vs off): about 5% slower on, noisy.

## Not verified
- Any GPU cost on a real GPU; weather, ambient life, camera, pickup, drops, LOD cap, crit glow, watershed not merged yet.

## Next
- PC job: wind off vs on (meadow, forest, spawn). Audit each remaining PR as it merges.

## Second pass
- Ambient life, pickups, drops, LOD cap, crit glow audited by diff and bench (ambient_real_ground_bench: 0.012 ms/frame). All fine. Camera feel, weather, watershed still open.

## Third and fourth pass
- Deep water #1126: parbench 7 4 medians 1.67 s vs 1.70 s, no regression.
- Weather #1123: rain grid repacked fully (0.4 ms) on every chunk arrival under it; now repacks only the changed chunk columns (test proves same output). GPU rain cost not measured (PC job).
