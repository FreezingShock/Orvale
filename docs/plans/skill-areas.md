# Skill areas and zones: plan

Status: **plan only, no code.** Written 5 Dec 2026 by the "Plan the skill areas and zones" thread, checked against
`origin/main` at `d73f293` (#328). Each item is a hand-off for a later thread. Owned files are the files that thread may
edit. Numbers marked *placeholder* are first picks for the balance pass. Names marked *placeholder* are working names.
Nothing here was run or rendered (see section 9).

Read with `docs/plans/world-immersion.md` (placement rules, W1 spawn biome, W2 landmarks) and
`docs/plans/systems-mechanics.md` (button line, tiers, fishing, farming, ores, combat).
`docs/plans/skill-stats.md` is named by the coordinator as the systems thread's file. It is **not on main** yet, so this
plan does not cite it. Where the two plans disagree, section 7 says so.

---

## 0. What the check found

1. **No caves exist.** A grep for `cave`, `cavern` and `tunnel` in `crates/terrane_core/src` and `crates/orvale_core/src`
   finds nothing. Mining below ground is flat terrain today, so caves are new worldgen and change every seed's digest. Nate asked for caves and the huge cavern himself (5 Dec), so that change is accepted and gets a re-baseline step (section 4).
2. **Trees are capped.** `TREES.md` says trees grow up to 6 blocks sideways (`MAX_REACH`) and 18 blocks up
   (`MAX_HEIGHT`), and planting scans neighbouring cells. Bigger trees mean a wider scan, which is a cost item.
3. **Landmarks are placed once by a search.** `crates/terrane_core/src/plan.rs` has `UNIQUE` (7 kinds). Each slot tries
   24 sites and scores them by ground height only (world-immersion W2). The skill areas below reuse the same idea with a
   new salt, not a copy of the landmark code.
4. **Only ores have a level gate.** The gate today is the pick tier (wood, stone, iron). Skill-level gates do not exist yet.
   The button line (#285 on main, save and tiers in #325) supplies the level.
5. **Fishing, farming and combat code is absent** (systems-mechanics section 1). Crop rows in the village are scenery
   from generation, not crops.
6. **Stat model disagreement.** D1 is settled (coordinator, 5 Dec): the button line is the live model, with the 6 skills and many stats each, per
   PR #335 and `docs/plans/skill-stats.md`. The 50-stat, 8-family catalogue from #95 is superseded. The tiers below read "the skill's level" and do not depend on the stat count.

---

## 1. Rules every area follows

- **Pure placement.** A block's content is a function of the seed and its world position only. A zone lookup may read
  its own grid cell and the cells next to it, but never chunk state or what was loaded first. `tests/load_order.rs`
  must pass with each new area.
- **Two placement kinds.**
  - *Grid zones* repeat: ponds, cave pockets, grove patches, crop fields. Each grid cell (512 blocks) holds at most one
    zone of each kind, chosen by hash.
  - *Unique zones* exist once per world, like landmarks: the Deepdelve, the Deep Mere, the Hollow Giants, the Hollow Camp.
    They are planned once, with their own salt block, and must not overlap a landmark or the spawn pad (tests).
- **Engine and game split.** Generic primitives go in `terrane_core` (`zone.rs`, `cavity.rs`) with no game names. All
  names, tiers, tables and gates go in `crates/orvale_core/src/areas/`. Do not add a `KNOWN_BREAKS` entry (CLAUDE.md).
- **Distance rings set tiers.** Tier is chosen by straight-line distance from the origin, measured on X and Z:
  - Ring 0: 0 to 60 blocks (the village; no skill area above tier 1).
  - Ring 1: 60 to 150 blocks.
  - Ring 2: 150 to 300 blocks.
  - Ring 3: 300 blocks and beyond.

  Combat rings reuse these numbers from `systems-mechanics.md` 4.4 (Thornling at 150, Mossback at 300).
- **Soft gates.** A level gate limits what a zone gives (ore rolls, crop tier, enemy spawns, a fish's weight). It never
  walls off ground. Nobody is stopped from walking in. The one exception is a physical refusal already in the design
  (a cast with no water, a tool too weak for an ore).
- **Fixed points** (CLAUDE.md, world-immersion section 1): all Rust; `terrane_core` with no dependencies; no textures,
  flat palette colours only; grid-snapped shadows; fog into the sky colour; shade blue-purple, never black; sea level 47;
  leaves and ground grass share one colour per biome; spawn village at the origin; terrain endless.
- **Inland water is not sea.** Ponds, lakes and cave lakes have their own flat level. They do not use sea level 47, and
  WA1's three-band water colour (world-immersion) applies to them as written.
- **Digests.** Any item that changes the world runs `digest` and `worldmap` for seeds 7, 2026 and 1 and reports the
  changed lines (world-immersion section 1). Items that change no world show equal digests.
- **Grouped unlocks at low levels.** Levels 0 to 10 unlock in groups, so early progress is quick and easy to read: one step
  opens several early items at once. Higher levels unlock one thing at a time. Each gate must be reachable by the button
  line's stat rate (balance pass; placeholder numbers).
- **Grass stays dense.** Every area keeps its ground and tall grass, using the grass spec (`/mnt/project-files/grass-research/grass-spec.md`).
  Nate's reference is Minecraft's grass density. Areas do not switch grass off to save frame time: distance thinning (R5) does that.
- **Look for every area.** Flat palette colours. A new block gets its colour in the palette table, not a texture.
  Captures use the existing capture presets, and each visual item adds presets in `presets()`
  (`crates/terrane_app/src/capture.rs`).

---

## 2. Shared primitives (build first)

### Z1. Zone planner (generic)

- **What.** A pure function `zone_at(seed, x, z) -> Option<ZoneId>` for grid zones, and a planned list for unique zones.
  Each zone has `kind: u16`, a centre, a radius, and a feather width. The feather is how the zone's ground blends out
  (see W1 for the same idea on the spawn pad).
- **How (files).** New `crates/terrane_core/src/zone.rs`. Unique zones use the same search as `plan.rs`, with a new salt
  block. Salts go in `salt.rs` as one appended block (see section 5 on the shared file).
- **Numbers.** Grid cell 512 blocks. Hash decides whether a cell has a zone of a kind and where, so the test is nine
  hash reads per column at most. Column cost is cached per chunk column by the existing generator.
- **Perf budget.** Under 1 µs per column (*placeholder*, to measure with `bench 7`). `bench 7` load within +3%.
- **Acceptance.** Test that `zone_at` is the same for two chunk orders. Test that each unique zone appears once inside
  the search radius. Test that no zone overlaps the spawn pad or a landmark.
- **Owned files.** `terrane_core/src/zone.rs` (new), `terrane_core/tests/zone.rs` (new), `salt.rs` (one appended block).

### Z2. Cavity primitive (generic)

- **What.** A pure function `in_cavity(seed, x, y, z, zone) -> bool`: a 3D noise threshold, limited to the zone's box and
  the cavity's own ellipsoid. Outside the box it returns false without evaluating noise.
- **How (files).** New `crates/terrane_core/src/cavity.rs`. The generator calls it for blocks inside the zone box only.
- **Look.** Cavity walls are plain stone, shade blue-purple, with no new colour.
- **Perf budget.** Noise evaluated only inside zone boxes. Chunks with no zone pay one box test per zone (under 0.05 µs).
  Cave-chunk generation under 2x of a plain chunk (*placeholder*).
- **Acceptance.** Test that a cavity's blocks are identical from two chunk orders. Digests change only inside cavity
  boxes (checked by diffing a 128-block window).
- **Owned files.** `terrane_core/src/cavity.rs` (new), `terrane_core/tests/cavity.rs` (new).
- **Shared-file risk.** Caves change `terrain.rs`, which is owned by W1 and W3. Z2's generator hook waits for W1 to merge.

---

## 3. The areas

Each area lists: layout, tiers and gates, resources and drops, look, perf budget, owned files, and acceptance captures.
Skill levels are the skill's button stat (the Farming, Foraging, Mining, Combat or Fishing button). Thresholds are
*placeholder*.

### 3.1 Foraging: tree tiers and unique tree biomes

**Layout.** Grove patches are grid zones of 40 to 60 blocks in rings 1 and up. Two unique tree biomes exist once per
world: the Gilded Grove (ring 2, grid-placed) and the Hollow Giants (ring 3, unique).

**Tiers and gates.**

| Tier | Where | Gate (Foraging level) | Trees | Height |
| --- | --- | --- | --- | --- |
| F1 Meadow Groves | Rings 0 to 1 | 0 | Existing oak and birch, as now | Current |
| F2 Pine Tiers | Ring 1 | 10 | Existing spruce and pine, taller top tiers | Up to 24 blocks |
| F3 Gilded Grove | Ring 2 (grid) | 20 | New gold-leaved birch-form tree; its own grass colour | 26 to 30 blocks |
| F4 Hollow Giants | Ring 3 (unique, one per world) | 35 | Trunks hollow inside, a cavity at the base | 40 to 48 blocks |

**Landscape.** Each grove zone lifts the ground by up to 1.3x its ring height, feathered over 24 blocks. This does not
touch the spawn pad, which W1 owns. The Gilded Grove and the Hollow Giants get their own biome row in the colour table.
A grove's leaves and grass share one colour (fixed point), so gold leaves need a gold grass too, which the biome row
gives. Do not put gold leaves in a biome that keeps green grass.

**Resources and drops.**
- Logs: existing wood, plus Gilded Log (F3) and Heartwood (F4, placeholder). The overlap with the 3 Dec Heartwood and
  Sap idea is recorded in `stat-gear-loop` (superseded, see section 7).
- Sap and the Double Log perk (3.1 of systems-mechanics) roll through `loot::bonus_for_block`.

**Look.** Gilded Grove leaves are flat gold with two darker palette greens for shade. Hollow Giants show a dark trunk
opening with a lit moss floor (flat colour). No textures.

**Cost and tree reach.** F1 and F2 keep the current `MAX_REACH` of 6. F3 keeps 6. F4 needs `MAX_REACH` 10 and
`MAX_HEIGHT` 48, and the scan runs only where a Hollow Giants zone is (the zone lookup comes first). Cap at 12 giants per
chunk.

**Perf budget.** `placebench` at or under 8 µs per chunk outside F4 (current about 6.5 µs on the Linux box, 4 Dec). Inside
F4 at or under 25 µs per chunk (*placeholder*). `bench 7` within +5%.

**Owned files.** `areas/foraging.rs` (new, orvale); the tree planting code (find with `grep -rn MAX_REACH`; not read in this
plan); `gencache.rs` (source list only, since it changes the generated world).

**Acceptance.** `worldmap` and `digest` for seeds 7, 2026 and 1 (F1 unchanged; F2 to F4 show diff lines). Captures:
`grove_pine_tier`, `grove_gilded` (ring 2), `giants_far` (far_view at ring 3). PC GPU check on the Gilded Grove colours.

### 3.2 Fishing: ponds, lakes, cave lakes and one deep mere

**Layout.** Ponds are grid zones in every ring. Lakes are grid zones in ring 1 and up. Cave lakes sit inside cavities from
3.3. The Deep Mere is a unique lake in ring 2 or 3.

**Tiers and gates.**

| Tier | Where | Gate (Fishing level) | Size | Fish (weights out of 100, placeholder) |
| --- | --- | --- | --- | --- |
| P1 Pond | Any ring (grid) | 0 | 6 to 14 blocks across, 2 to 4 deep | Minnow 45, Perch 30, Old Boot 3 |
| P2 Lake | Rings 1 and up (grid) | 10 | 30 to 60 blocks | Trout 15 (adds to the table above) |
| P3 Cave lake | Cavities in ring 2 (grid) | 20 | Flat water inside a cavity, 8 to 20 blocks | Pike 7, Blindfish (new, placeholder) |
| P4 Deep Mere | Ring 2 to 3 (unique) | 35 | 120 blocks across, 12 deep | Mere Eel (new, placeholder), a rare Pearl drop |

The fish weights and bite timing come from `systems-mechanics.md` 4.1 and are not repeated here.

**Landscape.** A pond digs a basin with a flat water level set 1 block below its rim, so the shore reads as ground. A
lake's level is set to its lowest rim. A cave lake's level is set per cavity. Water never runs above the highest rim.

**Look.** Water uses WA1's three flat bands (shallow, mid, deep). Cave lakes add the underwater fog from U1 (teal), and
the shade stays blue-purple. Pond and lake shores use the existing sand colour from the beach palette. Ripples come from
the existing particle system.

**Perf budget.** Water is one surface per zone (no per-block water in open lakes). Ripple particles only within 12 blocks
of the player, capped at 20 live. Deep Mere shoreline under 400 faces per chunk (*placeholder*). `bench 7` within +3%.

**Owned files.** `areas/fishing.rs` (new, orvale: water placement table only, not bite or catch, which are systems 4.1);
`water.rs` and `water.wgsl` are WA1's, so this item waits for WA1 to merge.

**Acceptance.** `digest` for seeds 7, 2026 and 1 (ponds and lakes show diff lines). Captures: `pond_meadow` (P1),
`lake_ring1` (P2), `cave_lake` (P3, inside a cavity), `mere_far` (P4, far_view). PC GPU check for the lake surface and
underwater fog.

### 3.3 Mining: tiered caves, better ores and the Deepdelve

This area is the first real new worldgen (section 0, item 1). Caves are in every ring, and the Deepdelve is the big one.

**Layout.** Cavities are grid zones with a 3D noise threshold (Z2). Each cavity has a shaft to the surface in about one
grid cell in three, so each cave can be found on foot. The Deepdelve is a unique cavity in ring 2.

**Tiers and gates.**

| Tier | Where | Gate (Mining level) | Cave shape | Ores (pick tier needed) |
| --- | --- | --- | --- | --- |
| M1 Shallow Pockets | Rings 0 to 1 (grid) | 0 | Small pockets, 3 to 6 blocks across, 6 to 20 blocks deep | Coal Lump (wood pick), stone |
| M2 Iron Galleries | Ring 1 (grid) | 10 | Tunnels, 2 to 3 blocks wide | Iron Ore (stone pick); Gem Dust in gallery walls |
| M3 Gilded Deeps | Ring 2 (grid) | 20 | Galleries with cave lakes (P3) | Gold Nugget (iron pick); Crystal Ore (iron pick, *new*, Mining 25) |
| M4 The Deepdelve | Ring 2 (unique, one per world) | 30 | One open cavern, about 180 by 60 by 180 blocks, mining faces on its walls, set pieces (forge, castle, camps, shrine) | Ember Ore (iron pick, *new*, Mining 40), Crystal Ore |

The pick tier limits are the three that exist (wood, stone, iron). Deeper ores use the level gate, not a fourth pick.

**Deepdelve layout.** One open cavern, so it reads as a single room: the floor is 6 blocks above the world floor
(`terrain.rs`, not read, section 9), the roof stays 12 blocks below the ground, and the open space has no central pillar.
Mining faces run along the walls as stepped ledges with ore veins. Each face is a mining area with its own ore band and
gate (Mining 30, 35 or 40, by height band). Set pieces sit on the floor and on the ledges, each placed once by the planner
(Z1), and none blocks a ledge path:
- **Forge**: a hall with a chimney and lit furnaces, with a bench where Crafting is nearby.
- **Castle**: a walled keep on a rise, with a gate, two towers and a lit hall.
- **Mine camps**: small huts beside cart rails.
- **Crystal shrine**: a ring of Crystal Ore around a stone plinth.
- **Lift shaft**: a surface shaft to the Deepdelve floor (a fast way back).

The set pieces are generated in `areas/set_pieces.rs` (new, orvale). Glow ore in the walls gives the light. The walls use the
blue-purple shade.

**Resources and drops.** Ore rolls use `loot.rs` (the yield table was not read in full; confirm there before tuning).
Mining's Double Ore perk (systems 3.1) doubles the roll. Crystal Ore and Ember Ore need new rarity rows in `rarity.rs`.

**Look.** Ore is a flat palette colour per ore, with a lighter speck for the ore spots. Crystal Ore is pale teal. Ember Ore
is orange-red with a glow colour from the palette. No textures.

**Perf budget.** Cavity noise only in zone boxes (Z2). Cave chunks may have up to 2x the face count of a plain chunk
(*placeholder*). The Deepdelve is the frame-cost risk (open plant-stall question, world-immersion R1). Cap cave mesh per
chunk and measure on the PC before it ships. `bench 7` within +5%. Frame cost measured on the PC with the `propbench` and
`plants_*` presets.

**Owned files.** `areas/mining.rs` (new, orvale: tiers, gates, ore table); `loot.rs` and `rarity.rs` (ore rows only);
`blocks.rs` (new ore blocks, names generic); the cavity hook in `terrain.rs`, which waits for W1 and W3 to merge.

**Acceptance.** `digest` for seeds 7, 2026 and 1 (this is the largest diff; report it in the PR). Test: no ore roll changes
below its gate. Captures: `cave_shallow` (M1 cut-away), `cave_gallery` (M2), `deepdelve_inside` (M4, ledges),
`deepdelve_far` (far_view), `deepdelve_forge`, `deepdelve_castle`, `deepdelve_faces` (ledges and ore bands). PC GPU check for the cavern lighting.

### 3.4 Combat: tiered enemy rings

**Layout.** Enemies do not need terrain. Each distance ring has a spawn rule, and each briar clearing is a grid
zone with briar props (decor only, no collision). The Hollow Camp is a unique camp in ring 3.

**Tiers and gates.** Rings match `systems-mechanics.md` 4.4.

| Tier | Where | Gate (Combat level) | Enemy (placeholder names) | Rule |
| --- | --- | --- | --- | --- |
| C1 Briar Clearings | Ring 1 | 0 | Nettlekin: slow, 2 hearts, day spawn | Spawns in clearings only |
| C2 Thornling Ring | Ring 2 (150 blocks and beyond) | 15 | Thornling: walks at night | As systems 4.4 |
| C3 Mossback Ring | Ring 3 (300 blocks and beyond) | 30 | Mossback: slow, heavy, 6 hearts | As systems 4.4 |
| C4 Hollow Camp | Ring 3 (unique, one per world) | 40 | Camp of three Mossbacks and a Thornling, once a day | Fixed spawn, does not respawn in the same day |

**Gate behaviour.** The gate is per player. A player below a tier's gate sees no enemies of that tier, and can still walk
in, fight the tiers below, and press the Combat button. Nothing is walled off. The rule sits in the spawn function, not in
a wall.

**Landscape.** Clearings are flat by the same test as fields (section 3.5). Briar props use the existing prop path.

**Look.** Enemies are fine-voxel sprites in the palette (systems 4.4). Hit flash uses the existing HUD colour. No textures.

**Perf budget.** Systems 4.4 sets a per-area cap of 3 enemies. This plan sets a total in view of 12 (*placeholder*).
Enemy CPU under 0.05 ms per enemy per frame. Enemy sprites and briar props measured with `propbench` at 3 enemies in a
meadow (systems 4.4).

**Owned files.** `areas/combat.rs` (new, orvale: ring table and spawn gates); `combat.rs` and `sprites/enemies.rs` belong
to systems 4.4 and are not edited here. Briar props use `placement.rs` only after G1 has merged.

**Acceptance.** Spawn-rule tests: no enemy below its gate; no enemy inside the spawn pad; the Hollow Camp spawns once per
day with a fixed clock. Captures: `ring1_clearing`, `ring2_thornling` (night, fixed clock), `camp_far` (far_view). PC check
for enemy sprite cost.

### 3.5 Farming: crop tiers, the Gilded family and terraced fields

**Layout.** Fields are grid zones, several per world. Each sits on flat ground at its own height, so the fields step up
and down the hillsides and valleys the way terraced farmland does, and no two fields in a ring share a height band
(within 6 blocks). A field is 24 to 48 blocks on a side. Rings 0 to 2 hold them, with the highest terraces in ring 2.
Each field has one barn at its edge.

**Field rule.** Fields do not reshape terrain. A field takes only ground that is already flat enough: a slope of 2 blocks
or less over 32 blocks, tested on the generated heights. Ground that fails the test is not used, so the natural terrain
stays as it is. The only generated additions are the barns (below) and the tilled plots, which are a play-time layer, not
generation.

**Barns.** Five barn colours, each a flat palette colour for the walls with a darker roof and cream trim: Barn Red, Ochre,
Slate Blue, Whitewash and Moss Green. The colour is a hash of the field's position, so a field always keeps its barn.
A barn is 6 by 5 blocks with a gable roof, one door and one lit window. It sits on flat ground beside its field, never on a
plot. Barns are generated, so they show in the digest diff. Barn blocks are new entries in `blocks.rs`.

**Tiers and gates.** Crops follow `systems-mechanics.md` 4.2 (Wheat, Turnip, Pumpkin) and add the Gilded family and a
proposed top tier.

| Tier | Crop | Gate (Farming level) | Stages | Look |
| --- | --- | --- | --- | --- |
| G1 | Wheat | 0 | Sprout, young, ripe | Ripens gold |
| G2 | Turnip | 10 | Sprout, young, ripe | White top |
| G3 | Pumpkin | 20 | Sprout, young, ripe | Ripens orange |
| G4 | Gilded Gold (*placeholder*) | 30 | Sprout, young, tall, ripe | Tall gold stalks |
| G5 | Gilded Rose (*placeholder*) | 35 | Sprout, young, tall, ripe | Rose-pink heads |
| G6 | Gilded Teal (*placeholder*) | 40 | Sprout, young, tall, ripe | Teal heads, cave-lit |
| G7 | Gilded Violet (*placeholder*) | 45 | Sprout, young, tall, ripe | Violet heads |

The Gilded family is one crop in four colours, each its own entry with its own gate, so a colour is a goal in itself.
Each is a separate crop in the same four-stage pattern.

**Proposed top-tier crops (not decided; Nate picks what to build first).** Each is a new crop with a sprite, a stage set
and a gate. They are placeholders.

| Crop | Kind | Gate | Where it grows | Look |
| --- | --- | --- | --- | --- |
| Lanternfruit | Fruit on a bush | 40 | Terrace fields | Ripe fruit glows orange |
| Moonmelon | Fruit on a vine | 40 | Terrace fields, Spring only | Pale green with cream spots |
| Emberpepper | Vegetable | 45 | Terrace fields, Summer only | Red pods |
| Glasscap | Mushroom | 45 | Cave pockets (3.3), no light needed | Clear teal cap |
| Tidekelp | Water plant | 50 | Lake shores (3.2) | Dark green strands |
| Sunlily | Exotic flower | 50 | Terrace fields | Bright yellow petals, a dye for later |

A plot takes only the tier its planter can reach. A player below a gate cannot plant that crop, but can harvest one a
friend or an earlier self planted, so a field never locks up.

**Timing.** Growth follows 4.2: three stages of 60 game seconds in Spring and Summer, half speed in Autumn, stopped in Winter.
Seasonal crops (Moonmelon, Emberpepper) grow only in their season. Double Crop (perk 3.1) doubles the yield roll.

**Plot count and cost.** A 48 by 48 field holds about 2,300 plots. One prop per plot would be a frame-cost problem across
several fields. So each chunk holds one instanced buffer per stage, rebuilt only for the chunk whose plots changed, and stage
ticks are staggered across chunks. No terrain remesh.

**Perf budget.** Rebuild of one chunk's crop buffer at or under 1 ms (*placeholder*). Stage ticks spread so no frame has
more than 200 plot changes (*placeholder*). Frame rate at 60 with a ring-2 terrace field in view (*to be measured on the PC*).

**Gate.** The open plant-stall question (0.8 to 1.6 s near crops, the 4 Dec ledger; world-immersion R1) must be measured on
the PC with the `plants_*` presets before any field ships. Fields add many prop changes and may make it worse.

**Owned files.** `areas/farming.rs` (new, orvale: tiers, field rule, barn placement); `crops.rs` and `sprites/crops.rs`
(systems 4.2); barn blocks in `blocks.rs`; `placement.rs` (field placement; after G1 merges). Barn generation hooks into
`terrain.rs` and waits for W1.

**Acceptance.** Digest for seeds 7, 2026 and 1 (terrain diff is a bug; barn lines are expected). Tests: stage count with a
fixed clock; no growth in Winter; a gated crop refused below its gate and kept by a plot already planted; slope test on
three seeds; no two fields in a ring share a height band; barn colour is the same on every run for one field. Captures:
`terrace_ring1` (several fields at different heights, far_view), `barn_colours` (all five barns on one screen),
`field_stages_0_1_2` (same plot, three times). PC GPU check on the terraces and barns.

---

## 4. Build order and dependencies

| Order | Item | Changes the world? | Blocks on |
| --- | --- | --- | --- |
| 1 | Gate function `areas::gate(skill, tier)` and ring table (orvale only) | No | #325 on main (button levels) |
| 2 | Combat rings C1 to C4 (spawn rules) | No (runtime spawns) | systems 4.4 `combat.rs` |
| 3 | Z1 zone planner, Z2 cavity primitive | No until used | Nate's OK on worldgen (decision 1) |
| 4 | Farming G1 to G3, fields without G4 | No terrain change | The PC plant-stall check |
| 5 | Fishing P1 and P2 ponds and lakes | Yes (basins) | W1 merged (world-immersion) and WA1 merged |
| 6 | Foraging F2 and F3 tree tiers and biome | Yes | W1 merged; the tree reach change is its own PR |
| 7 | Mining M1 to M3 caves and ores, then the re-baseline (below) | Yes, the largest diff | Z1, Z2, W1, W3 merged |
| 8 | Unique areas: Deepdelve, Deep Mere, Hollow Giants, Hollow Camp | Yes | Their tier's items merged; one PR each |

Order 1 and 2 are the cheapest: they touch no world and add no digest lines. Order 7 is the biggest and should not start
until the PC GPU run of the open questions is in.

**Re-baseline (part of order 7, its own commit in the same PR).** Caves change the generated world for every seed, so
the first cave PR does three things together, so `main` is never red in between:
1. Regenerate the digest expectations for seeds 7, 2026 and 1 from the new code. Record the new baselines in a decision
   file under `memory/decisions/` in the same PR, with the old and new values in a table, as
   `2026-12-05-digest-baseline-buttons.md` does for #285. The PR body carries the before and after diff. A reviewer checks
   that only cave boxes and their shafts changed.
2. Bump the generation version in `gencache.rs` (its source list already includes `terrain.rs`), so cached chunks from
   older builds are rebuilt and not mixed in.
3. Run `tests/load_order.rs` and `bench 7` on the same commit, and record both in the PR. Any seed whose digest moves
   outside a cave box is a bug to fix before merge, not a value to re-baseline.

Suggested threads: one for Z1 and Z2 (primitives, no world change yet), one for gates and combat (orvale only), one for
farming (after the PC check), one for water and fishing (after WA1), one for trees and mining caves (after W1). Four
parallel threads at most (Nate's pace, project memory).

---

## 5. Owned files and collisions

| Area | New files | Shared files it may touch | Collides with |
| --- | --- | --- | --- |
| Z1, Z2 | `terrane_core/src/zone.rs`, `cavity.rs`, tests | `salt.rs` (one block appended) | W2 (`salt.rs`, `plan.rs`) |
| Gates and combat | `orvale/src/areas/combat.rs`, `areas/mod.rs` | none | systems 4.4 (`combat.rs`) |
| Farming | `areas/farming.rs`, `crops.rs`, `sprites/crops.rs` | `placement.rs` (after G1) | G1, R5 (`placement.rs`) |
| Fishing | `areas/fishing.rs` | `water.rs`, `water.wgsl` | WA1, U1 (`water.rs`) |
| Foraging | `areas/foraging.rs` | tree planting code, `gencache.rs` (list only) | W1 (`terrain.rs`), W3 |
| Mining | `areas/mining.rs`, new ore blocks | `loot.rs`, `rarity.rs`, `blocks.rs`, `terrain.rs` (cavity hook) | W1, W3 (`terrain.rs`), systems 4.3 (`loot.rs`) |

`gencache.rs` must change for any item that changes generated chunks, so every world-changing item lists it in its PR.
Only one world-changing PR should be open at a time, so the digest diffs stay readable.

---

## 6. Acceptance for every item

- `cargo test -p terrane_core` passes, including `tests/load_order.rs`, and `cargo test -p terrane_core --test boundaries`
  shows no new `KNOWN_BREAKS` entry.
- `digest` and `worldmap` for seeds 7, 2026 and 1: diff reported, or equal for items that change no world.
- `bench 7` and `placebench` before and after on the same commit, with the seed and core count recorded
  (PERFORMANCE.md, "How to measure"). Frame cost measured on the PC with `TERRANE_CAPTURE_HOLD` and
  `TERRANE_FRAME_LOG_SETTLED=1`.
- Captures: the preset names given in each area, looked at before merge. The PC GPU run follows after merge, because
  headless captures miss GPU-only bugs (world-immersion section 1).

---

## 7. Decisions for Nate

1. **Caves in the world: settled.** Nate asked for caves and the Deepdelve himself (5 Dec). Every seed's digest changes,
   so the first cave PR re-baselines (section 4). The work still waits for W1 to merge.
2. **Deepdelve distance**: ring 2 (150 to 300 blocks), so mid-game players reach it. Recommended ring 2. Ring 3 is bolder
   and slower to reach.
3. **Soft gates** (levels limit rolls, crops and spawns, never walls): recommended yes.
4. **Stat model: settled** (coordinator, 5 Dec, PR #335). The button line is live, with stats grouped by the 6 skills.
   The 50-stat catalogue is superseded. The 3 Dec `stat-gear-loop` memory (50 stats, 8 families) is superseded by
   the 5 Dec note.
5. **Tall trees: settled** (Nate, 5 Dec): yes, unique only. The Hollow Giants raise `MAX_HEIGHT` to 48 and `MAX_REACH` to 10.
6. **Terraced fields: settled** (Nate, 5 Dec). Several fields at different heights, with barns in five colours. This replaces the single Great Field.
7. **Gilded family and top-tier crops**: the Gilded family stays as several colours (gates 30 to 45), and the six proposed top-tier crops in 3.5 are open. Nate picks which to build first.

---

## 8. Weak spots, said plainly

- **Costs are guesses.** Every perf number above is a *placeholder* target, not a measurement. The caves, giant-tree scan
  and crop buffers are the three most likely to miss.
- **Tier numbers are placeholders.** The gates (10, 20, 30, 35, 40) and the fish weights have not been balanced or played.
- **Caves are new.** Nothing in the code tests a cavity from two chunk orders yet. Z2's test is the first one.
- **Frame cost of crops and caves is unknown.** Both wait on the PC run of the open GPU questions.
- **Names** other than those already in `systems-mechanics.md` and `TREES.md` (Thornling, Mossback, Gilded Grove, Deepdelve,
  Hollow Giants, the Gilded family, the proposed crops, Mere Eel, Crystal Ore, Ember Ore) are working names.
- **Gates by skill level** rest on the button line, which is now settled (section 0 item 6). The gate function reads each
  skill's button stat, so the numbers can still move in the balance pass without changing the layout.

---

## 9. Not verified

- Nothing was built, run or rendered. Nothing was captured. No test was added or run.
- Read only: `world-immersion.md`, `systems-mechanics.md`, `TREES.md` (the tree limits), `docs/INDEX.md`, and grep for
  caves, cavern, tunnel, `MAX_REACH` and `MAX_HEIGHT`.
- Not read: the tree planting code, the ore yield table in `loot.rs`, the world floor height in `terrain.rs`, the chunk size,
  and the full landmark list in `plan.rs`. Each is marked where it matters.
- `skill-stats.md` is not on main, so its contents are not checked here.
- The 3 Dec `stat-gear-loop` memory was used only to note that its families are superseded.
