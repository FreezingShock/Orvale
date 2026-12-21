# Reap, the spreading harvest (21 Dec 2026)

## Made
- `Stat::Reap` (Farming, red, hoe glyph E051, base 10). Every 10 is one extra ripe crop; the remainder is a chance.
- `orvale_core::reaping`: ring-by-ring search through ripe crops on the same level (8 neighbours), capped at 512.
- World thread: `take_cell` (split out of `break_block`) breaks each reaped crop exactly like an aimed one, so
  drops, Fortune, XP, collections and the Garden replant all apply. Rings 30 ms apart, at most 32 a pass.
- Crop break sounds are limited to one per 40 ms so a big reap is not dozens of sounds in a frame.
- Cherry bushes, sugarcane and cactus do not start or carry a reap. Reaped crops never start another.
- Script `docs/workflow/input-scripts/reap_field.input` (farm lab).

## Verified
- `cargo test`: orvale_core and terrane_app pass.
- Release timing, 512 crops: search 0.3 ms, block breaks 1.1 ms, app-side stats and drops 3 ms (spread over 16 passes).
- `reap_field.input` in the cloud (software Vulkan): base 10 takes one neighbour; 1000 takes the 6 by 6 field and
  leaves the barley across the path. Farming Attributes page and tooltip looked at.

## Not verified
- Feel, sound and frame time on a real GPU.

## Next
- The skill perks thread adds its Farming 6 bonus as a `Part { stat: Stat::Reap, .. }` in `stats::skill_parts`.
