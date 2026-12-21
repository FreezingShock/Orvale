# Trails stop where valleys carve under their profile
Status: accepted (13 Dec 2026)

The trail profile follows `base_height` (land before rivers and valleys). Once graded valleys and gullies (#1159 and after) carved far under it, the trail's pull filled them up to the profile: a path on a tall causeway with rock cliffs either side (up to 110 blocks off the natural ground). Now `shape` measures the gap between the carved ground and the profile; past `trail::MAX_RAISE` (2.6) the column is not on the trail (no path, no coarse fade) and the pull fades out over `RAISE_FADE` (2) more blocks. Paths end at a valley and pick up on the far side. River fords (a low causeway a few blocks over the water) are unchanged. Test `trail_causeway.rs`: before the fix 37% of path tiles on seed 7 stood over 4 blocks off the natural ground; after, none.

## Second cause and the real fix (same day)
The gate was a safety net; the deeper bug was that routes are laid out in a warped space (`trail_ground` warped each query by up to 30 blocks), so the profile was measured on ground up to 42 blocks from where the path really is. Now `WorldPlan::new` bakes the warp in (`unwarp`, fixed-point inverse) so `trails` and the index are in real positions, queries no longer warp, and the profile is levelled on `Terrain::trail_ground_height` (carved ground with no trail and no rare landforms, or the water surface at a ford) from a trail-less terrain over the same landmarks. Walkable share of route length is unchanged (23/17/24/15%); plan build +50 ms per seed, columns near trails skip two fbm samples. The gate (`MAX_RAISE`) stays as a cheap net where the pull and the ground still disagree (landmark pads, shore).

## Third change: profile grade 0.25 -> 0.4 (13 Dec, after the PC check of #1219)
Status: accepted.
The PC pictures of high snowy spots showed no trail. Measured on seeds 7/2026/1/42: above height 90 about half of the
route points were cut because the raw carved ground sat more than `CUT_DEVIATION` from the profile, which the 0.25
grade cap could not follow on mountain slopes. Walkable share of route points above 90: seed 7 45/44/32% -> 78/74/70%
(heights 90-115/115-140/140-165) at grade 0.4; 0.5 gave 88/86/86% but broke the one-block adjacency test (2 steps on
seed 2026), 0.45 broke it once on seed 42. 0.4 keeps it at 0. Seed 42 mountains stay about 40% walkable (real cliffs).

## Fourth change: the gate and the pull know about landmarks (13 Dec, PC recheck of #1238)
Status: accepted.
s26_high_a (spawn plateau) and s26_high_b (obelisk apron) showed no trail although the profile was walkable there. The
gate measured |profile - ground| on the ground before the landmarks' pull, but the profile is laid on the ground with
that pull in it, so near a landmark the gap looked like a causeway and the trail was dropped. The gap now uses
`Terrain::landmark_height`, and the trail pull runs after the landmark loop, faded by the strongest landmark weight so
pads stay flat (`village.rs` pad tests). s7_high_b is a real cut: no walkable trail within 25 blocks (cliff slope).
