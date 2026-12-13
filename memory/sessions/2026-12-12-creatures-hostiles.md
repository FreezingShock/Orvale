# Creatures part 2: zombies and skeletons (12 Dec 2026)

## Made
- `creatures::hostile`: zombie hunt, swing and way-round; skeleton keep-distance, strafe, draw and shoot; slow wander.
- `creatures::arrow`: real arrows (low-arc aim, half lead, spread, gravity, stick, hit the player's box).
- `creatures::humanoid`: zombie, skeleton and arrow rigs and poses (ember eyes and teal sockets glow).
- `creatures::steer`: shared steering and line of sight; `creatures::fx`: flames and arrow sparks.
- Night and darkness spawning outside 60 blocks, caps 6 and 4, burning at sunrise, body separation.
- App: hits on the player through Ward, Defense and knockback; arrows drawn; creature sounds from #1066, panned with
  falloff; `World::open_sky` and `World::dark` on the collision bits; `/summon zombie|skeleton`.
- Captures `mob_hostiles` (+night), `mob_fight`; script `night_fight.input`; mobbench night-fight row.

## Verified (and how)
- orvale_core creature tests (35) pass, including hunt and hit, way round a wall, keep distance and arrow hits, arrows
  stick and arc, burn in the morning, caps, no hostiles by day or near spawn.
- Headless captures (lavapipe, seed 7) day and night; scripted run: skeleton arrow took 10, zombie swing 8, both burn
  away at noon in the open.
- mobbench night fight 3.1 µs a frame on 4 cores.

## Not verified
- GPU look and real frame rates; how the knockback and the chase feel with a mouse.
- The sounds' levels by ear.
- Darkness spawning (no caves yet).

## Next
- Balance pass on numbers with Nate. Hostiles could drop nothing for now (his pick).
- Lesson: collision chunks of open sky are never sent; a sunlight check must count unsent chunks as air.
