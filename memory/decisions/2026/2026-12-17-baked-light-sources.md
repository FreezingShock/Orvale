# Light sources light the world through baked block light (17 Dec 2026)

Status: Decided (17 Dec 2026, Nate asked for the overhaul; the look choices below are the thread's, unconfirmed). Seen
only on a software GPU.

Nate (17 Dec): overhaul lanterns, glow stone, every glowing block, luminance levels and torches, and how the whole
lighting system works by day and night. Lights should work a bit more by day; night should be night, and warm; go for a
cosy campfire feel; make it fast with many sources together (stress it).

- Every light source registers a level (`terrane_core::block::mark_light`, 1 to 15). The game marks every block table
  entry with a `light` value at start-up. Glow stone 15, lantern 14, lit furnace 13 (all four facings); candles
  6/8/10/12 for 1 to 4 wicks (`candles::groups`).
- Baked flood-fill block light is the default (`TERRANE_BLOCK_LIGHT=0` brings back the per-pixel path for terrain).
  Reasons: any number of sources at no per-pixel cost, walls stop light, sources together keep the brightest level
  instead of adding up (no wash-out from crowds of candles), and the terrain shader no longer tests 16 lanterns x 8
  wall samples per pixel.
- The light adds to the sky light (it was a gain on the albedo, which could not light a dark night). Fire colours by
  level: ember edge, flame orange, golden core. 0.85 of the light per block. Gentle flicker (`TERRANE_LIGHT_FLICKER=0`).
- Strength by time of day 0.4 by day (was 0.2), 1 at night. Night ambient 10% darker.
- Figures keep the 16 nearest lanterns per pixel, now on the same curve and colours.
- Chunks with no source in reach skip all light work, so they mesh as before. An edit relights the neighbours only
  when the chunk's light signature changes (`mesher::light_sig`).

See `docs/engine/LIGHT.md`.
