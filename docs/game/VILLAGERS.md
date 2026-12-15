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

## Plan

1. Models and blocks (this PR).
2. Villager kind in the crowd, procedural animation (idle variety, working at the block, wave, glance at the player).
3. AI: paths round the village, flee zombies, go indoors at night, sleep in beds, claim one job block each.
4. Job behaviour at the claimed block.
5. Proximity greetings, talk panel, voice-line events. Shops and Hearth Orders later (`Job::order_board` is the hook).
