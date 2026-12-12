# Juicier hits and block breaks (12 Dec 2026)

## Made
- `character_fx::debris` rebuilt: 18 chunks in three sizes and three shades of the block colour, plus a soft dust puff.
- `character_fx::impact`: hard landings (EV_HARD_LAND) throw a wide ring of dust and chunks in the ground's colour.
- `character_fx::crit_burst`: star of glow streaks, flat ember ring and rising embers on a critical hit (on top of `hit_chips`).
- `character_fx::level_up`: spiral of skill-coloured motes around the body. Fires on button-press level ups and now on Combat XP level ups from kills (with the LevelUp sound, which kills never played before).
- Screen-edge glow (`hud::edge_glow`, `App::flash_edges`): crit 0.55, level up 0.8, fades in 0.45 s. New setting `screen_flash` (Options > Controls, on by default).
- `character_fx::footprint`: two dents per step on sand and snow (and their slabs), alternating feet, fade over 6 s.
- Capture presets `juicy_<break|impact|crit|levelup|prints>_<pct>`.

## Verified (and how)
- `cargo build -p orvale_game`, `cargo test -p terrane_core`, orvale_core settings + character_fx tests.
- Headless lavapipe captures of every preset except the edge glow (HUD layer is not in these presets).

## Not verified
- Edge glow never seen on screen. Nothing played live; no real-GPU check.
- Perf: all effects go through the one pool (cap 900); worst case is a footprint trail (~24 live). Not benched.

## Next
- PC GPU check of `juicy_*` presets; play a crit and a level up to judge the glow strength.
