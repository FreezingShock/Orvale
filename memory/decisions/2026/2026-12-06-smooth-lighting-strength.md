# Smooth lighting: stronger occlusion, on by default, with a toggle

Status: Decided. Follows 2026-12-04-smooth-lighting (the mesher part is unchanged).

## Decisions
- The 4 Dec occlusion was built and on main, but it darkened only the ambient term, down to 0.80 at the deepest crease. Nate could not see it. The shade is now `AO_SHADE` (0.52, 0.49, 0.66): blue-purple, never black, about half the open light at the deepest crease.
- Occlusion also darkens the sun term, at half strength (`sun_occ`), so overhangs and wall bases read in daylight.
- A setting `smooth_lighting` (default on) sits in Settings and under Graphics in the options menu. `TERRANE_AO=off` forces the flat look for an A/B check. It reaches the shader as `Globals::env.z`, so it toggles at once with no remesh.
- The toggle is shader-side only. The mesher still computes occlusion keys, so mesh time and memory are unchanged by the setting. A mesher-side switch would need a remesh on toggle; not done.
