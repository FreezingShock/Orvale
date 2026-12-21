# Orvale (the game)

**Name**: Orvale (decided 30 Nov 2026). Runs on the Terrane engine.
**Look**: the Orvale look (`BRAND_DIRECTIONS.md`; its rules and tokens are in `ORVALE_LOOK.md`): sunset palette,
blue-purple shade, Marcellus and Spectral type, cairn mark. Tagline under that direction: "Every stack of stones means
someone came this way."

## What exists (main at 7a5296f, 4 Dec 2026)

- An endless generated world from a seed. You spawn in the landmark plaza at the origin: a stone disc with the cairn,
  a well and seven buildings (`VILLAGE.md`).
- Seven unique landmarks in two rings: three about 600 blocks out and four about 1,300 out, joined by trails. The
  shapes in code are stand-ins.
- Eleven biomes, seven tree species (`TREES.md`), ground plants in clumps (`FOLIAGE.md`), water with a sea floor of
  rocks and seagrass, and screen-space god rays.
- Walking, flying in Creative, a third-person dwarf (R cycles its views), and saves.
- Breaking and placing blocks at block scale (see Controls).
- Four game modes: Survival (the normal game), Creative (builds freely and flies), Adventure (no breaking or
  placing), Spectator (flies through blocks as a free camera: no body, no hand, no hotbar, nothing to break,
  place, pick up or drop; first person only). Spectator is in the G switcher and `/gamemode spectator`.

## Controls (defaults)

The defaults are in `crates/orvale_shell/src/settings.rs` (`DEFAULT_KEYS`). Every key action except Esc can be rebound on
Options > Controls.

| Key | What it does |
| --- | --- |
| W A S D | Walk |
| Space | Jump and rise. Double tap in Creative to toggle flight |
| C | Crouch and sink |
| Shift | Sprint (costs stamina outside Creative) |
| F | Fly (Creative only) |
| R | Change the camera view |
| M | Hearthbook, the game menu. M again closes it (rebindable: `hub`) |
| Esc | Pause menu. Inside a menu, steps back a page |
| G | Game mode picker |
| T or / | Open the chat box. `/` starts a command |
| 1, 2 | Build palette slot: 1 cobble, 2 glass. Works outside chat and menus |
| Hold left mouse | Break a block. Time depends on hardness outside Creative; one hit in Creative; no breaking in Adventure |
| Right mouse | Place the palette block (keys 1 and 2 choose it) |

Breaking draws crack stages (#124, #128). Whether they show on every face was not checked in this pass; the headless
captures only showed the top face (`memory/sessions/archive/2026-12-03-breaking-system.md`).

Chat commands: `/tp x y z` takes Minecraft-style coordinates (`~` counts from the feet, `^` along the view), and
`/gamemode` sets the mode.

## What the game is

Not decided. Engine first (decided 29 Nov). Exploration toward landmarks is the working premise; a button simulator
was one idea, not a commitment. Open questions are in `memory/decisions/` (the older list in `memory/archive/DECISIONS.md` is
frozen history).

## UI status

Built on main:

- Launcher (`crates/orvale_launcher`): version plate, Play, and a settings sheet with Game, Launch, Performance
  (memory and worker threads) and Updates cards.
- Title screen: sharp panorama. The camera stands in the middle of the plaza, 15 blocks up, above the cairn, and turns
  in place at about one turn a minute, looking slightly down (#159).
- Pause menu: glass chips for seed, time and season. Time and season are fixed stubs ("Dusk", "Autumn") until the sky
  lands (`menu/pause.rs`).
- Options: Graphics, Sound, Controls and Interface tabs. The Controls tab rebinds keys. The Sound tab sets the level of
  the world's sounds: block place and break, footsteps (by surface) and landings. Music is not in the game yet. The
  voice limits in `orvale_core::sound::limit` keep sounds from stacking.
- G mode picker (liquid glass, #130).
- Hearthbook (M): see `HEARTHBOOK.md`.
- Toasts, at most three on the stack: see `TOASTS.md`.
- Chat box in the plate style: see `PLATE_STYLE.md`.
- HUD so far: chat, toasts, the Hearthbook button top right, and the crosshair. No compass, hotbar or landmark markers
  yet.

Menu style: liquid glass is the default for the title, pause, options and G picker. The plate style is used for the
chat, the toasts and the contents of the Hearthbook. `TERRANE_MENU_THEME=stone` gives the older stone look.

Not shipped (design or open PRs, not on main):

- Stat and gear loop: design doc in PR #95 (draft).
- Inventory, hotbar, Pack, craft and item drops: PR #118 (draft).
- Gear models and icons: PR #120 (open).
- Dynamic sky, day-night cycle and seasons: PR #140 (open). Until it lands, the night look is a constant in captures and
  the season is a stub.
- Launcher memory setting sized from the machine: PR #138 (open).

Known stale text: the launcher's "How to play" panel says "Left click: Dig". It does not mention the Hearthbook, or
keys 1 and 2.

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

The mockups said FARCAIRN until the Orvale look rename (30 Nov 2026); they now say ORVALE. The built options tabs are
Graphics, Sound, Controls and Interface, and the built UI says ORVALE. The compass, hotbar and map are not built yet.

## Other online material (Nathan's Claude account)

- Voxel Style Lab: browser study of the whole look. Copy in `reference/style-lab/`.
- Voxel Engine Blueprint: long-form engine design. Short form in `docs/engine/ENGINE_NOTES.md`.
- Voxel game brand directions: the three boards. Copies in `brand/boards/`.

## Awaiting Nate's numbers

- Basic armour (Wood Helmet, Wood Chestplate, Wood Leggings, Wood Boots), Twine Belt and Bark Gloves: registered with
  no stats, no effects and no recipes. Necklace (Seedling Charm) and Cloak (Hearth Cloak) were already in.
- Honeycomb, Pearl, Wool and Ember: registered as materials with placeholder rarity. No recipes or drop sources yet.
- Decision: memory/decisions/2026/2026-12-07-missing-items-awaiting-numbers.md.
