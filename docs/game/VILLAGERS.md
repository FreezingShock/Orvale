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
- Captures: presets `villagers_row`, `villagers_acts`, `villagers_faces`, `villagers_gestures` (trade gestures, a chatting pair, quest markers).
- Trade idle gestures (`Gesture::of_job`), neighbour chats (`sim::pair_chats`), quest markers over heads (gold = work, purple = story, green check = hand-in ready) and quest crop highlights (`CropQuest::tint`): `memory/sessions/2026-12-20-villager-gestures-markers.md`. `TERRANE_VILLAGERS=0` turns them off.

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

## Trading (15 Dec 2026)

- Every villager with a job trades; Wanderers do not. Right-click one in reach: they answer, and their catalogue opens in the Pack.
- Coin: the Hearth Mark (`orvale:hearth_mark`, Uncommon). Each trade buys goods for Marks and sells goods for Marks (`villagers/trade.rs`).
- Stock 6 per offer. Deep offers unlock after 6 trades with that villager (Stranger -> Familiar). Stock refills after 12 s of work at their block. A change of trade resets both.
- A trade is all or nothing: it fails cleanly on missing cost or a full bag.
- Menu (`orvale_game/src/menu/trade.rs`): head with the villager's face as an icon and the trade name as title, Familiar pips, Marks held. Scrollable catalogue; picking an offer slides a detail panel in from the right (item, attributes, description, you give / you get, stock, Trade button) while the catalogue narrows to 3 columns. Closes past 6 blocks.

## Climbing (15 Dec 2026)

- `creatures::blocks_mobs`: stairs, slabs and fences count as solid to walkers, so the 1-block step-up climbs staircases and steps. Fence tops are not walkable. Doors are walls to creatures and open for villagers (`MobWorld::opens_doors`). Before this, doors were solid to every path, so villagers never routed through them.

## Growers in the fields (16 Dec 2026, replaces the 15 Dec rows)

- A Grower works every ripe crop within `FIELD_RADIUS` (12 blocks) of its compost bin: village plots and player farms alike (`sites::crops_near`, noted by the mesher the way job blocks are). It needs a barrel within 12 blocks of the bin (`sites::barrels_near`); without one it does no field work.
- Loop (`sim::go_tend`): walk (at 2x pace, `HURRY`) to the nearest ripe crop, one quick stroke (`Event::Reap`), the world replants it at stage 0 for free (no seeds needed), and the app rolls the crop's normal loot (`loot::material_for_block`, `main_drop_count`, `seeds_for_block`, one set) into the Grower's hands (`Villagers::give`). Hands hold 16 items (`HAND`). When another crop would not fit, or none is ripe, it walks to the barrel and `Event::Deposit` moves the hands into it (`Villagers::take_hand`, `Container::shift_in`). A full barrel keeps what fits and the rest is lost.
- A Grower whose bin has no barrel within 12 blocks (a bin in a house) uses the nearest barrel within 40 blocks and works the crops within 12 blocks of that barrel: the village farm barrels (#1477) put the village's own Growers on the farms (`sim::barrel_for`).
- Farm gates (16 Dec): the cell over a gate used to count as solid even for villagers, so no villager could walk through a gate and every fenced plot was shut to them. `blocks_mobs` now keeps that rule only for creatures that cannot open gates (`tests/village_farm_paths.rs`: every crop of the north-west plot is reachable from the yard). A Grower that finds no way to a crop leaves that cell for 30 s and tries another (`tend_fail` in the script log).
- Cut crops are skipped for 15 s (`CUT_WAIT`) while the sprout's block reaches the registry. Runs only while the village is awake (player within 128 blocks).
- Gaps and bone meal (part 2): a gap is a bare tillable or tilled cell with air above and crops on two or more sides (`sites::gaps_near`, found per built chunk). With no ripe crop in reach the Grower goes to the nearest gap; the world (`Cmd::Till`) checks the ground, that water is within 4 blocks and two crop neighbours, then sets wet tilled dirt and a sprout of the neighbours' crop, free. At each barrel visit it takes up to 4 bone meal from the barrel (`MEAL_CARRY`) and, with no ripe crop or gap left, feeds crops that are still growing, one per stroke (`Cmd::Feed`, `crops::fertilize`). Gaps it tried are left alone 40 s. A Grower with no bone meal and a bare field does nothing.
- Trade (part 3): the Grower sells wheat, barley and wheat seeds (offers 2 to 4) only out of its barrel; an empty barrel refuses with "Their barrel is empty." Wheat and barley the player sells it go into the barrel (`trade::barrel_backed`, `App::trade_once`). Bone meal, cherries, fertilizer and hay stay unlimited (stock rules as before).
- Check for the PC: `docs/workflow/input-scripts/grower_harvest.input` with `TERRANE_GROWER_RIPE=1` (every crop counts as ripe and is cut at any stage) runs `expect barrel_min orvale:wheat 1`.
- Not yet: fetching bone meal when the hands are empty (it only visits the barrel to deposit).

## Starting at home (15 Dec 2026)

- A new village fills with each villager beside one of the houses' job blocks (nearest the plaza first), that trade already taken and the nearest free bed (within 12 blocks) theirs. Only when there are more people than blocks does anyone start on the plaza ring as a Wanderer.
- The village waits up to 6 s for job blocks to load (`Senses::expect_homes`, `HOME_WAIT`) so nobody starts unemployed because a chunk was late.
- For their first 40-120 s each potters within 3 blocks of home (`ROAM_HOME`); after that the usual work, wander, talk and sleep take over. Nothing forces a timetable.

## Talking, and the Garden's people (20 Dec 2026, Nate)

- Right-click a villager: the talk box opens low in the middle of the screen (`orvale_game/src/talk_box.rs`, rules in
  `orvale_core::villagers::dialogue`). Their words type out a page at a time. Shift finishes the page, a second Shift
  turns it, so spamming Shift skips the speech. Three numbered choices: 1 = small talk (or the villager's quest or story),
  2 = shop (opens the trade catalogue when they trade), 3 = goodbye. Esc or walking more than 6 blocks away ends it.
  While it is open, 1 to 3 and Shift belong to the box (no hotbar switch, no crouch).
- The Garden (dimension 1) has five people at fixed posts (`villagers::garden::POSTS`), not the village's job-block
  fill: Hallie (wheat, 32 for 5 Marks), Bertram (barley, 32 for 5), Wenna (corn, 24 for 6) give repeatable crop quests;
  Old Fennick tells the opening of a questline (4 pages, `garden::STORY`), to be carried on with the quest menu upgrade;
  Isabel keeps a market stall (Cook trades). Quest state lives in memory only (lost on quit) until the quest system
  upgrade gives it a save.
- Temper (`garden::Temper`): Still villagers stand at their post and turn back to their own view; Potterers stand
  6-15 s, and only about 1 time in 8 take a few steps near their post or 1 in 7 make a gesture. Fleeing and night
  routines still win. The home village keeps `Roam`.
- Garden Growers sell without a barrel behind them (the Garden's stock is endless).
- 20 Dec follow-up (Nate): coloured glyphs before choices: Quests glyph gold (quest), light purple (questline), bag aqua (shop opens).

## Friendship and saved quests (20 Dec 2026)
`villagers/bond.rs`: quest taken, hand-ins, story and trades are kept per villager in `villagers.txt` (world save folder, written by `villagers/keeper.rs`). Friendship points = 3 per hand-in + 1 per trade; levels Acquaintance 3, Friend 9, Trusted 18. Levels add warm lines to talk; Friend opens the deep shop offers.
