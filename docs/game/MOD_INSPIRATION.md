# Orvale: mod inspiration

Status: **proposal, docs only.** Written 10 Dec 2026 for Nate. Nothing here is decided until Nate says so in a
`VISION.md` line or a decision file. This is the companion to `ROADMAP.md`. The top five engine and play picks live there,
so this file only repeats them where a mod is the clearest example.

## How to read this

- **Impact** is how far the idea moves Orvale's goals: quality of life (QoL), gameplay expansion, looks. H, M or L. Judged from the repo docs.
- **Effort** is a judgement from the repo docs, not an estimate. S is one module, a few days. M is a feature across two to four modules, often with new save fields. L is a new system or engine work.
- **Overlap** names work already planned or in flight (recipe viewer, calendar, options search, F3 overhaul, launcher patch notes, graphics presets, crash reporter, bushy leaves). Those are not re-proposed here. The note says what to add to them.
- **Sources** are numbered [M1] to [M18] at the end. Mod facts come from search excerpts of those pages. I did not open every page in full, so check a number before you build on it.
- I did not run the game. I read docs and grepped code for the overlap checks. The effort column has not been checked against the code.

## What Orvale already has

So that no pick duplicates a planned system:

- **Hearthbook hub** has tiles for Collections, Recipe Book, Quests, Calendar, Storage, Talismans, Workbench and Waystones (`docs/game/HEARTHBOOK.md`). Quests, companions and waystones are not built yet.
- **Recipes**: crafting grid with shift-click, and a Recipe Book read from the static `recipe::all()` list. There is no unlock state yet, and "Buffs: none exist yet" (`docs/plans/player-data-store.md`, line 19).
- **Map and journal** is planned with a "Set waypoint" action (`docs/game/GAME.md`, line 101). The top-down map exists.
- **Tooltips** already show stat breakdowns, and there is a tooltip source for the world (`crates/orvale_game/src/hud_tip.rs`).
- **Block ids** are u8 until the u16 widening lands. Stairs, slabs and doors wait on it (`ROADMAP.md`, G12).
- **Villagers** are ambient only and not saved (`VISION.md`). Any critter should follow the same pattern.
- **Biomes**: each new biome must touch four files (project memory, `biome-checklist`).

Already covered or in flight, so not picked here: Sodium and Iris (graphics presets are in flight; the lesson is one stable renderer path, below), Distant Horizons (`ROADMAP.md` pick 2), and the recipe viewer itself (we add to it in pick G3).

---

## 1. Quality of life

| Rank | Idea | Inspired by | Impact | Effort | Overlap and fit |
|---|---|---|---|---|---|
| Q1 | **Look-at info line.** One line under the crosshair: the block or critter's name, the skill that mines it, and its drop. | Jade [M5], WTHIT [M6] | M | S | `hud_tip.rs` already draws world tips. Keep this player-facing. The F3 overhaul stays a debug view. |
| Q2 | **Waypoints and a death marker** on the map. Create a waypoint, list them, and mark where you died. | Xaero's Minimap [M2] (waypoints, deathpoints, distance, sets) | H | S to M | "Set waypoint" is already planned (GAME.md line 101). Add the death marker to that work. Check the current death-drop rule first; I did not read it. |
| Q3 | **Lookups in the recipe viewer.** "Uses of this item" (press U), favourites, and a recipe tree that totals the raw cost of a chain. | EMI [M3], JEI [M1] | H | S to M | Add these to the in-flight recipe viewer. Do not start a second one. "Uses" is a reverse index over `recipe::all()`, so it needs no save data. |
| Q4 | **Pack sort and drag-spread.** A sort button, and a right-drag that spreads a stack across empty slots. | Quark [M7] (sort, insert, extract), Mouse Tweaks [M9] | M | S | Shift-click exists. Read the Pack input code before scoping. Part of the drag may already be there. |

Notes on the rest of the QoL field:
- **Sodium** [M15] is a renderer replacement. A wiki page [M15] says it often gives 2 to 5 times the frame rate. That is a third-party claim, not measured here. The lesson for Orvale is to keep one renderer path with a few presets, which the three quality presets in `VISION.md` already do. Do not add shader packs.
- **JEI** [M1] and **EMI** [M3] are the reference for recipe lookup. EMI's recipe tree is the one feature Orvale lacks (Q3).

## 2. Gameplay expansion

| Rank | Idea | Inspired by | Impact | Effort | Overlap and fit |
|---|---|---|---|---|---|
| G1 | **Cooking with timed buffs.** A cooking pot and cutting board turn Farming and Foraging crops into meals. A meal gives a timed bonus to a stat such as Speed or Health, shown in the HUD. | Farmer's Delight [M4] (cooking, workstations, food, soil) | H | M | Fills the biggest gap: buffs do not exist (player-data-store line 19). Cooked Trout is already a planned recipe (`systems-mechanics.md` line 106), and fish feed cooking (line 177). Buffs can reuse the stat attributes that already exist. Cap how many buffs stack. |
| G2 | **Waystones.** Craft stone pillars that record a spot. Travel between recorded spots for XP that scales with distance. A portable Warp Stone that loses durability per trip. | Waystones [M8] (XP by distance, Warp Stone durability, no cooldown) | H | M | The Waystones tile is already on the Hearthbook layout. Gate travel by Hearth Level so it is a progression unlock, not free travel. Player-built waystones do not touch the seed, so generation stays deterministic. |
| G3 | **A quest book.** Chapters, and quests hidden until their prerequisite is done. Team play can come later. | FTB Quests [M10] (hidden until prerequisites, chapter layout) | H | M | The Quests tile is already in the hub. Fits "unlocks come in groups at low levels" (`VISION.md`). Quests need a save field, so this waits on `player-data-store`. |
| G4 | **A narrow processing chain.** Three visible machines (crusher, press, mixer). Each shows its state and what it is doing. No belts, no moving parts. | Create [M11] (visible machines, brass as a step) | H | L | Overlaps `ROADMAP.md` pick 4. Full contraptions are an engine-scale job. Start stationary, then add belts later. |
| G5 | **Six critters with one purpose each.** Fine-voxel animals (about 1/10 block), each with one drop or one use. | Alex's Mobs [M12] (89 mobs, each with a function or drop; "no purely aesthetic creature") | M | M per critter | Fits the fine-voxel rule for critters. Ambient only, with no saves, as with villagers. The "one purpose" test is worth keeping. Start with six, not eighty-nine. |
| G6 | **Simple harvest.** Right-click a grown crop to harvest and replant it. | Quark [M7] (Simple Harvest) | M | S | Farming is built (`docs/plans/farming.md`). Check that right-click does not already do this. |
| G7 | **A glowing cave biome as one landmark.** | Quark [M7] (Glimmering Weald) | M | L | Blocked on Nate's answer about caves (open question 1). Listed so it is ready. |

## 3. Looks

| Rank | Idea | Inspired by | Impact | Effort | Overlap and fit |
|---|---|---|---|---|---|
| L1 | **Landforms, not a larger biome count.** Canyons, amplified mountains, and painted biome edges. | Terralith [M13] (new terrain types, updates vanilla biomes, vanilla blocks only) | H | L | Overlaps the worldgen overhaul (landforms and rivers, project memory). Terrain cost is already high: 3,056 chunks took 32.6 G instructions (ROADMAP, 7 Dec callgrind). Bench before and after. |
| L2 | **Decorative block set in code-generated art.** Vertical slabs, hedges, leaf carpets, lanterns, stools. | Quark [M7], Supplementaries [M14] (blocks that fill vanilla's gaps) | M | M | Art stays code-generated per face, in the sunset palette with the blue-purple shade. Slabs and stairs wait on u16 block ids. |
| L3 | **Per-biome palette and village theme.** More variety from tint and plants in the biomes Orvale has, not from more biomes. | Biomes O' Plenty [M18] (variety; I did not open its pages) | M | M | `docs/game/VILLAGE_PALETTE.md` exists. The spawn biome already comes from the seed. Cheaper than new biomes. |
| L4 | **Warm light that tints nearby fog and shadow.** Lanterns already exist as a model block. | Quark glowing caves [M7] | M | M | Reuses the lantern model block (project memory). Keep fog into sky colour. |
| L5 | **Metal palette for machines.** If G4 lands, machines get a brass and andesite look that still follows the sunset palette. | Create [M11] (brass, andesite) | L | S | Only worth doing with G4. |

## Things I would not copy

- **Shader packs** (Iris [M16]). Iris needs per-mod compatibility work, and Orvale's goal is one stable renderer path. Recommend no.
- **A public mod API.** Terrane is an engine with a boundary guard, and an API is a large engine commitment. This is a decision for Nate, not for this doc. Recommend no for now.
- **Saved villagers or villager trading.** `VISION.md` says no to saved villagers.
- **Copying art, code or assets.** Copy mechanics only. All art stays code-generated (the rule in `BLOCK_ART.md`).

## Top ten picks

Ranked by impact, with effort as the tiebreak:

1. **G1 Cooking with timed buffs.** High impact, medium effort. Fills the buff gap.
2. **G2 Waystones on the hub.** High impact, medium effort. The tile is already there.
3. **G3 Quest book on the Quests tile.** High impact, medium effort. Matches the unlock-groups design.
4. **Q2 Waypoints and death marker.** High impact, small to medium effort. Extends the planned "Set waypoint".
5. **Q3 Recipe lookups (uses, favourites, recipe tree).** High impact, small to medium effort. Adds to the in-flight viewer.
6. **Q1 Look-at info line.** Medium impact, small effort. Uses the existing tooltip source.
7. **G4 Narrow processing chain.** High impact, large effort. Overlaps ROADMAP pick 4; start stationary.
8. **G5 Six critters with one purpose.** Medium impact, medium effort per critter.
9. **L1 Landforms, not more biomes.** High impact, large effort. Bench the cost first.
10. **Q4 Pack sort and drag-spread.** Medium impact, small effort.

Dependencies to schedule: u16 block ids (G4, L2), the player data store (G2, G3, buffs in G1), and Hearth Level (G2 gating).

## Open questions for Nate

1. Do you want cooking buffs to be timed, or permanent until you eat the next meal?
2. Should Waystones cost XP (G2) or only durability on the Warp Stone?
3. Is a public mod API off the table for good, or is it a later question?

## What I did not check

- I did not open each mod page. Facts come from search excerpts, and the excerpts sometimes show several Minecraft versions.
- Inventory Profiles Next, AppleSkin and Biomes O' Plenty are not sourced here. I did not open their pages, so I left them out of the picks.
- Effort ratings come from the docs and a few greps. Nobody has read the Pack input code, the death-drop rule or the renderer for this pass.
- No PC or Mac run. Nothing here is seen running.

## Sources

- [M1] Just Enough Items (JEI), CurseForge: https://www.curseforge.com/minecraft/mc-mods/jei
- [M2] Xaero's Minimap, CurseForge: https://www.curseforge.com/minecraft/mc-mods/xaeros-minimap
- [M3] EMI, Modrinth: https://modrinth.com/mod/emi ; EMI guide: https://craftdownunder.co/guides/mods/emi
- [M4] Farmer's Delight, CurseForge: https://www.curseforge.com/minecraft/mc-mods/farmers-delight ; wiki: https://farmersdelight.fandom.com/wiki/Farmer%27s_Delight_Wiki
- [M5] Jade, CurseForge: https://www.curseforge.com/minecraft/mc-mods/jade
- [M6] WTHIT, CurseForge: https://www.curseforge.com/minecraft/mc-mods/wthit
- [M7] Quark: https://quarkmod.net/ ; guide: https://www.minecraft-guides.com/mod/quark/
- [M8] Waystones, CurseForge: https://www.curseforge.com/minecraft/mc-mods/waystones ; guide (Warp Stone, XP by distance, modifiers): https://www.minecraft-guides.com/mod/waystones/
- [M9] Mouse Tweaks, OpenEye: https://openeye.openmods.info/mod/mousetweaks/2.8
- [M10] FTB Quests docs: https://docs.feed-the-beast.com/mod-docs/mods/suite/Quests/
- [M11] Create, wiki (brass): https://create.fandom.com/wiki/Brass ; getting started: https://createmod.com/guides/guide_getting_001
- [M12] Alex's Mobs, CurseForge: https://www.curseforge.com/minecraft/mc-mods/alexs-mobs
- [M13] Terralith, CurseForge: https://www.curseforge.com/minecraft/mc-mods/terralith ; Modrinth datapack: https://modrinth.com/datapack/terralith
- [M14] Supplementaries, CurseForge: https://www.curseforge.com/minecraft/mc-mods/supplementaries
- [M15] Sodium, Modrinth: https://modrinth.com/mod/sodium ; CurseForge: https://www.curseforge.com/minecraft/mc-mods/sodium
- [M16] Iris Shaders: https://irisshaders.dev/ (cited in `ROADMAP.md`)
- [M17] Distant Horizons, CurseForge: https://www.curseforge.com/minecraft/mc-mods/distant-horizons (cited in `ROADMAP.md`)
- [M18] Biomes O' Plenty, mentioned in a Reddit thread only: https://www.reddit.com/r/feedthebeast/comments/1xzg4da/biomes_o_plenty_terralith_or_both/ (no claims taken from it beyond its existence)
