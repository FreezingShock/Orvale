# Ground plants: grass, ferns, flowers and mushrooms

Plants are generated, not stored. A plant is a deterministic function of the seed and one world column, so it comes
out the same from any chunk, in any load order (the same rule as trees).

## Where the code is

Two layers. The game uses the first; the second is the older engine prototype.

- **Game (current):** `crates/orvale_core/src/placement.rs` decides which plant grows where, and `crates/orvale_core/src/sprites.rs`
  holds the sprite templates (10 x 10 x 10 fine voxels, one tenth of a block each). `terrane_app` draws the plants after
  the solid world (`crates/terrane_app/src/render/mod.rs`, `render/draw.rs`).
- **Engine prototype:** `crates/terrane_core/src/foliage.rs` has five plant kinds (tall grass, short grass, fern, daisy,
  poppy). It feeds the offline sheet (`foliagesheet`) and the tests in `crates/terrane_core/tests/foliage.rs` and
  `tests/budget.rs`. The game does not draw it.

Offline pictures: `cargo run --release -p terrane_core --bin foliagesheet -- 7 <out_dir>` writes `sprites.png`,
`meadow.png` and `counts.txt`. Game captures: the `plants_*` presets (`plants_meadow`, `plants_forest`, ... `plants_snow`;
see `docs/REFERENCE.md`).

## Plants in the game

Grass and fern are tinted in the colour of their biome's ground block, so the plants read as the ground under them
(`TINTED` in `placement.rs`). Tinted plants have three lightness steps.

### Model variants (17 Dec 2026)

Built from Nate's block-model references (a blockstate listing several weighted models for one block, each cell taking
one by its position). `grass_models.rs` holds the table (`FAMILIES`) and the models; the rules still name one plant
(`grass_tall`), and `grass_models::variant` turns it into one of its models (`grass_tall_3`) by the seed and the cell,
so it is load-order free. A placed block (Grass, Tall Grass, a fern, Dry Grass) picks its model the same way.

| Plant | Models | What varies |
| --- | --- | --- |
| `grass_tall`, `grass_short`, `grass_double` | 4 each (weights 3:2:2:3) | blade pattern, height, tip colour (gold, rose, lilac, mint) |
| `grass_tall_sparse`, `grass_short_sparse` | 2 each | blade pattern, tip |
| `fern`, `fern_double` | 4 each | frond ranks (spread, upright, lopsided), tip colour |
| `fern_maple`, `fern_maple_double`, `bracken` | 4 each | frond ranks (own colour, no tip) |
| `grass_dry` (block Dry Grass) | 4 | height, gaps, tip (rust, cream, gold, sage) |
| `red_shrub` (block Red Shrub) | 4 | crimson, scarlet, ember, wine |

The shape is the references' "bushy cross" in fine voxels: two cards through the middle plus four cards just inside the
block edges whose blades lean out one cell, then two, as they climb, so neighbouring tufts flare into each other. Blade
colour bands go by absolute height, so neighbouring blades merge into wide faces: a full tuft costs 35 to 55% fewer
vertices than the old scattered clumps (`spritebench`). The tips are grey-free accent colours that keep 45% of their
hue through the biome tint (`grass_models::TIP_KEEP`, `sprites::tinted`). No image textures: every voxel is computed.

Dry ground has its own plants: Dry Grass (deserts, sand beaches above the tide line, and the dry tufts of steppe,
highland and autumn) and the Red Shrub (deserts). Both are blocks (`blocks::WILD_DEFS`), so a picked tuft is what it
looks like.

| Group | Sprites |
| --- | --- |
| Grass | `grass_tall`, `grass_short`, and thin `_sparse` versions at clump edges and in sparse clumps |
| Ferns | `fern` (forest, pine woods, marsh) |
| Dry and rough | `grass_dry`, `grass_seed`, `wheat`, `bracken` (autumn), `reeds` (marsh), `leaf_pile` (autumn), `pebbles` (highland) |
| Flowers | `daisy_white`, `daisy_pink`, `aster`, `poppy_red`, `poppy_orange`, `heather`, `marigold`, `sunflower` |
| Mushrooms | `mushroom_red`, `mushroom_brown` (forest, pine woods, autumn) |
| Autumn extra | `pumpkin` |

## Where they grow

Rules per biome (`rules()` in `placement.rs`). "Fill" is the range of a clump's share of columns that get a plant;
"flowers" is the most any column can get a flower, inside flower patches only.

| Biome | Density | Fill | Flowers at most | Flower kinds |
| --- | --- | --- | --- | --- |
| Meadow | 1.0 | 0.25 to 0.90 | 0.30 | daisies, poppies, aster, heather, marigold, sunflower |
| Forest | 0.9 | 0.20 to 0.85 | 0.08 | aster, daisy |
| Autumn | 0.9 | 0.20 to 0.85 | 0.30 | marigold, aster, heather |
| Pine forest | 0.8 | 0.20 to 0.70 | none | |
| Highland | 0.7 | 0.15 to 0.60 | 0.25 | heather, aster |
| Marsh | 1.0 | 0.40 to 0.95 | none | |
| Steppe | 0.9 | 0.20 to 0.80 | 0.15 | poppies, marigold |
| Desert | 0.5 | 0.15 to 0.45 | none | dry grass 80, red shrub 20 |
| Beach (sand) | 0.6 | 0.25 to 0.55 | none | dry grass in dune patches |
| Snow | 0.3 | 0.10 to 0.35 | none | snow-tinted grass |
| Ocean | none | | | |

Steps for one column (`place()` in `placement.rs`):

1. Nothing grows on water (ground at or below sea level plus 1), or on any top that is not the biome's grass. Paths,
   paving and stone get nothing.
2. Trees shade the ground: the density is cut by up to 60% where tree density is high.
3. Nothing grows inside 1.15 landmark radii, so the spawn plaza stays clear.
4. A cover field (3-octave noise, 0.05 per block) decides the patches. A jittered grid of clumps (6 blocks) gives each
   clump its own fill and its own kind. 80% of columns take the clump's kind; the rest pick their own.
5. Thin variants go to clump rims (more than 3.1 blocks from the clump's point, `SPARSE_RIM`) and to sparse clumps
   (fill in the lower 25% of its range, `SPARSE_FILL`). Until 17 Dec this was 2.4 blocks and 40%, which made half of all
   meadow grass the thin form (51% by `grasscensus`); now about a third.
6. Flowers: a second field (0.09 per block) gates them. Flowers only appear in those patches, and only in the biomes above.

Measured cover on seed 7, flat grass, from the 4 Dec 2026 session notes (not re-measured here, and the tool is not in
the repo): meadow 24.4%, marsh 35.2%, forest and autumn 17.8%, steppe 18.1%, pine 11.8%, highland 7.5%, desert, snow
and beach 2.9%. The clump spec that proposed these rules is in the project's grass-research notes, not in the repo.

Current meadow cover (10 Dec 2026, the `desert_snow_and_beach_are_mostly_bare_and_meadow_is_not` test grid): 0.61, with
the test cap at 0.65. The clump fill floor is 0.60 (was 0.45). Dry ground exactly at sea level (height 47) takes
plants now; only ground under the sea and columns with standing water stay bare. This replaces the 22 to 28 percent target in the grass
spec: Nathan dropped it on 5 Dec (see G1 below) and asked for lots of grass at Minecraft-like density.

## Look rules

- Flat palette colours, no textures. Shade is by height and a small per-blade jitter.
- Dark tones are never black: the darkest shade used is about 0.7 of the grass colour.
- No sway: the `terrane_app` and `terrane_props` shaders have no wind or wobble for plants (checked by search). A vertex
  wobble is cheap to add later.

## Leaves (10 Dec 2026)

Leaf blocks are drawn as cards (flat leaf sprites) plus a leaf-block face, so a canopy has holes you can see through.
The current baseline is Nate's pick from 10 Dec (#886): the angled leaf cards are back, the tuft and dense-face work is
gone, and the inner faces and offset shells are off.

- **Quality levels** (`settings.rs`, `leaf_quality`): 0 Solid (cubes), 1 Fast (holes only), 2 Balanced (default), 3 Fancy
  (holes, bushy edge, and see-through canopy with no inner walls). The options menu shows them as Solid, Fast, Balanced,
  Fancy (`menu/options.rs`). The graphics presets set this value (`docs/kb/tooling/launcher.md`).
- **Fancy** (#876, #879, #882, #910, #919): see-through canopy with no inner walls; clumped holes (about 45%) for
  see-through crowns; hollow crown cores (#882, a worldgen change); smaller, more scattered cards (#910); the leaf block
  under the cards (#919).
- **Switches** (all read in `crates/terrane_app/src/mesh.rs` unless noted):
  - `TERRANE_LEAF_SHELLS=1` brings back the quality-3 inner faces and the offset shells.
  - `TERRANE_LEAF_HIDE_FACE=1` brings back the old hidden face near the eye.
  - `TERRANE_LEAF_RAMP=1` turns on the leaf texel dissolve (`crates/terrane_app/src/app/frame.rs`, around line 442). Off by
    default.
  - `TERRANE_LEAF_SHELLS` is listed in `docs/REFERENCE.md`. Check that the other two are listed there before you rely on
    the table in that file.
- **Comparison rule** (Nate, 10 Dec): every leaf change must beat a fixed comparison sheet on a written scorecard, and any
  regression is reverted. The sheet is the capture presets `leaves_close`, `leaves_30` and `leaves_80`
  (`crates/terrane_app/src/capture.rs`, around lines 633 to 651), compared with the pre-10-Dec main and with Nate's
  reference shots. Use the sheets in the project files (`bushy-leaves/sheet/`).
- **Licences:** Universal Bushy Leaves is CC-BY-NC-SA, so do not copy it. Bushy Leaves Enhanced (Doomed_Artemis) is MIT;
  its method is credited in `docs/REFERENCE.md`. Art stays code-generated (no image textures).
- **Cost:** a PC A/B on an earlier commit (fins on and off) showed about 0.25 ms more at 80 blocks, which was judged small.
  That number is from before #886, so measure again.

**Not checked:** the current leaf look on the PC GPU and the Mac. Nate said the leaves were getting worse across several
PRs; the baseline is the fix to judge against, not a finished look.

## Not done yet, or not checked

- Not judged on the PC GPU. The plant presets were run on the PC after #155 for frame times, and the hitch question is
  still open (`memory/sessions/archive/2026-12-04-props-hitch.md`, `2026-12-04-frame-log-split.md`). The look has not been
  signed off there.
- Not done: edge cleanup between neighbouring cells (it needs neighbours, so it would break the load-order rule unless
  it is approximated), LOD thinning at the near and far seam, and path rings (`2026-12-04-grass-clumps.md`).
- Not checked in this pass: plant culling by distance, and whether breaking a block also removes the plant on it.
- The look against the Orvale look palette at sunset is not checked. Check it in the game first.
- The engine prototype (`terrane_core/src/foliage.rs`) and the game layer use different sprites and rules. Keep the
  game layer as the one to change; the prototype is for offline sheets and tests.
