# Sky, day-night cycle and seasons

Status: Decided (Nathan, 3 Dec 2026, in the "Build dynamic sky, day-night and seasons" thread)

## Decisions
- One world-wide season clock: Spring, Summer, Autumn, Winter, 24 days each. Walking never changes the season (Decided)
- A new world starts on Autumn day 1 at 8:30 AM, so the first sight is the autumn village; the village then follows the season (Decided)
- A day lasts 24 real minutes (`orvale::seasons::calendar`). The clock stops while the menus are open (Decided, easy to change)
- Seasons fully recolour green grass (meadow, forest, pine wood, marsh) and oak and birch leaves only. The autumn wood, steppe grass, wheat, worn village grass and pine/willow needles keep their colours but take snow in winter. Desert, beach, palms and stone never change (Decided; Nathan asked for green grass and oak/birch, the snow-only group is Claude's reading so winter shows at the spawn)
- Lighting shifts subtly: summer sun 12% brighter, winter 8% dimmer; winter has more overcast days, snow cover, falling snow and stronger aurora (Decided)
- The sky is procedural: gradient sky, hashed stars with a power-law brightness, constellations from the seed, a galaxy band, aurora curtains, a phased moon, two raymarched cloud slabs plus flat cirrus and overcast layers, and sun shafts masked by the clouds. No textures (Decided)
- The shadows and direct light come from the sun by day and the moon by night, held at least 0.14 above the horizon for the shadow map (Decided)
- Time panel on Y (T is chat), also `/time [morning|noon|evening|night|skip]` and `/season <name> [day]`. A date and time pill shows top right (Decided)
- Cloud quality setting `cloud_quality`: 0 off, 1 low (macOS default), 2 high (Decided)

## Why
Nathan asked for a dynamic procedural sky with day, night, sun, moon, stars, galaxy, aurora, clouds, sun rays, fog, biome lighting and seasons, and approved the Sky Lab mockups (https://claude.ai/artifact/UYNpt1MPeNhiz2uwAujakw) before the port.

**How to apply:** the clock is `terrane_core::sky`; names, calendar and tints live in `orvale::seasons` and `orvale::sky_look`; the shader is `crates/terrane_app/src/atmosphere.wgsl`, put in front of every world shader by `with_atmosphere!`.
