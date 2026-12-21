# Building guide

How to build a house, barn or tower in Orvale so it looks hand-made, not boxed. Read before you write or change any `garden_layout/*` building (or any placed structure). Companion rulebooks: `PLACEMENT.md` (where), `DETAIL.md` (richness), `TERRAIN.md` (land). Newest from Nate wins. Append lessons at the bottom in the same PR.

Reference images (SkyBlock, Wynncraft, our own captures) live in the project files at `/mnt/project-files/build-refs/` and `/mnt/project-files/<slug>/`. Look at them, link them from your session log, **never commit them** (public repo, and the @cezoram_ frames never).

## 0. The Brief (write it first, put it in the session log)

No blocks until the Brief exists. It is five lines at the top of the session log (template: `docs/workflow/session-log.md`), and a reviewer checks the finished building against it:

1. **History line**: one sentence on who built it and why it looks the way it does (section 8, rule 2).
2. **Palette**: 3 wall, 2 roof, 2 trim, 1 accent, by block name (rule 1). Six or more is noise.
3. **Silhouette**: roof shape, two or three things that break the outline (dormer, chimney, overhang, ridge), and the one deliberate asymmetry.
4. **Interior**: the room's job and 4 to 6 named pieces, each with a facing and a reason (section 4).
5. **Approach**: which way it faces, the path to its door, and the tree-free yard (radius + 9 or more).

For a Garden trade house also name its job block, bed and `HOMES` line (`villagers::garden`). The Brief is not a design essay; if a line has no answer yet, that is the thing to decide before you build.

## 1. How a building is code

A building is a pure function `fn(dx, dy, dz) -> Option<Cell>` from the site centre, with `dy` 1 on the first block above the natural ground (`buildings.rs::building_cell`). `None` = leave the terrain; `Some(Cell::Air)` = carve air; `b("name")` = a registry block. No state, no world calls: the same inputs give the same block on every machine.

Work in this order: (1) footprint and floor, (2) wall frame (posts, sills, lintels), (3) openings, (4) roof with overhang, (5) interior in a few chosen places, (6) exterior life (flower boxes, lanterns, fences, path). Build each as a named helper, not one giant `if` ladder, and give the roof its own function so you can wrap it (section 3).

Add the site to `BUILDINGS` with a `Kind`, keep its radius honest (the real footprint plus eaves plus 1), and read rules 24 and 25 in PLACEMENT.md. A site box that overlaps another returns `None` and building_cell moves on, but do not rely on it: keep sites clear of each other and of the water.

## 2. Block states you will actually use

Names are exact strings; a typo falls back silently, so grep `blocks.rs` first. `tools/snap.sh` is the only way to see facing is right.

| Block | Names / state | Rule |
|---|---|---|
| Stairs | `<mat>_stair_{south,north,east,west}` and `..._top` (upside down). Materials: `STAIR_BASES` in blocks.rs (plank, birch_plank, dark_plank, spruce_plank, thatch, cobble ...). | Facing = the side the **low front step** is on. South is +z, north -z, east +x, west -x. Corner shapes come from neighbours; you do not place them. |
| Slabs | `<mat>_slab` (bottom), `<mat>_slab_top` (top half) | Bottom slab is the floor of a cell, top slab the ceiling. A plant on a bottom slab hovers half a block. |
| Doors | `<wood>_door`, `_door_1` .. `_door_7` (woods: oak, birch, dark_oak, spruce, maple, acacia, willow, palm, cherry). Shape = `edge * 2 + end`, edge in `Dir::ALL` order E, W, S, N; end 0/1 = the first/second perpendicular direction in that order. Open and closed are the same 8 shapes (a swing is a swap). | Place two cells high, same shape both halves. Example: `oak_door_4` = slab on the **south** edge, handle toward east: a front door in a south wall (grower_homestead). The slab lies against the edge you name, so a door in a wall at dz = +3 uses the S edge. Check it in a capture. |
| Trapdoors | `<wood>_trapdoor` (item) and `_1` .. `_15`; N = open*8 + top*4 + side, side E 0, W 1, S 2, N 3 | `oak_trapdoor_11` / `_10`: open shutters on a south / north wall, bottom half. Closed top half (`+4`) is a ceiling hatch; closed bottom is a sill ledge. |
| Fence gates | `<wood>_fence_gate` (item), `_1` .. `_5`. States: 0..1 shut with axis (0 runs along x, 1 along z); 2..5 open = `2 + axis*2 + side` | A gate hangs between two fence or wall posts and the rails join up to it automatically. Set the axis to the run's direction. |
| Signs | `<wood>_sign` (item = standing, facing east), `_1` .. `_7`; state = `wall*4 + facing`, facing in E, W, S, N order | Standing: facing = the way the writing faces. Wall sign (`wall`=1): facing = the side the wall is on; the writing faces the other way. Walk-through, like a lantern. |
| Beds | `<colour>_bed_{dir*2+head}`, Dir::ALL = E, W, S, N | foot to head step = the facing step. Both halves must be placed, the head against the wall. |
| Chest | `chest` faces south; `chest_w`, `chest_n`, `chest_e` | The lid opens toward the room. |
| Furnace | `furnace` / `furnace_lit` face south; `_w`, `_n`, `_e` variants | The mouth faces the room, never the wall. |
| Lantern | `lantern` (floor), `lantern_hanging`, `lantern_wall_{e,w,s,n}` | Hanging lanterns hang under a `chain` stack that starts on a solid block above. |
| Chain | `chain` | A vertical run only; end it in `lantern_hanging` or leave a clean end on a beam. |
| Logs | `AXIS_LOGS`: each log has `<log>_x` and `<log>_z` (trunk, birch, stripped_trunk, spruce_log, maple_log, acacia_log, willow_log; the bare name is the vertical post). | Beams run along their span: `_x` for a run along x, `_z` along z. Ridge along the ridge, tie beams across, posts vertical. |
| Glass | `glass`, `glass_pane` | Panes for windows, full glass only for clerestories and gables. |

If a block you want does not exist (stained glass, a shutter, a sign) use a `Hook` with a fallback (mod.rs) instead of inventing a name.

## 3. Roofs: stairs, overhang and undersides

The roof is most of what a player sees. Rules:

1. **Pitched roofs use stairs facing outward and downward**, one stair per cell, with a slab ridge or a log ridge beam on top. A flat-topped or stepped-block roof reads as a staircase.
2. **Every roof stair gets an upside-down stair under it** so the roof reads as a solid slope from inside. The underside is the *opposite-facing* `_top` stair: `plank_stair_south` over `plank_stair_north_top`. Same facing makes a jagged ceiling that climbs the wrong way; this was fixed on the great barn (20 Dec). The helper is `with_undersides` + `inverted` in `garden_layout/roof.rs` (all `STAIR_BASES` materials). Wrap the roof once, with `use super::roof::with_undersides;`:

```rust
// roof + walls as `my_base`; then
pub(super) fn my_cell(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    with_undersides(my_base, dx, dy, dz)
}
```

   It fills the cell under a roof stair only where the building left it empty, from `dy >= 3` up so loft stairs and steps stay as built. Do not write a second copy.
3. **Overhang: 1 block at the eave, 2 only on a large hall** (great barn). The drip edge runs level with the old eave and is closed underneath by top slabs so no daylight shows between roof and wall. Measure from the wall face, not from the site centre. Gable ends overhang 1-2 blocks past the wall.
4. **Eaves sit above the wall top, never below it.** An overhang one block too low shuts windows and hits heads; check the eave is at least 3 blocks above the floor on the walkable side.
5. A **ridge beam** (log along the ridge axis), rafter ends (log stubs under the drip) and a chimney through the ridge are the cheap details that read as "built".
6. Dormers, cross-gables and a lean-to on a long side break the silhouette. Use at most two roof levels on a small house.

## 4. Walls, openings, interiors

- **Frame, not a box.** Corner posts (logs) + a stone or cobble foot + infill (plank, plaster-like birch, stone brick) + a lintel row. One material for the whole wall is the single biggest "boxy" tell.
- **Openings**: windows are 1x2 or 2x2 with glass or panes, a sill (slab or stair) under and trapdoor shutters at the sides. A door has a lamp or a step and a path block in front.
- **Floors are not terrain**: lay planks or stone inside, set the floor one block above outside ground, and add a step.
- **Interiors: 4 to 6 meaningful pieces, not 30.** Pick the room's job (hearth + table + bed + chest) and leave floor to walk on. No barrels, troughs and crates for filler (the great barn was rejected twice for clutter). Every piece faces into the room and has a reason to be there. Beds head to the back wall; the furnace mouth faces the room; the job block (see `villagers::garden::HOMES`) sits where the villager can reach it.
- **Lighting inside**: one hanging lantern per ~4x4 of floor, on a chain from a beam.

## 5. Exteriors and surroundings

- Every building has a path to its door (PLACEMENT 8), a lantern or two, and life: flower boxes (full plank, **never a slab**), fences, a hedge, a bench, hay or a cart by a barn (DETAIL 12).
- **Plants need a full block under them.** Dirt, grass, a full plank or planter. A flower on a bottom slab or stair hovers half a block.
- **Do not bury the building in trees.** Trees clear `radius + 9` (small houses) to `radius + 12` (barns) in `trees.rs::add`. Great oaks stand about 40 blocks from a hero building (PLACEMENT 28). Look at it from the approach side with `snap.sh` before you call it done.
- **Do not overlap sites** and do not stand on water or a slope that cuts rock (PLACEMENT 21, 24, 25). If the ground is uneven, pick a terrace or add a stone foot; do not carve the hill.
- Match the biome: leaves and grass share one colour, thatch/plank for farms, stone and dark plank for the cold north.

## 6. Mistakes list (do not repeat)

From the Garden builds of 18-20 Dec. Each is something Nate rejected.

1. **Roof with no undersides.** The ceiling shows holes from inside. Wrap the roof in `with_undersides`.
2. **Undersides facing the wrong way.** Same-facing `_top` stairs make a sawtooth that climbs outward. Use the opposite-facing twin.
3. **Overhang one block too low or too long.** Too low hits the player and closes windows; too long on a gable pokes out past the roof's end. Check from the side.
4. **Flowers hovering on bottom slabs.** Full plank boxes only.
5. **Slabs the wrong way up.** Bottom slab = floor, `_top` = ceiling. Check in a capture; a ceiling in bottom slabs looks like a floor.
6. **Clutter: barrels, troughs, bins everywhere.** Four to six deliberate pieces.
7. **Building buried in tree crowns.** Clear trees around hero buildings; check the view from the path.
8. **Overlapping sites** (the windmill's box overlapped the lodge). Check distances between site centres and the water footprint.
9. **One box per part.** A wall, a roof and a door as three plain slabs. Add posts, a foot, lintels, eaves, a ridge, a chimney.
10. **Furniture facing the wrong way** (furnace mouth in the wall, chair back to the table). Always capture the interior from the door and from the back.
11. **Building on a slope.** The lowest wall block must touch its own column's ground (rule 24). Add a stone foot, not a cut.
12. **Assuming green CI means it looks right.** CI only compiles. Capture it (below) and say plainly what you saw and what you did not.

## 7. Build workflow and checks

0. Write the Brief (section 0). Post the first contact sheet (step 3) to Nate before you polish, not after.

1. Read the references in `/mnt/project-files/build-refs/` for the style you target, and the captured result of the last similar building (`/mnt/project-files/great-barn2/`, `fletcher-lodge/`, `lorekeeper-study/`).
2. Write the cell function with helpers; run `cargo test --release -p orvale_core garden_layout`. The audit tests cover grounding, water and registry names (`audit.rs`) and the repeat complaints of section 6 (`audit_buildings.rs`: roof undersides and their facing, hovering plants, ceilings in bottom slabs, clutter, doors buried in trees, overlapping sites). A failure names the mistake; fix the building rather than add to a test's `KNOWN` list.
3. **Use `tools/snap_site.sh <kind>`**: it takes front, left, right and back approaches plus an inside and a look-up view, with every eye checked to stand in open air (no more cameras inside a tree crown), and writes a contact sheet. Skipped views are a finding: a site with no clear approach is buried in trees. By hand, capture three views: the approach (exterior from the path), a side elevation (overhang and ridge), and an interior from the door looking in and one looking up. `DIM=garden VIEW=3 tools/snap.sh views.txt`; garden ground is about y 131; interior eye about y 132.6. Save under `/mnt/project-files/<slug>/`.
4. Check the mistakes list above against the shots. Fix, re-capture.
5. Log the session; add any new lesson to section 6 and a rule to PLACEMENT/DETAIL.

## 8. Style notes from Hypixel SkyBlock and Wynncraft

Source notes: `/mnt/project-files/build-refs/skyblock/NOTES.md` (seen in 9 saved screenshots: Hub village, plaza, Community Center, Auction House, Pet Care, Bazaar Alley, three Park islands; lanes not covered; Farming island, Gold Mine and two interiors added later) and `wynncraft/NOTES.md` (sections 2b and 2c seen in 9 screenshots under `wynncraft/img/`: Ragni, Detlas, Almuj, Llevigar, Troms, two interiors; its older section 2 palettes are unverified recall and not used here; Cinfras, Aldorei, Nesaak, Corkus seen in aerials only; the roof-tutorial images stay unverified). **Technique only, never copy a build.** What is sourced and useful:

1. **Palette first.** Write it down before you place a block: 3 wall, 2 roof, 2 trim, 1 accent. Six or more materials in one building reads as noise. Blend two or three roof blocks, not one. (Wynncraft's own house template publishes a palette, then a numbered build order.)
2. **One style per place, with a reason.** Wynncraft gives each town a one-line history that decides palette and wear (a farm village turned trade hub; a desert city with a rich and a poor quarter). Give each Garden trade house a line like that in its session log.
3. **Silhouette first, detail rises toward the player.** The "mega build" looks good far off and blocky close up. Get the outline right (steps, overhangs, chimneys, dormers, an uneven ridge), then add small props near doors and paths while big masses stay simple.
4. **Roofs.** A plain roof is boring. Use at least one of: a beam through the roof centre, an overhang with inverted stairs under the eave (section 3), a deliberate sag or arch, a second tier or dormer. Top beams droop, bottom beams arch up. Tweaks must scale with the roof: a one-block wobble on a big roof vanishes. Brick roof beside spruce clashes; red roof with a few stone accents suits spruce; spruce plus oak works.
5. **Wall recipe** (seen, SkyBlock Hub): stone-brick base course (cracked and mossy variants), timber frame of log posts and beams with plaster infill, steep stair roof. Every building gets its own roof colour over the shared stone base; variety comes from roof and trim, not floor plan.
6. **Small parts by block type.** Stairs for eaves and slopes, slabs for ledges and ridge caps, trapdoors for shutters (open against the wall) and sill ledges (closed), fences for rails and posts under overhangs, walls for chimney caps and low stone fences, lanterns for street light, banners over doors. Fences and walls are for thin things, never solid fill.
7. **Break symmetry on purpose.** Shift one window, change the roof height by 1, rotate one dormer. Keep some plain wall; over-detailing with no rest is as bad as a box.
8. **Layout.** A dense centre with one clear main road out and crooked side lanes (Wynncraft moved to one wide main road for gameplay), 2 to 3 storey buildings in the centre, and one themed lane per skill with a single dominant material and one accent (SkyBlock Hub). Each lane gets one **teaser**: a lit window, a locked door, a path that bends out of sight (the lanes themselves come from a source post, not a screenshot).
   A big **emblem in the gable** (a paw on the pet shop) in a contrasting block says what the building is from afar. Banners at doors, awnings, hay bales and fence-and-vine pergolas are the cheap trim.
9. **Ground and vegetation.** Never one ground material: mix stone brick, cobble, cracked or mossy variants, cut grass and flower patches into stone plazas, coarse dirt where stone meets grass, lantern posts (fence + lantern) at corners. Shape the ground under a building (terrace, steps, retaining wall) and give the cottage a foundation, never a flat cut. Blend paths into grass in bands, mix gravel and coarse dirt. Around hero buildings use hand-shaped trees with uneven crowns and flared roots, and ground cover in clumps with three grass shades.
10. **Floating-island pieces** (Garden rim, hold islands; seen on the Park islands): one biome identity per island, underside of vertical striped rock columns tapering down with stalactites and hanging roots, vines on the cliff, banded strata colours. Trees are oversized overlapping blob canopies on thick trunks. See TERRAIN 7.
11. **Alleys read enclosed**: buildings lean over a narrow path, leaves overhead, awnings and lanterns, shallow steps.

12. **Crown the silhouette** (Detlas, seen): tall towers with steep pyramid roofs and a finial at the corners and edge, low mixed roofs inside, so the whole reads as a crown. Stepped dormers and ridge spikes break the pyramids.
13. **Street level is where quality shows** (Ragni alley, seen): chiselled or patterned pillar blocks as corner posts and lintels, cobble floor with steps and low stone blocks along the wall, spruce balconies and beams overhead, ivy and a flower at the base, a lane that twists.
14. **Rough on purpose in hot places** (Almuj, seen): sandstone lower walls broken by stairs and slabs so the face is uneven, arched doorways, small dark shutters, a patchwork floor of sand, smooth sandstone and gravel, striped wool market tents. White quartz towns (Llevigar) need grey and light-blue panelling or they read flat.
15. **Blend building and land at the edge** (Troms, seen): moss and green roofs match the grass, the building is cut into the hillside. Slopes use 2 or 3 colours (grass, dirt, stone); snow mixes white with grey and brown.
16. **Interiors: one dark frame, one light fill, one patterned floor, props on shelves** (Ragni kitchen, seen): dark log posts capped with a stone-brick block, plaster between, a checker floor, shelves of slabs and trapdoors. Big halls need a focal light (a bright floor patch), hanging fixtures at two heights on chains, and a noisy-but-limited floor palette (Detlas ballroom, seen). This agrees with section 4: few pieces, chosen.

17. **Hero barn on a knoll** (SkyBlock Farming island, seen): the barn crowns a rise, a stone aqueduct ring carries a river around it and off the edge as a waterfall, crop bands follow concentric contours, crop patches differ in colour, rock spires stand behind. Matches PLACEMENT 10, 11, 17, 20.
18. **Rock reads as rounded boulders with the colour in the gaps** (SkyBlock Gold Mine, seen): grey rounded masses, ore veins only between them, a timber mine-head at the entrance.
19. **SkyBlock interiors** (seen): dark-oak beams, stair arches, patterned carpet floors, one centrepiece per room.

20. **Regional looks** (Wynncraft, seen in aerials): Cinfras dark roofs with teal trim on grey stone; Aldorei log-tower platforms with flower roofs and no walls; Nesaak snow layers on log roofs with Nordic ridge ends (matches our snow layer blocks); Corkus terracotta cone roofs around one huge landmark tower. Trees from aerial views only: chunky round crowns with dark centres, narrow stepped conifers, scattered groups.

## 9. Ideas to try

- (Done 21 Dec: `building_kit::Gable`, section 11.)
- An audit test: every roof stair has a solid or `_top` stair under it; every flower has a full block under it.
- (Done 21 Dec: `building_kit::parts`, section 11.)
- (Done 21 Dec: the audit tests in `audit_buildings.rs`.)

## 10. Lessons from the Garden polish pass (21 Dec)

- **A weathered foot and two wall materials beat one flat wall.** `garden_layout/kit.rs` has `foot` (stone brick with mossy and cobble patches) and `course` (cobble with mossy and brick). Use them for every plinth; birch plaster between dark log posts with a spruce band under the top plate gives three wall tones.
- **Do not stack open trapdoor shutters down a wall.** The audit forces the lowest block of a column to touch the ground, so a shutter beside a window needs a full column of trapdoors, which reads as a stack of perforated boards (and as a second door beside the real one). Flower boxes (full plank + flower) under the window read better. Shutters only where a support block already stands under them.
- **A chimney breaks a big thatch roof.** A lit furnace on the gable wall with a stone stack through the ridge (as on the cookhouse) turned the Fletcher, Grower and Weaver roofs from a flat slab into a silhouette.
- Aqueduct piers are banded with a dressed `stone` course every fifth block and mossy near the ground.

## 11. The shared kit (`building_kit`, 21 Dec)

Roofs, windows, door frames, chimneys and dormers live once in `crates/orvale_core/src/building_kit/`. The kit is geometry only: it answers "what piece is in this cell" with a `Piece` (`Air`, `Block(name)` or `Stair { base, facing, top }`), so the Garden and the home-world village both use it. The Garden turns a piece into a cell with `garden_layout::kit::cell`; the village turns a stair into `stairs::stair_id` and a block with its own name lookup.

- **Gable roof:** `Gable { footprint, ridge, eave_dy, eave_over, end_over, roof, drip, ridge_block }`. `gable.at(dx, dy, dz)` gives the stair, drip edge, ridge block and the opposite-facing `_top` undersides (under the drip edge and the gable overhang too). `gable.gable_end(..)` is true for the end-wall cells that fill the triangle under the roof. `gable.reach()` is the box to size the site radius from. **Walls win:** ask the wall first, then the gable.
- **Parts** (`building_kit::parts`): `window` (panes, sloping stair sill, lintel), `door_frame` (door shape from the facing, posts, lintel), `chimney` (weathered stack, stone slab cap, hearth whose mouth faces the room), `dormer` (glass face, stair cap, air niche behind). All are tested in all four facings, and every name they can emit is checked against the block registry.
- Odd widths (across the ridge) get a ridge block; even widths meet in a two-stair peak. Prefer odd.
- Keep a hand-built roof only where the design needs one the kit cannot make, and say why in the session log.
- **Who uses it (21 Dec):** every Garden house and both barns take their gable roof surface and chimney from the kit (the barns keep `with_undersides` for the underside), and the village's gabled houses take roof, undersides and chimney. Hand-built because the kit has no such shape: hip roofs (chapel, two village houses), the silo cone, the great barn's lean-to and the flat drip row beside its porch. Windows and most doors are still as built, since swapping them changes the look. **No upside-down row under the drip edge**, anywhere (Nate, 21 Dec): the kit and `with_undersides` both skip it. **The ridge beam's overhanging end stands on a bracket** (an upside-down stair against the gable wall, `Gable::bracket_at`).

## 12. Rotatable blocks and windows (21 Dec, round 2)

**Write every direction-bearing block as it stands in a south-facing building.** `garden_layout/rotate.rs::turn_cell` turns the name for a building that faces east, north or west, so a builder never writes a second set of names. A facing-relative name is simply the south one. What turns (checked against every block in the registry by `audit_rotate.rs`):

| Family | South-facing name you write | What the turn changes |
|---|---|---|
| Stairs (`_top` too) | `plank_stair_south` | the facing word |
| Doors, beds | `oak_door_4`, `red_bed_2` | the shape number (a bed's head stays the head) |
| Trapdoors | `oak_trapdoor_11` | the hinge side in the state number |
| Fence gates | `oak_fence_gate_1` | the axis, and an open gate's leaf side |
| Signs | `oak_sign_6` | the stored side (writing side, or wall side) |
| Logs and beams | `spruce_log_x` (all nine woods) | `_x` and `_z` swap on a quarter turn |
| Wall lanterns, wall chains | `lantern_wall_s`, `chain_wall_s` | the letter |
| Ladders | `ladder_wall_s` | the wall letter |
| Furnaces, chests, barrels, compost bin, smoker, blast furnace, loom, lectern, fletching bench, whetwheel, stone saw, cutting board, map table | base name (faces south), `_e`, `_w`, `_n` | the suffix |

Slabs, full blocks and plants have no direction and pass through. Not turned: a `Cell::Hook` (its wanted and fallback names are fixed strings) and a `Cell::Crop`. If you put a directional block in a hook, resolve the facing yourself.

**Adding a directional block to the game means adding it to `rotate.rs::turned`.** `directional_blocks_all_turn` fails for any registry name that carries a direction suffix or a known family word and does not change under a quarter or half turn; on 21 Dec it found nine workstation families and the wall chain that had never turned, and eight of the nine log woods and every trapdoor, gate, sign and wall lantern were missing as well. `turning_composes_and_stays_in_the_registry` checks that four quarter turns are the identity and every result is a real block.

**Windows are one kit part, `building_kit::parts::window_set`.** `window_set(lx, ly, ld, w, h, out, &WindowStyle)`: glass panes, an optional frame (posts and lintel run), a sloping stair sill facing out, a lintel, and, outside the wall (`ld == 1`), optional open trapdoor shutters hinged on the wall side and a flower box (full plank with a potted plant). `out` is the side the wall faces, so the same call builds the window in all four facings; `a_window_set_is_the_same_in_all_four_facings` runs each. Shutters and the box are off by default: the layout audit wants the lowest block of every column on the ground (see section 10), so use them where a plinth or porch gives them a column. For a Garden building call it through `kit::cell(piece)`; it takes a `Dir`, not a `Facing`, so write `out` as the wall's world side and let `rotate` do nothing to kit pieces (they are already in world terms).

## 13. Workflow tools (21 Dec)

- `tools/snap_site.sh <kind>` for views that never sit in a tree; the helper is the ignored test `site_views`.
- `audit_buildings.rs` turns mistakes 1, 2, 4, 5, 6, 7 and 8 into tests. Known offenders are listed in each test's `KNOWN` with a reason, and the list only shrinks. Mistakes 3, 9, 10, 11 and 12 still need eyes.
- The Study's roof undersides faced the same way as the stair above (mistake 2) until this audit found it; its own unit test had the wrong answer baked in. A test written to match what the code does will not catch a wrong rule.
