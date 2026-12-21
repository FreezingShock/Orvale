# Weather

Rain, snow, cloud, wind, wet ground, rainbows, storms, morning fog banks, lightning bolts and puddles. Added 12 Dec 2026; fog banks, bolts and puddles 13 Dec.

## Where it lives

| Part | File | What it does |
| --- | --- | --- |
| Model | `terrane_core/src/weather.rs` | Pure, deterministic weather from the seed and the world clock. Slots of `Climate::slot_hours` game hours each draw a `Kind` (clear, cloudy, rain, storm) weighted by the season. Two slots hand over across `blend_hours`: clouds gather first, rain follows, clouds break last. Rain ebbs and swells inside a spell. `form` splits precipitation into rain and snow for a place (`Local`: wet, never_snow, always_snow). |
| Game table | `orvale_shell/src/seasons.rs` `climate()`, `weather_local()` | Rainy spring, fair summer with storms, grey autumn, snowy winter. Desert nearly dry and never snows, steppe never snows, snow fields always snow. |
| App state | `terrane_app/src/app/weather.rs` | Eases the model into what the eye sees (overcast 25 s, rain 14 s, snow 21 s, wind 8 s), wet ground (soaks 45 s, dries 200 s, faster in sun), settled snow (120 s, melts over 240 s once warm), rainbows after rain in sunlight, lightning and the thunder that follows it. `/weather` and capture presets. Splashes and tree drips (`weather_fx`). |
| Rain grid | `terrane_app/src/rain_grid.rs` | For 48 x 48 columns round the camera, the top of the highest cell that stops rain (solid, leaves or water), from `Collision::rain_top` (per-column tops computed on the world thread in `Bits::from_chunk`). Packed into the globals, 16 bits a column. Also answers what is over the eye for the sound (`Cover`). |
| Falling rain and snow | `terrane_app/src/rain.wgsl` | One camera-facing quad per grid column, from the column's rain top up past the eye, depth tested. Rain streaks lean with the wind; snow flakes drift and sway. |
| Sky, light, fog | `terrane_app/src/atmosphere.wgsl` | `overcast()` darkens and cools the sky toward slate lavender (never grey), thickens the clouds (`weather()`), cools the sun; fog thickens in rain and snow; lightning flashes the sky and the ambient light; `rainbow()`. `sky_open(p)` reads the rain grid. |
| Surfaces | `terrane_app/src/shader.wgsl` `weather_albedo`, `wet_sheen`, `rain_rings` | Settled snow and wet darkening only where the sky reaches. Puddles mirror the sky and ring with drops. Winter's seasonal snow on tops is now kept off covered floors too. |
| Sound | `orvale_core/src/sound/ambient.rs` | Beds `Rain` (open patter), `RainRoof` (low drumming under a roof), `RainLeaves`; spots `EaveDrip` and `Thunder` (no crack, only the roll). `WeatherScene` carries rain, snow, wind and what is overhead. Rain beds ease over 4 s. Birds hush in rain and snow, frogs call more. |

## Globals

`weather` (rain, snow, overcast, wet), `wx` (rainbow, settled snow, flash, storm), `rain_grid` (corner x, z, side,
packed) and `rain_top` (288 `vec4<u32>`). The wind is the shared `wind` slot (direction x, z, strength, clock).

## Commands, presets, toggles

- `/weather` shows it; `/weather <clear|cloudy|rain|storm|snow> [hours]` holds a kind; `/weather auto` gives it back.
- Presets: `weather_rain`, `weather_storm`, `weather_snow`, `weather_cloudy`, `weather_wet`, `weather_roof`,
  `weather_door`, `weather_tree`, `weather_rainbow`; `+wx=<kind>` on any preset. Captures are clear unless asked.
- `TERRANE_WEATHER=off` (all of it), `TERRANE_RAIN_COLUMNS=off` (no falling quads), `TERRANE_RAIN_FX=off` (no particles).

## Limits

- The grid reaches about 22 blocks. Past it, surfaces count as open (a far covered floor can look wet), and rain is
  carried by the fog.
- A column whose chunks have not arrived counts as open sky until they do.
- The rain grid is packed when the camera crosses a 4-block step or a chunk under it arrives; an edit repacks it
  through the chunk's new bits.

## Fog banks, bolts, puddles (13 Dec)

- **Fog banks.** `terrane_core::weather::fog_at` (inside `sample`, `Sample::fog`): each day draws whether the dawn brings
  banks (`Climate::fog_chance`, per season: misty autumn and spring, rare in summer) and how thick. They gather from
  about 3:30, peak 6:00 to 8:30, are gone by 11:30, and rain or a gale clears them. The app eases `fog` over 40 s and
  sends it as `wx2.z`. `atmosphere.wgsl` `fog_bank` (called from the end of `sky_fog`, only when `wx2.z > 0`) marches
  four steps along the ray through a layer whose top wanders between about 54 and 84 blocks, broken into patches by a
  slow noise that drifts with the wind. So valleys, shores and rivers fill and hills stand out. The colour is the
  sky's horizon lifted toward lavender, warmed toward a low sun. Shared by everything that calls `sky_fog`.
- **Lightning bolt.** A strike near enough to see (`near > 0.25`) draws a forked bolt in the sky (`lightning_bolt`
  in `sky_full`, seed and azimuth in `wx2.x/y`), flickering with the flash, with a second stroke 0.10 to 0.18 s later.
  Hills hide its foot. Thunder follows by distance (0.3 s close, about 4.5 s far) and comes with the strike's azimuth, so
  the sound pans toward the side it struck (`Ambience::thunder(near, pan, ..)`).
- **Puddles.** A separate level `wx2.w` fills while it rains hard on soaked ground (about a minute) and dries over
  about twelve minutes (faster in sun), so puddles outlast the wet look. Flat tops only, two-scale noise snapped to the
  1/16 grid, hard edges, spreading as the level rises; they mirror the sky, the lightning and the rain rings.
- Toggles (`=off`): `TERRANE_FOG_BANKS`, `TERRANE_LIGHTNING` (flash without the bolt), `TERRANE_PUDDLES`.
- Presets: `weather_fog`, `weather_fog_low` (inside a bank), `weather_puddles`, `weather_bolt`; `+wx=fog|puddles|bolt`.
- Cost: nothing on a clear day (every branch is on a uniform). Fog is four noise taps per fragment on a foggy morning;
  the bolt only while it shows. Not benched on a real GPU yet (lavapipe cannot tell the difference).
