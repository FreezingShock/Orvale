# 2026-12-18 Fix the dark dot with a rainbow tail when looking straight down in a dimension

## Made
- Cause: `sky_fog` (atmosphere.wgsl) flattens the view direction (`dir.y = max(dir.y, 0.02) * 0.35`) and takes the fog colour from `sky_color(normalize(dir))`. Looking steeply down, `dir.xz` is almost zero, so the flattened direction's heading swung through every compass point inside a few pixels and, at the exact nadir, pointed straight UP (zenith colour). In the cloud-sea realm the fog is thick even on the ground underfoot (`sub`, `low_mist`), so the zenith blue showed as a dark blue dot with a fan of colours (the sun side vs the far side) on the ground. The home world has almost no fog at that distance, so it never showed there.
- Fix: past about 80 degrees down (`length(dir.xz) < 0.18`) the fog colour blends to the colour for a fixed heading. It blends colours, not directions, so there is no point where it can cancel to zero. A first try that blended the direction vectors moved the dot instead of removing it. Shallower views are bit-identical.

## Verified (and how)
- Headless lavapipe, `DIM=garden tools/snap.sh`: dot at pixel (639, 358) at pitch -90 before, gone after. Six more nadir views (yaws 0, 90, 180, 270, 45, other spot, pitch -87 to -90): no isolated blue outlier near the screen centre. Oblique view: only the bottom, steepest pixels differ. Pictures: `/mnt/project-files/nadir-dot/`.
- The dot did not change with god rays, bloom, post, grade, water, sky half, cloud cache, fog banks, weather or ambient toggles, which is how the fog was found.

## Not verified
- Not seen on a real GPU or on the Mac. Nate's two screenshots (autumn forest and brick pad) match the headless dot, but the exact "circle" he saw may also include shadows. The shadow edges on the brick pad are real tree and tower shadows, not part of this bug.

## Next
- If the PC still shows a circle after this, capture it with `TERRANE_CAPTURE` at the same spot and compare.
