# Systems and mechanics plan

Status: plan only (5 Dec 2026). No code. Written by the thread "Plan game systems and mechanics" at Nate's request:
"plan exactly what to add, how and what it should look like, basic descriptions to hand off to later AI."

Base: `origin/main` at 812bb7f (#324). Two open PRs are not on main yet, and items that depend on them say so:

- **#325** button skills: save, Hearthbook Skills page, skill perks, chimes, button tiers.
- **#95** `docs/game/STAT_GEAR_LOOP.md` (draft, branch `claude/project-thread-68dj2w`): 50 stats in 8 families, gear layers, reforges.

Each item gives: **What**, **How** (files), **Looks**, **Numbers**, **Acceptance and tests**, and **Owned files** (the files
the thread that builds it may touch). Numbers marked *placeholder* are first picks for the balance pass, not tuned.
Names marked *placeholder* (Thornling, Mossback, Turnip, and so on) are working names.

---

## 1. Where each system stands

| System | State on main | Open work | Main files |
| --- | --- | --- | --- |
| Button line (six skills, six stats, attributes) | Built (#285). Six buttons, one shared press clock of 0.25 s | Save, Hearthbook page, sound, tiers (#325) | `crates/orvale_core/src/buttons/` |
| Skill perks | Not on main | Mining, Farming, Foraging, Fishing and Combat perks (#325) | `buttons/perks.rs` (#325) |
| Tools and break power | Built (#253). Pick, axe and shovel at wood, stone and iron tiers. Speed 2x, 4x, 6x. Ore gates: coal needs a wood pick, iron ore a stone pick, gold ore an iron pick | None listed | `breaking.rs`, `gameplay/data.rs`, `gameplay/kind.rs`, `gameplay/tip.rs` |
| Crafting | Built. One recipe list for the 2 by 2 grid, the crafting window and the Recipe Book (`recipe::all()`) | Preview must use real counts (Nate approved, 4 Dec); check it is in | `gameplay/recipe.rs`, `data::BLOCK_RECIPES` |
| Drops | Built: `loot::bonus_for_block` (sap, gem dust), stacking and merging, culling (#262), pickup (#251), rarity rows | Ground drops are lost on quit (`docs/game/SAVES.md`) | `gameplay/loot.rs`, `gameplay/rarity.rs` |
| Pack | 36 slots: hotbar 0 to 8, storage 9 to 35 (#254) | None listed | `gameplay/inventory.rs`, `gameplay/slots.rs` |
| Older action model | Still on main: six `Action`s (Chop, Mine, Forage, Fish, Fight, Craft), eight `Family`s, prefixes, and the effect pipeline. The buttons replaced their input, not the code | Decision D1 and D2 below | `gameplay/action.rs`, `stat.rs`, `pipeline.rs`, `reforge.rs` |
| IDs | Catalogue on main (`orvale:<name>`): blocks, materials, gear, stats, prefixes, actions, sounds, props, critters. Recipes are not entries | Part 2: items, props, recipes and sounds get ids in code | `crates/orvale_core/src/catalog.rs`, `ids.rs` |
| Saves | `player.sav` version 2 per world, CRC-32, atomic writes, one backup, damaged files set aside | Button lines (#325); the lines listed in 3.8 | `save/codec.rs`, `buttons/save.rs`, `docs/game/SAVES.md` |
| Stat and gear loop | Design only (#95) | Re-key to the button line (D1) | `docs/game/STAT_GEAR_LOOP.md` on #95 |
| Seasons | Names, colours and start season in `seasons.rs` (new worlds start in Autumn). One clock in `terrane_core::sky`. Season pill built | Season rules in 4.7 | `seasons.rs`, `terrane_core/src/sky.rs` |
| Hearthbook tiles | 13 tiles on the hub: Level, Profile, Skills, Collections, Recipes, Quests, Calendar, Warps, Crafting, Storage, Pets, Talismans, Prestige | Most pages are placeholders (menus-ui owns the pages) | `crates/orvale_core/src/hub/mod.rs` |
| Farming | Wheat rows in the village are scenery from generation (`village.rs`). No growth or harvest code found | 4.2 | `village.rs`, `ground.rs` |
| Fishing | No fishing code. ROD is a tool kind (`gameplay/kind.rs`). No fish items | 4.1 | none yet |
| Ores | Three ore blocks gated by tool tier. The ore yield table was not read in full for this plan | 4.3, after reading `loot.rs` | `blocks.rs`, `loot.rs` |
| Combat | No hostile creatures and no enemy code. Critter sprites (rabbit, robin) exist as props with no behaviour | 4.4 | `sprites.rs` |

---

## 2. Decisions for Nate

**D1. Which stat model is the live one? (blocks 3.9, 4.5, 4.6)**

- **A (recommended): the button line is the live model.** The six button stats (Sapphire, Grain, Knot, Hardness, Ruby,
  Pearl) are what presses trade. The 8 families and 50 stats from #95 stay as the stat catalogue. Each stat belongs to one
  family and one skill, and a family's level comes from the skill that trains it. #95's gear, prefixes and reforges act on
  these stats.
- **B: rebuild on the 50 stats.** Drop the six buttons and rebuild the trading loop on #95. This throws away the most
  recent work (#285, #325) and its save.

Why A: it is on main and playable, and B would be a third stat model next to the two already there. This decision is put
to Nate as a decision card.

**D2. Retire the old action names in docs and code comments.** Recommended: yes. #95 names Chop, Mine, Forage, Fish, Fight
and Craft. The buttons are Farming, Foraging, Mining, Combat, Fishing and General. Map the verbs: Chop to Foraging, Mine to
Mining, Forage to Farming, Fish to Fishing, Fight to Combat. Crafting has no button, so it is free, like General.

**D3. Season length and crop growth.** Recommended: seasons last as long as `sky::Calendar` says (no new length is set
here). Crops grow in Spring and Summer, grow at half speed in Autumn, and stop in Winter. If the sky thread sets seasons
differently, follow it.

---

## 3. Integrated systems

### 3.1 Skill perks

- **What:** Each skill's perk, from #325. Mining: +4% Double Ore Chance (stone and metal). Farming: +4% Double Crop Chance.
  Foraging: +4% Foraging Speed (wood breaks faster) and +2% Double Log Chance. Fishing: +3% Fishing Speed. Combat: +2% XP
  Increase, shown until 4.4 exists. Over 100% gives one sure extra plus a chance for the rest.
- **How:** `buttons/perks.rs` (#325) is the one table. It feeds the ore roll in `mining.rs`, the crop yield roll (4.2),
  the wood break speed in `breaking.rs`, the fishing bite time (4.1) and the XP multiplier in `gameplay/pipeline.rs`.
- **Looks:** Each perk is listed on its skill's Hearthbook page (menus-ui) and in the style 2 Stats panel near the pad.
- **Numbers:** as #325. No caps yet (placeholder).
- **Acceptance and tests:** Each double chance averages within 1% of its expected value over 20,000 rolls (the drop test
  in #325 is the model). Foraging Speed timing test. Over-100% test: a sure extra and a chance.
- **Owned files:** `buttons/perks.rs`, `mining.rs`, `breaking.rs` (speed only), `gameplay/pipeline.rs` (XP only).

### 3.2 Button line follow-up (after #325)

- **What:** Hearth Level reads button XP (each skill level adds 10 Hearth XP, #325). Tier 2 buttons open when a stat
  reaches a gate. The press sound is checked in play.
- **How:** `buttons/mod.rs` (`TIERS`, `button(skill, tier)`), `buttons/save.rs`, `hub/mod.rs` (Hearth XP). The pad and
  model are in `terrane_app/src/app/character.rs` (the `ButtonLine` section).
- **Looks:** A tier 2 button sits on the same pad with a taller plinth and a model with a second glowing part, in the skill
  colour. Same press flash and motes as tier 1.
- **Numbers:** Tier 2 gate: a stat of 25 (placeholder). Tier 2 press cost: 20 of the previous stat (placeholder). Skill
  level n needs 25 × n × (n + 1) / 2 XP (existing).
- **Acceptance and tests:** A tier 2 press is refused below its gate and changes nothing. Cost test. Save round trip (in
  #325). Capture preset `button_tier2`.
- **Owned files:** `buttons/*`, the skill and Hearth XP logic in `hub/mod.rs`. The look of the models is animation-characters' area; coordinate before touching `character.rs`.

### 3.3 Tools and break power

- **What:** Built in #253. No new break rules. Tool tooltips already show speed (`gameplay/tip.rs`).
- **How:** Nothing new. The ore items in 4.3 go through the same gates.
- **Numbers (as built):** speed 2 × tier (wood 2x, stone 4x, iron 6x). Gates: coal wood pick, iron ore stone pick, gold ore iron pick.
- **Acceptance and tests:** Existing `breaking.rs` tests. Add: a wrong-class tool cannot break a gated ore (already stated in the
  decision; confirm a test exists).
- **Owned files:** `breaking.rs`, the tool entries of `gameplay/data.rs`.
- **Not planned:** tool durability. Ask Nate before adding it (see section 8).

### 3.4 Crafting

- **What:** Built as one list. This plan adds the preview that uses real counts (approved 4 Dec) and recipes for the new items:
  Flour (2 Wheat), Cooked Trout (1 Trout and 1 Stick, first pick), and the seeds in 4.2.
- **How:** `gameplay/recipe.rs` and `data::BLOCK_RECIPES`. The crafting window is in `orvale_game` (menus-ui).
- **Looks:** The preview row shows "need 4 of 2" in red when short, and the outputs in the item's rarity colour.
- **Numbers:** Recipes as above (placeholder). A craft stays all or nothing.
- **Acceptance and tests:** Every recipe ingredient and output is a catalogue entry with a drop or craft source (PITFALLS
  rule). A full bag leaves a craft unchanged (already in #252; keep the test).
- **Owned files:** `gameplay/recipe.rs`, `gameplay/data.rs` (recipe rows only).

### 3.5 Drops

- **What:** Built (stacking, merging, culling, pickup). The new piece is that ground drops survive quitting and reloading.
- **How:** `gameplay/loot.rs` for the drop list. `save/codec.rs` gets `drop` lines in `player.sav`, one per drop with its
  item key, count and position. Cap 64 drops per world. Unknown item keys are skipped on load, not fatal.
- **Looks:** No change. Dropped items keep their current models (`item-models`).
- **Numbers:** Cap 64 drops (placeholder). Drops despawn after 5 minutes (placeholder); the current timeout was not checked.
- **Acceptance and tests:** Quit with drops on the ground, relaunch, and the same drops are at the same places. Unknown key skipped without error. Cap test.
- **Owned files:** `gameplay/loot.rs`, `save/codec.rs` (drop lines only), `gameplay/rarity.rs`.

### 3.6 Pack (36 slots)

- **What:** Built (#254). No change in this plan. The Pack keeps the hotbar (0 to 8), storage (9 to 35) and the 2 by 2 grid.
  A bigger storage chest is a later Hearthbook Storage feature, not this plan.
- **How:** Nothing new.
- **Looks:** As built. Pack panel uses the Hearthbook glass background (Nate, 4 Dec).
- **Acceptance and tests:** Existing `slots.rs` tests. Keep them green as the item list grows.
- **Owned files:** `gameplay/inventory.rs`, `gameplay/slots.rs`.

### 3.7 ID system part 2 (items, props, recipes, sounds)

- **What:** The catalogue (stage 4) lists every named thing. Part 2 makes the code look things up by id: item definitions,
  recipe ingredients, sound keys and prop sprite keys. Old saves keep bare keys (`oak_log`), which map to `orvale:oak_log`.
- **How:** `catalog.rs` (kinds, `clashes`), `ids.rs`, `gameplay/data.rs` (item ids), `sound/` (sound keys), `sprites.rs`
  (prop keys). Generalise the clash test so sound and prop names are checked the same way as blocks.
- **Why first:** Quests (4.5), collections (4.6) and the save lines in 3.8 all need stable ids.
- **Looks:** None.
- **Acceptance and tests:** `catalog::clashes` is empty. Every recipe ingredient resolves. Every sound and prop key
  resolves. A save written by main loads unchanged.
- **Owned files:** `catalog.rs`, `ids.rs`, `gameplay/data.rs` (ids only), `sound/` (keys only).

### 3.8 Saves

- **What:** Add lines to `player.sav` version 2. Missing lines take a default, so no version bump is needed unless a line
  changes shape. New lines: `button` (#325), `drop` (3.5), `quest` (4.5), `collected` (4.6, a list of ids). Crops are cells,
  not player state, so they go in `crops.txt` in the world folder, like the block-edit regions.
- **How:** `save/codec.rs`, `buttons/save.rs`, a small `crops.rs` save beside `farming.rs`. Document in `docs/game/SAVES.md`.
- **Looks:** None.
- **Numbers:** A `collected` line of 200 ids stays under 4 KB (about 20 bytes an id).
- **Acceptance and tests:** A version 2 save from main loads. Each new line round-trips. A damaged file is still set aside,
  not overwritten. A file from a newer version is still refused.
- **Owned files:** `save/codec.rs`, `buttons/save.rs`, `docs/game/SAVES.md`.

### 3.9 Stat and gear loop (#95, after D1)

- **What:** Gear layers from #95: one tool per skill, three armour pieces, two accessories, and reforges. A reforge rolls one
  prefix and costs Gem Dust plus three of the item's base material. Lock keeps one roll for a Gem Dust fee.
- **How:** `gameplay/reforge.rs` (prefixes, rolls), `gameplay/data.rs` (gear rows), `gameplay/stat.rs` (the families as the
  stat catalogue, per D1), `gameplay/pipeline.rs` (effects). Gear items take ids from 3.7.
- **Looks:** Gear icons use `item-models`. Tint by rarity (existing `theme::RARITY_*`).
- **Numbers (from #95, placeholder):** Prefixes and relative weights: Swift 14, Keen 12, Lucky 12, Hearty 10, Thrifty 10,
  Mossy 10, Sunlit 10, Gilded 8, Quick 8. Tier 1 and tier 3 values as in #95 (for example Swift +15% and +30% action speed).
  Weights are relative, not percentages; they add to 94.
- **Acceptance and tests:** Over 20,000 rolls, each prefix's share is within 1% of its weight share. Lock keeps one roll.
  A reforge with too few Gem Dust or base items changes nothing. Effects test per prefix.
- **Owned files:** `gameplay/reforge.rs`, `gameplay/stat.rs`, `gameplay/pipeline.rs` (effects), `gameplay/data.rs` (gear rows).

---

## 4. New mechanics

### 4.1 Fishing

- **What:** Cast a rod at water, wait for a bite, press to hook, and catch a fish. Fish feed Collections, Quests and cooking.
- **How:** New `crates/orvale_core/src/fishing.rs` (pure: bite timer, hook window, catch table, perk use). Fish items in
  `gameplay/data.rs`. A new catalogue kind `Fish` in `catalog.rs`. Bobber and fish sprites in a new `sprites/fish.rs`.
  Splash, bite and catch sounds in `sound/`. Input: right-click with a rod facing water (`terrane_app` input). The cast
  pose is animation-characters' area.
- **Looks:** A red and white bobber, 2 by 3 fine voxels, on a thin pale line from the rod tip. A small ring of blue-purple
  ripple particles on the water (existing particle system). A caught fish is a 5 by 2 by 2 fine-voxel model in its species
  colour, held up for a moment. Flat colours, shade stays blue-purple.
- **Numbers:**
  - Cast needs water within 6 blocks in front. Otherwise refused, nothing spent.
  - Bite wait: 2.0 to 6.0 s, times (1 − Fishing Speed), with a floor of 1.0 s.
  - Hook window: 0.6 s after the bobber dips. A miss means the fish gets away, with a 1 s cooldown.
  - Catch table (weights out of 100, placeholder): Minnow 45 (Common), Perch 30 (Common), Trout 15 (Uncommon), Pike 7 (Rare),
    Old Boot 3 (Common, no value).
  - Fishing XP: 2 per fish, 1 for the boot. Pearl comes only from the Fishing button, not from catches.
- **Acceptance and tests:** Catch weights total 100. Bite wait stays in bounds at 0 Fishing Speed and at the cap. Histogram
  over 20,000 rolls within 1% of weights. Cast refused with no water. Hook window with a fixed clock. A fish in the bag
  survives a save round trip. Capture preset `fish_cast` and a PC check (water and ripple are GPU-visible).
- **Owned files:** `fishing.rs` (new), `gameplay/data.rs` (fish rows), `sprites/fish.rs` (new), `sound/` (fish sounds).
  The cast pose belongs to animation-characters; the bite prompt HUD to menus-ui.

### 4.2 Farming crops

- **What:** Till, plant, grow and harvest. Three crops at first: Wheat, Turnip and Pumpkin (*placeholder names*).
- **How:**
  - New `crates/orvale_core/src/farming.rs` (pure: stages, growth by season, yield).
  - `placement.rs`: a hoe turns grass or dirt into tilled earth. A seed is planted on tilled earth.
  - One new block, "tilled soil", in the `terrane_core` registry. Its name is generic (no Orvale names in the engine).
    Generation does not emit it, so the digests should not change; check them anyway.
  - Crop stage props in `terrane_props`, generic. Crop state saved in `crops.txt` (3.8).
  - The village's wheat rows are generated scenery and are not changed.
- **Looks:** Four stages per crop, as fine-voxel props on the tilled soil: sprout, young, ripe. Wheat ripens gold, Turnip
  shows a white top, Pumpkin ripens orange. A stage change swaps one prop. The terrain mesh does not rebuild.
- **Numbers:**
  - Seed: 1 seed to plant. Seeds drop from grass at 1 in 12 (placeholder).
  - Growth: 3 stages of 60 s game time each in Spring and Summer. Autumn at half speed. Winter stops growth.
  - Harvest: break a ripe crop by hand or hoe. Yield 1 to 2 crop items, and 1 in 4 for an extra seed.
  - Double Crop (3.1, 4%) doubles the yield roll.
  - Unripe crops are refused, nothing is taken.
- **Acceptance and tests:** Stage count with a fixed clock. No growth in Winter. Yield distribution. Unripe harvest refused.
  Stage change swaps a prop with no terrain remesh (a counter in a test). Digests for seeds 7, 2026 and 1 unchanged.
- **Gate:** Do not merge until the open GPU question (plant stall of 0.8 to 1.6 s near crops, from the 4 Dec ledger) is
  measured on the PC with the `plants_*` presets. Crops add many prop changes and may make it worse.
- **Owned files:** `farming.rs` (new), `placement.rs`, `crops.rs` (save, new), `sprites/crops.rs` (new), the one block
  in the `terrane_core` registry (coordinate with world-immersion). `ground.rs` only if the crop sprite needs it.

### 4.3 Ores and Mining

- **What:** Ores break into items: Coal Lump, Iron Ore, Gold Nugget. Mining's perk (3.1) doubles ore rolls. Smelting Iron Ore
  into bars at a Kiln is a later step (#95), not this one.
- **How:** `gameplay/loot.rs` (ore yield table), `gameplay/data.rs` (three items and their rarity rows in `rarity.rs`),
  `mining.rs` (the Double Ore hook from #325), `catalog.rs` (ids).
- **Looks:** Items use `item-models`. A gold nugget is tinted in the Rare colour from `theme::RARITY_*`.
- **Numbers (placeholder):** Coal Lump 1 (Common). Iron Ore 1 (Uncommon). Gold Nugget 1 (Rare). Mining XP: 3 per ore, 1 per
  stone. The current yield table was not read in full for this plan, so confirm it in `loot.rs` before tuning.
- **Acceptance and tests:** Ore gate table unchanged (existing tests). Double Ore averages within 1% over 20,000 rolls. Every
  ore item has a rarity row (test in `rarity.rs`).
- **World check:** Ore *generation* does not change in this item. Run the digests for seeds 7, 2026 and 1 to show it.
- **Owned files:** `loot.rs`, `mining.rs`, `gameplay/data.rs` (ore rows), `rarity.rs` (ore rows).

### 4.4 Combat and enemies

- **What:** Night-time hostile creatures outside the starting ring, and a sword that fights them. Death sends you home with
  nothing lost.
- **Creatures (placeholder names):**
  - **Thornling:** tier 2 ring. Walks at night, 150 blocks or more from spawn.
  - **Mossback:** tier 3 ring. 300 blocks or more from spawn.
  - Nothing spawns within 150 blocks of the spawn plaza, so the starting village stays safe.
- **How:**
  - New `crates/orvale_core/src/combat.rs` (pure: HP, damage, enemy state machine, spawn rules). No graphics.
  - The spawn pass lives in `crates/orvale_core`, called from `orvale_game`. Entities are drawn through `terrane_props`
    (generic), so `terrane_app` gains no game names.
  - Swords as gear rows in `gameplay/data.rs`.
  - Enemy sprites in `sprites/enemies.rs`. Hit and hurt sounds in `sound/`.
  - Swing: left-click. A sword swing hits an enemy in reach first, otherwise it breaks blocks as now.
- **Looks:**
  - Thornling: a bramble ball of about 14 by 12 fine voxels in moss green and dark purple, with two glowing eyes. Shade stays blue-purple.
  - Mossback: a mossy boulder with legs, about 1.6 blocks tall.
  - Hit flash: the model blinks light for 0.1 s. A damage number floats up and fades like the button line's "+1 Grain".
- **Numbers (placeholder):**
  - Player HP 100 (the Health attribute base in `buttons::Attribute`). Regen 2 HP/s after 5 s with no hit.
  - Strength base 10: damage × (1 + Strength / 100). Defense base 0: damage taken × (1 − Defense / (Defense + 100)).
  - Sword base damage 8 (wood), 12 (stone), 16 (iron). Swing 0.6 s.
  - Thornling: 20 HP, hits 3 every 1.5 s, walks 2 blocks/s, sees you at 12 blocks, despawns after 60 s out of range.
  - Mossback: 60 HP, hits 6 every 2 s, walks 1.2 blocks/s, sees you at 16 blocks.
  - Spawns: night only. At most 3 per 32 by 32 block area. Never in Creative or Spectator.
  - Death: respawn on the plaza at full HP. Bag and XP kept (the 3 Dec "nothing lost to death" rule).
  - The Combat button is unchanged. Combat XP Increase (3.1) applies here.
- **Acceptance and tests:** Damage table (Defense 100 halves damage; Strength 100 doubles). Spawn exclusion radius. Spawn cap.
  Death keeps the bag. Regen timing with a fixed clock. Enemies and HP are not written to the save. Combat XP Increase test.
  Capture preset `enemy_thorn`, and a PC check.
- **Performance:** Run `propbench` with 3 enemies in a grass meadow. The per-area cap keeps frame cost bounded.
- **Owned files:** `combat.rs` (new), `sprites/enemies.rs` (new), `gameplay/data.rs` (swords), `sound/` (combat sounds),
  the spawn pass in `crates/orvale_core`. The swing pose is animation-characters' area. The health bar HUD is menus-ui or `orvale_game`.

### 4.5 Quests

- **What:** Quest lines in the Hearthbook Quests tile. Three lines of five steps to start. Each step has a goal and a reward.
  Example lines (placeholder): The Plank Line (craft 4 planks, then 8 sticks), The Field Line (harvest 5 Wheat), The Lake
  Line (catch 3 fish), The Mine Line (break 20 stone).
- **Goal types:** `Craft{item, n}`, `Harvest{crop, n}`, `Catch{fish, n}`, `Break{block, n}`, `Kill{enemy, n}`, `SkillLevel{skill, n}`.
- **How:** New `crates/orvale_core/src/quests.rs` (goals, rewards, progress rules). Counters in `gameplay/profile.rs`. Lines in
  `save/codec.rs` (3.8). Completion uses the toast system (`docs/game/TOASTS.md`). The Hearthbook page is menus-ui.
- **Looks:** A quest card in style 2 (sharp corners, lined border, gold accents). A gold progress bar. A completed step gets a gold tick.
- **Numbers (placeholder):** Step rewards are 1 to 3 items and 20 Hearth XP. Finishing a line gives 100 Hearth XP.
- **Acceptance and tests:** Each goal type fires once at its count. Completing a step twice grants once. Progress survives a
  save round trip. Old saves start at zero. A full bag holds the reward until there is room, so it is never lost.
- **Owned files:** `quests.rs` (new), `gameplay/profile.rs` (counters), `save/codec.rs` (quest lines), `hub/mod.rs` (quest data only).

### 4.6 Collections

- **What:** Every catalogue entry of kind block, material, fish, crop, critter or gear has a slot. A slot fills on first pickup
  (or on first sighting, for critters). Milestones give Hearth XP.
- **How:** New `crates/orvale_core/src/collections.rs` (the set of ids, milestone rules). The kinds come from `catalog.rs`. The
  `collected` line is in 3.8. The Hearthbook Collections page is menus-ui.
- **Looks:** A grid of item icons per kind. Undiscovered slots are dark silhouettes in blue-purple (never black).
- **Numbers (placeholder):** Milestones at 10, 25, 50 and all of a kind, giving 25, 50, 100 and 200 Hearth XP.
- **Acceptance and tests:** No duplicate slots. Every fish, crop and critter in the catalogue has a slot (a test, like the
  catalogue clash test). A milestone fires once. Set round-trips through a save.
- **Depends on:** 3.7 (ids).
- **Owned files:** `collections.rs` (new), `catalog.rs` (kind list only), `save/codec.rs` (collected line).

### 4.7 Calendar and seasons

- **What:** The Calendar tile shows the season (with its colour), the day of the season, the time of day, days until the next
  season, and the crop stages in the ground. Seasons change crops (4.2). The season rules from Nate's 3 Dec memory apply:
  one world-wide clock; a new world starts in Autumn; only green-grass biomes and oak and birch leaves change colour with the
  season; winter brings snow; summer sun is a little brighter.
- **How:**
  - `seasons.rs`: names, colours, the crop growth rule for each season, and a season-change event.
  - `terrane_core/src/sky.rs`: the clock. Read-only here. The sky thread owns it.
  - `hub/mod.rs`: Calendar data. The page is menus-ui.
  - Toast on season change (`TOASTS.md`).
  - Recolouring is rendering and world-immersion work, not this plan's.
- **Looks:** The season pill already uses `seasons::COLOURS`. The Calendar card uses the same colour as its accent.
- **Numbers:** Season length from `sky::Calendar` (D3). Season change gives a bundle of crop seeds: 3 of each crop
  (placeholder). New worlds start in Autumn (`START_SEASON` = 2).
- **Acceptance and tests:** The season from `WorldTime` matches the index into `seasons::NAMES`. The season changes on the right
  day. A new world starts in Autumn. Crop growth stops in Winter. Per season, a capture of one green-grass view (the rendering owner checks the colour).
- **Owned files:** `seasons.rs`, `hub/mod.rs` (Calendar data), the toast call. Not `sky.rs`.

---

## 5. Build order and threads

Order, with each step's dependency:

1. Land #325. Settle D1 (decision card to Nate).
2. 3.7 IDs part 2 (small, unblocks 3.8, 4.5, 4.6).
3. 3.8 saves: `drop`, `button`, `quest`, `collected` lines, and `crops.txt`.
4. 3.5 drops survive quitting.
5. 4.2 farming and the crop rules in 4.7.
6. 4.1 fishing.
7. 4.3 ores, and the perks in 3.1 finished.
8. 4.5 quests, 4.6 collections, 4.7 calendar page data.
9. 4.4 combat, last of the new mechanics. Start it after the PC GPU check of the open questions.
10. 3.9 gear loop, after D1 is settled.

Threads at a time (Nate's pace is 3 or 4): **Thread A** crops (4.2, 4.7 crop rule); **Thread B** fishing (4.1);
**Thread C** ids and saves (3.7, 3.8, 3.5); **Thread D** quests and collections logic (4.5, 4.6). Ores, combat and gear wait.

File collisions to plan around:

- `sprites.rs` is shared by fish, crops and enemies. Split it into `sprites/` modules (fish, crops, enemies) before two threads add sprites.
- `hub/mod.rs` is read by every hub page. Keep each thread's change to its own data function.
- `character.rs` is animation-characters'. Cast, swing and button pose changes go through them.
- `ground.rs` and the block registry are world-immersion's. The tilled soil block (4.2) needs their OK.
- `menu/` and the HUD are menus-ui's. This plan only defines data and rules that the pages read.

---

## 6. Acceptance for every item

- `cargo test --release -p orvale_core` and `cargo test --release -p terrane_core` pass. The boundary guard passes with no new `KNOWN_BREAKS`.
- Anything that changes the world (the tilled soil block, any ore change) runs digests for seeds 7, 2026 and 1 and shows what changed.
- Anything the eye judges adds a capture preset. Run it, look at the PNGs, and post them to Nate. The PC runs the GPU check after merge
  (`docs/WORKFLOW.md` section 3).
- Numbers are placeholders until the balance pass. Each thread writes its numbers into its decision file.
- Old version 2 saves still load (tested in 3.8).
- Each PR says what was run and what was only read. "Compiles, tests pass" is not "plays well".

---

## 7. Weak spots, said plainly

- **Two stat models already exist on main** (the old six-action pipeline and the button line). Until D1 is settled, every new mechanic
  risks adding a third. That is the biggest risk in this plan.
- **Almost every number is a guess.** No playtest has checked any of them. Expect the balance pass to change most of the table.
- **Crops and enemies both cost frame time.** The open plant-stall question must be measured on the PC before crops ship.
- **Ground drops are lost on quit.** That would make fishing and harvest feel broken. Fix it (3.5) before 4.1 and 4.2 ship.
- **`sprites.rs` is one shared file.** Split it first, or three threads will collide on it.
- **#95 is a draft and not on main.** If D1 picks A, #95's actions section needs a rewrite before it can merge.
- **Hearthbook tiles outnumber the systems.** Pets, Talismans, Prestige, Warps and Storage tiles have no design here.

---

## 8. Not planned here, and open

- Tool durability. Ask Nate before adding it.
- The Chill meter from #95. It needs a decision: sit beside HP, or replace it?
- Pets, talismans, prestige and warps (tiles exist; no design in this plan).
- Smelting at a Kiln, and village buildings from #95 (Smithy, Kiln, Tavern, Well, Barn). Later plan.
- Seven landmark bosses from #95. Later plan.
