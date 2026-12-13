# 12 Dec 2026: ambient life

## Made
- `orvale_core/src/ambient_life.rs`: five kinds of small living things drawn as particle cubes and streaks (the one particle system, `terrane_core::particles`), rebuilt each frame into its own pool, so it never pushes out combat or water particles.
  - Fireflies at dusk and night (fade in 18:20 to 19:50, out 04:35 to 05:55): meadow, marsh, forest, a few in steppe, pine and autumn woods. None in winter, few in autumn, none in rain or underwater.
  - Falling leaves under trees: spawn at crown height where the tree share is high, sway and tumble down, lie 2.5 s. Orange, red, gold in autumn and in the Autumn biome; the biome's grass colour in spring and summer; muted brown in winter; dark green needles in pine woods. Most in autumn.
  - Sun motes by day: more under foliage, more with a low sun (morning, evening), fewer in rain.
  - Butterflies by day in spring and summer (meadow first). Birds by day (all seasons, fewer in winter): sit, hop and peck, and fly off flapping when the player walks near (3.2 blocks) or runs (9 blocks).
- Glue in `terrane_app/src/app/character.rs` (`ambient_life`), drawn beside the water particles. Toggles: `TERRANE_AMBIENT=off|0..1`, `TERRANE_AMBIENT_RANGE`, `TERRANE_AMBIENT_LOG`.
- Drift comes from the real wind (`Wind::pack`, #1113): direction and strength. Fireflies have a soft glow: `Frame::halo`, a camera-facing round fade (the shadow blob's shader kind) in the firefly's colour, with a small lit core.
- Caps: 34 fireflies, 34 leaves, 38 motes, 8 butterflies, 5 birds. About 70 cubes in a busy dusk meadow, never above about 330.
- 6 unit tests (season, biome, rain, scatter, determinism, caps).

## Verified (and how)
- `cargo test --release -p orvale_core --lib ambient_life`: 6 pass. `cargo test -p terrane_core --test boundaries`: pass. `cargo build --release -p orvale_game --locked`: builds on Linux.
- Bench (`ambient_bench`, 4-core cloud box, measured): 5 us per update with 40 critters and 69 cubes. Ground lookups: one per spawn plus one per critter every half second (about 100 a second at a full population); not timed against the real terrain.
- Headless captures (lavapipe, seeds 7, 2026, 1) in /mnt/project-files/ambient-life/: flying birds with flapping wings, butterflies, fireflies at 21:30, a falling leaf in the autumn wood. Captures use `TERRANE_AMBIENT_RANGE=0.45` to bring the creatures close.

## Not verified
- Not seen on a real GPU or running live. The glow is a soft alpha disc (not additive), so it looks right on dark ground but is faint on bright ground. Judge on the PC.
- Rain: `Scene::rain` is false everywhere until the weather work lands; wire it then.
- Sun motes are placed by foliage nearby and the sun's height, not from the real shadow map, so they float near trees rather than in measured light shafts.
- Leaves spawn from a tree-density guess at crown height, not from real leaf blocks, so a few can start in open air above a tree. Critters land on the terrain height, so they ignore buildings.
- Frame cost on the PC (fps before and after) not measured.

## Next
- PC run: fps with `TERRANE_AMBIENT=off` against on at dusk in a meadow, and a look at the five effects.
- Real wind and rain when the weather and plants threads land.
- A settings slider (Effects) for the density; today it is env only.

## Follow-up (PC check found it too faint; PC cost was within 0.1 ms)
- Cause: (measured with `TERRANE_AMBIENT_LOG`) populations were there (10 butterflies, 5 birds in the forest morning) but spawned all round the player, 5 to 24 blocks out, and the steppe fit for fireflies, butterflies and birds was low, so only 3 fireflies stood in the steppe night. Out of view or tiny.
- Fix: two in three spawns go in front within about 43 degrees of the look direction (`Scene::yaw`); rings pulled in (birds 6 to 18, butterflies 3.5 to 15, fireflies 2.5 to 15); caps 60 fireflies, 12 butterflies, 8 birds; steppe, forest, autumn and pine fit raised; fireflies brighter (core 0.075 to 0.115, halo 0.34 to 0.54 blocks, strength 0.75).
- Captures before and after in /mnt/project-files/ambient-life/ba_*.png (top before, bottom after). Not seen on the PC. The glow quad can show a hard edge where it meets terrain (depth test).

## Follow-up 2 (PC recheck after #1132: glow blob near the eye, few day creatures)
- `Frame::halo` caps the glow's size (radius at most 0.04 x distance + 0.08) and fades it inside 2 blocks, so a near firefly is no longer a big blob.
- Birds draw 1.5x bigger, butterfly wings 1.5x bigger; caps 18 butterflies, 10 birds; rings pulled in (butterflies 2.5 to 11, birds 5 to 14); four in five spawns in front.
- Headless captures (lavapipe) in ambient-life/ba2_*.png (top before, bottom after). Not seen on the PC.

## Follow-up 3: why the PC showed almost nothing by day
- Cause (found by reading the code, then checked by log): a capture run that moves to a far pose cleared the crowd, but only an empty crowd got the 14 s warm start, and after a clear the first frame spawns one critter, so the crowd was never empty again. Spawning is one critter per kind per 0.18 s of game time, so a fast PC (60+ frames a second, shots a few frames after the move) had run well under a second of it, while the slow headless frames (up to 0.1 s of game time each) had run many seconds. Not biome, season or size.
- Fix: `Life::jumped(eye)` clears the crowd on a first look or a jump of over 40 blocks; a capture run answers it with `prewarm` (14 s), so the first frame after any pose already has a full crowd. Unit test `a_jump_asks_for_a_warm_start`.
- Presets for the PC: `ambient_day` (steppe, seed 1, summer 10:30), `ambient_forest_day` (seed 2026, summer 10:00), `ambient_night` (steppe, summer 22:00). Add `+h=` to change the hour. No wait is needed; a shot on the first frame shows the crowd. The old night meadow pose sat inside a tree; these poses stand on open ground.
- Verified headless: the log shows a full crowd on the first frame after each pose.

## Follow-up 4: PC live-play shots still showed almost no day creatures
- Reproduced with a scripted run (seed 7, autumn start, /tp to a pine forest, noon): 0 butterflies and 3 to 5 ground birds, hidden by trees and looking up at the sky. The PC shots (autumn start, summer 6:54 to 6:57 AM) were also before 8 AM, when butterflies were off by rule. Autumn gave butterflies only 0.3, pine forest none.
- Fix: butterflies from 7:00, autumn 0.6; four in ten birds now glide overhead in slow circles (3.5 to 7.5 blocks up, never land, a runner does not scare them), so something always crosses the sky. Tests: `some_birds_glide_overhead_and_stay_up`.
- Headless shot `ambient_day+h=7.2` shows three gliders against the sky. Live-play (non-capture) timing still depends on spawn time: a script that shoots within about 2 s of a teleport sees a thinner crowd than a capture preset.
