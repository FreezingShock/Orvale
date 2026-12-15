# Villagers

The people of the spawn village (started 15 Dec 2026, Nate: "base it off minecraft villager professions ... jobs based on
blocks ... no trading yet"). The structure is borrowed (one trade per workstation block, a block belongs to one villager
at a time); the trades, names, clothes and block models are Orvale's own.

Code: `crates/orvale_core/src/villagers/` (`jobs.rs` trades and their blocks, `look.rs` figures, `stations.rs` new job
blocks). Offline pictures: `cargo run --release -p orvale_core --bin villagerlook -- <out_dir>`.

## Trades

| Trade | Workstation | Hearth Orders skill (later) |
| --- | --- | --- |
| Wanderer | none | General |
| Grower | Compost Bin (new) | Farming |
| Angler | Barrel | Fishing |
| Smokehand | Smoker | Farming |
| Cook | Cutting Board | Farming |
| Smelter | Furnace | Mining |
| Armourer | Blast Furnace | Mining |
| Toolwright | Anvil | Mining |
| Bladewright | Whetwheel (new) | Combat |
| Carpenter | Crafting Table | Carpentry |
| Mason | Stone Saw (new) | Mining |
| Weaver | Loom (new) | Farming |
| Fletcher | Fletching Bench (new) | Combat |
| Lorekeeper | Lectern (new) | Enchanting |
| Wayfinder | Map Table (new) | Carpentry |
| Hearthseer | Enchanting Table | Enchanting |

`jobs::job_for_block` maps any facing or state (`smoker_w`, `furnace_lit_n`, `anvil_z`) to its trade.

## Look (Nate approved the mockups, 15 Dec 09:13 UTC)

Fine voxels at 0.1 block, 1.9 blocks to the hair, on the two-legged joint layout. The trade shows in tunic colour,
apron, robe (Lorekeeper, Wayfinder, Hearthseer) and headwear. Eight faces (`look::FACES`): skin, hair colour, style
(short, tail, crown, curls), beard. A robe's skirt is split onto the two legs so it swings with them. 128 rigs
(`VillagerKey::all`).

## New job blocks

Seven model blocks in four facings each, ids appended last (`blocks::job_station_def`), front toward the player who
places them, recipes in `gameplay/data.rs`. They do nothing on their own yet.

## In the world (PR 2)

- `sim.rs`: nine people fill the village when the player comes within 96 blocks of the plaza (same names, faces each
  seed) and leave past 128. Fixed 0.05 s tick; 1.7 us a frame for the whole village (`villager_tick_cost`, release).
- What they do, most urgent first: flee a hostile within 12 blocks (run, arms up, a fright line); greet the player
  inside 4.5 blocks (turn, wave, a greet line, at most once per 45 s each); glance at the player inside 9 blocks (head
  follows, the body turns after 1.5 s); claim and work; wander a path near their anchor with a gesture now and then.
- Claims (Nate, 15 Dec): everyone starts a Wanderer. A Wanderer walks to the nearest free job block within 40 blocks
  and takes its trade with a change of clothes: a hop and a double spin, the outfit swaps at the middle with a puff in
  the new tunic's colour. One villager per block. When the block breaks, its villager changes back to Wanderer the
  same way and looks again. The face never changes.
- `sites.rs`: where the job blocks are. Each finest chunk tells it as it is built (`PlantContent::chunk_built`, a
  palette check first), so the village's own stations and the player's both count; a rebuilt chunk replaces its notes.
- `path.rs`: A* over standing cells (8 ways, up 1, down 2, no corner cutting), 2500 cells at most.
- `anim.rs`: gait from the stride, breathing and weight shift, ten gestures (look about, stretch, scratch head, arms
  crossed, hands on hips, yawn, dust off, sky check, rock, foot tap), wave, talk, flee, sit, sleep, change of clothes,
  and a working motion per trade (hammer, stir, chop, read, weave, grind, saw, fletch, dig, sort the catch).
- Captures: presets `villagers_row`, `villagers_acts`, `villagers_faces`. `TERRANE_VILLAGERS=0` turns them off.

## Plan

1. Models and blocks (#1432, merged).
2. People in the world, animation, paths, flee, greet, claims (this PR).
3. AI: paths round the village, flee zombies, go indoors at night, sleep in beds, claim one job block each.
4. Job behaviour at the claimed block.
5. Proximity greetings, talk panel, voice-line events. Shops and Hearth Orders later (`Job::order_board` is the hook).

## Night, beds and talk (PR 3)

- Dusk (daylight < 0.28): each villager claims a free bed (head cell, one per villager) found near the plaza and walks to it; with no bed, a roofed cell (no open sky). Asleep, they lie under the quilt and only wake for a hostile within 4 blocks. Dawn (0.38) gets them up.
- Talk: right-click a villager within 4.5 blocks. They turn to you and answer, cycling Hello, Work, News, Trade (Trade is the shop hook; it only says the stall is not open yet). Lines live in `villagers/talk.rs`.
- Name plates (name in cream, trade in gold) show within 7 blocks; speech cards type out above them and fade. Drawn by `terrane_app::crowd::bubbles_ui`.
- Voice: `Event::Murmur` is ready; the sound events (greet, murmur, fright, talk) are asked of the sound thread.
- Preset `villagers_talk` (staged names and speech).
- Voices: 12 villager clips (greet, murmur, fright, talk x low/mid/high register by id) in sound::creatures; `Creature::villager_voice(kind, id)`. Demo: villager_voices_demo.wav.

## Doors
- A walking villager opens a door whose slab lies across its next step (`sim::doors`, `World::door`), and shuts it once 1.7 blocks past, only if nobody changed it meanwhile. The app sends `Cmd::SwingDoor`, so the swing, sound and double-door partner are the player's own.
- Script `villagers_motion.input` + verb `face_crowd <dist> <role|any>` record a clip (ffmpeg -framerate 10).

## Work at the block
- At its claimed block by day a villager works in strokes (`Job::stroke`: seconds between strokes, `Fx`, `Knock`): sparks at anvil, whetwheel and blast furnace; smoke at smoker and furnace; shavings, scraps or paper at the benches; green motes at the compost bin and enchanting table. Each stroke is `Event::Work`, drawn with `character_fx::{sparks, chips, smoke, sprout}` and a soft hit sound.
- A new free block goes to the nearest free Wanderer. A claimed block it cannot reach after 4 walks is dropped and shunned for 90 s.
