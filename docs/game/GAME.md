# Orvale (the game)

**Name**: Orvale (decided 30 Nov 2026). Runs on the Terrane engine.
**Look**: the Orvale look (`BRAND_DIRECTIONS.md`): sunset palette, blue-purple shade,
Marcellus and Spectral type, cairn mark. Tagline under that direction: "Every stack of stones means
someone came this way."

## What exists

- An endless generated world from a seed. You spawn in a landmark plaza at the origin.
- Seven unique landmarks in two rings (about 600 and 1,300 blocks out) joined by trails. The shapes in
  code are stand-ins.
- Fly camera, dig, saves.

## What the game is

Not decided. Engine first (decided 29 Nov). Exploration toward landmarks is the working premise; a button
simulator was one idea, not a commitment. Open questions live in `memory/DECISIONS.md`.

## UI status

- Launcher built (`crates/orvale_launcher`): version, Display, World and Controls settings, Play.
- Not built yet: the title screen with its spawn-plaza panorama, the in-game settings menu, the HUD. The
  launcher settings are read by the game; V-sync is stored but the renderer does not read it yet.

## UI first pass (mockups, not built)

Source: the "Orvale look UI mockups" design canvas in Nathan's Claude account
(https://claude.ai/artifact/R8GCnFbw9AtmAX51skpFPs). Copies of the four boards are in
`brand/ui-mockups/` (open a `.dc.html` there only through that canvas; on its own it needs the canvas
runtime).

| Board | What it shows |
| --- | --- |
| 1. Title | Title over a stepped sunset ridge. Continue, New journey, Settings, Quit. "Last journey" card: seed, landmarks found, time walked. |
| 2. In-world HUD | Compass strip with landmark markers and distances, biome and weather tag, "Landmark in sight" banner, hotbar of block colors, interact prompt ("Add a stone to the cairn"), coordinates. |
| 3. Map and journal | Tabs Map, Landmarks, Cairns. "The Seven" list: found, seen from afar, unknown, with distances from the plaza. Set waypoint. |
| 4. Settings | Display, World, Controls, Sound. View distance, detail levels (3 to 6), shadow squares (smooth, 1/8, 1/4, 1/2 block), shadow reach, fog, field of view, time of day. |

The mockups said FARCAIRN until the Orvale look rename (30 Nov 2026); they now say ORVALE. The built UI says ORVALE.

## Other online material (Nathan's Claude account)

- Voxel Style Lab: browser study of the whole look. Copy in `reference/style-lab/`.
- Voxel Engine Blueprint: long-form engine design. Short form in `docs/engine/ENGINE_NOTES.md`.
- Voxel game brand directions: the three boards. Copies in `brand/`.
