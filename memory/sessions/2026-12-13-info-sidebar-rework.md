# 2026-12-13 Info sidebar rework (Nate: right middle, animated, titles, biome, more rows)

## Made
- The plate sits at the right of the screen, centred on its middle (clamped under the minimap block, above `BUTTONS_CLEAR`), same right margin and width as the minimap block.
- Titled sections: WORLD (biome in its colour, next-season countdown, sunset/sunrise, moon phase at night, weather incl. wind), PLACES (nearest waypoint with distance and compass point, bed), QUEST, SESSION (XP per skill, companion).
- Rows exist only while they have something to say. egui animation by stable ids: rows slide in from the right and fade, fold away, the plate grows and shrinks around the middle, numbers count up and ease to new values, a changed value flashes. Sections drop from the bottom when the window is short (SESSION, QUEST, PLACES; WORLD stays).
- `HudFeed` gained wind, biome (from the world thread's stats), moon phase, season days left and the nearest waypoint (`HudPlace`).

## Verified (and how)
- Release build, fmt, `info_side` unit tests (compass, moon names, weather words, section dropping), boundary guard.
- Headless captures at 1280x720 and 1920x1080 (all sections; night with moon and rain) and a scripted run in a real world (`info_side_anim.input`).

## Not verified
- The motion itself: on the software renderer the plate had already settled when the first shot fired, so no mid-slide frame was seen. The easing is egui's.
- Real GPU look, 1470x956, Mac.

## Not built (researched)
- Timed buff timers: the game has no timed status effects yet (effects are static item data).
- Combat target: needs a world-side aim readout for mobs; not wired.
- Collection milestone row: needs a "last collected" signal.

## Next
- Buffs and a combat-target section once those systems exist; hide rows in menus is unchanged (the F1 slide covers the whole plate).
