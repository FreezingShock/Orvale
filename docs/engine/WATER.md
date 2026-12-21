# Water

How water is meshed and drawn. Code: `terrane_core/src/mesh.rs` (`water_quads`, `water_ramp`),
`terrane_app/src/water.rs`, `terrane_app/src/water.wgsl`, shared helpers at the end of `terrane_app/src/atmosphere.wgsl`.

## Mesh

- One quad per water face that touches air, with per-corner land and deeper-water counts (`Mesh::water_corners`),
  the bed depth at each corner (`Mesh::water_depths`) and a ramp word (`Mesh::water_ramps`).
- **Ramps.** At each grid corner, the lowest surface among the four columns around it, when it is under this cell's
  own surface: water in a neighbour up to two cells of air down, or dry ground right under this layer. The app drops
  that corner to it, top and side faces alike, so a river two blocks over the sea (or a lower reach) runs down a slope
  instead of standing as a wall of water. Taller drops keep their wall. `TERRANE_WATER_RAMP=off` for the old picture.
- **Merge.** `merge_open_tops` greedy-merges open top faces into rectangles (4.7x fewer water vertices on a seed 7
  coast). On the high path the rule is loose (depth and deeper count need not match, since that path reads them per
  pixel); a ramped face never merges. `TERRANE_WATER_MERGE=off` for A/B.
- **Coarse levels.** In a coarse chunk (cells of 2^lod blocks) the top water cell is a flow block of the right amount,
  so the far sea sits at the same height as the near sea (`tests/coarse_water_level.rs`).
- Vertex colour: red bed depth; green land count x12 + 64 x block light; blue deeper count x12 + 64 on the shallows'
  outer ring; alpha face + 8 x level of detail. (The level once shared a byte with the light: far water read lantern-lit
  and took the wrong level in the ring crossfade.)

- **Falls.** `Mesh::water_falls` lists the feet of falls: runs of 3+ water cells showing air beside them, and every
  ramp step (two cells). The app keeps them per chunk (finest ring) and `water_fx` throws spray and mist at the
  nearest ten within 40 blocks.
- **Current.** On the high path the red vertex byte is free (the depth is measured per pixel), so a top face near a
  river carries the current's angle there (flat, `terrain::river_current` from the drainage network's segment
  direction), and each corner carries its strength in alpha's top two bits (1 on the channel, 0 at
  `landform::FLOW_FADE` = 6 blocks past its edge, and faded out inside a lake). The waves ride a two-phase flow map
  (`FLOW_PERIOD` 4 s) so a current that weakens across space never shears the pattern; flecks thin out as it weakens, so a river runs into a lake or the sea with no line between flowing and still water.

- **Current streaks.** Where the current is on (`fs` > 0) the surface shows thin lanes along the flow (an eighth of a block
  wide, texel-snapped along the flow), each a short dash of lighter water with a fading tail, its own speed, length and
  phase, a slow sideways sway; they thin with the current's strength and with distance. Colour is the water's own
  colour lifted toward pale aqua, not white foam; cascades on ramps and fall faces use the same tint with a little white.
  Open sea and lakes carry no current (`river_current` is 0 there) so they get none. Coast foam is unchanged.
  `TERRANE_WATER_STREAKS=off` brings the old white flecks back (`Params.t.w`). Presets `water_river`, `water_river_low`,
  `water_lake`, `water_ocean` (seed 7); a filmstrip is the same pose shot repeatedly with `TERRANE_CAPTURE_HOLD`.

- **Rain.** While it rains (`g.weather.x` > 0.02) open still water shows the same pixel rings the puddles show
  (`rain_rings`, now in `atmosphere.wgsl`), only where the rain grid says the sky reaches the surface (none under a roof
  or tree), thinning with the current and with distance (gone by 60 blocks). The old bead particles on water are no
  longer thrown. Dry weather costs one uniform branch. `TERRANE_WATER_RAIN=off` brings the beads back (`Params.lens.z`).
- **One palette.** `WATER_PALE` and `WATER_FOAM` (atmosphere.wgsl) are the tints for streaks, cascades, foam, rain rings
  and the wet lens, so they read as one water. The body colour (`WATER_SHALLOW`, `WATER_DEEP`, `WATER_ABSORB`) is one set: the surface shows it as is, and underwater
  fog is the same water from inside (deep and fog colours = 0.6 x the palette, extinction = 0.4 x `WATER_ABSORB`).
  Crossing the surface changes the light, not the water. `TERRANE_WATER_UNITE=off` (globals `grid.w` bit 5) gives back
  the old separate underwater constants; the largest change measured is 23/255 on one channel (lavapipe).

## Flowing water and buckets

- Rules in `terrane_core/src/fluid.rs`. Water resting on something feeds only the sides with the shortest way (within
  `REACH` = 4 cells on its layer) to a cell it can pour down from; with no drop in reach it spreads every way. So a pour
  on a slope runs downhill.
- The app runs the fluid in waves (`Fluid::step`/`advance`), one every `STEP_SECS` = 0.25 s, so water creeps out a block
  at a time instead of appearing settled. The settled state is the same as `settle` (tested).
- The world thread marks the fluid's chunks for meshing only after it has sent the batch in flight. Before part 3 it
  marked them first, the in-flight batch then marked them as sent, and a poured source never showed its flow (a lone
  source draws flat under its ramps, so nothing showed at all).
- Sound: `Msg::Splash` when falling water lands (`Sound::Splash`, by height), and an ambient `Bed::Falls` roar from the
  fall feet near the eye (`ambient::falls_level`).

## Poured water and the flow field (13 Dec)

- **Poured water** is a flowing cell, or a source with flowing water beside it (generated water is all sources, and the
  coarse levels are never marked). `mesh::pour_water` runs on finest-level chunks that hold flow blocks and marks each such
  quad (`POURED_BIT` 60 of the position word), clears its shore and depth data, and gives it its own shape: the ramp word
  holds the cell's corner heights (Minecraft's way: mean of the four columns, a source counting ten, air zero, a column
  with water over it full; amount 1 stands 0.2 high so a thin sheet shows). Nothing ramps to the water around it.
- **Look.** Blue's top bit marks a poured vertex. In `water.wgsl` it gets no contact line and no cascade (the old white
  streaks on a sloped top, and the contact line over a thin sheet, were what made a puddle read as a white, triangled blob),
  and the body never shows less than about three blocks of water over the ground. Scooping takes sources only.
- **Flow field.** Poured water's way is the downhill gradient of the water columns' own levels, per corner (depth word:
  strength bits 6-7, angle bits 0-5). Generated rivers keep the drainage network's direction, but now per corner too.
  The red byte is a per-corner angle, the vertex shader turns it into a vector (`flow_v`) and the GPU blends it, so the way
  turns smoothly across faces and never jumps at an edge. The streaks snap to the nearest of 32 lane directions (at most
  5.6 degrees off) and each direction's lanes are drawn in plain world coordinates: lanes of one direction are parallel and
  never cross, and two neighbouring directions fade into each other. Where opposite ways meet (a spring's own cell) the
  field cancels and the water is still; everywhere else on moving water the streaks run.
- `TERRANE_WATER_FIELD=off` brings back the old look in both (flat angle per face, old bucket look; also read by the
  mesher). `TERRANE_WATER_POUR=off` turns off only the poured shapes. `TERRANE_CAPTURE_POUR=x,z[;x,z]` sets a source on the
  ground at those columns six seconds in (capture aid); presets `pour_beside`, `pour_above`, `pour_low` (use
  `TERRANE_CAPTURE_POUR=9,12`, seed 7). Script: `docs/workflow/input-scripts/water_pour_field.input`.

## Beds

River beds are troughs (`RiverCut::mid`): shallow at the banks, deepest on the middle line, with pools and riffles
(`pool`) about five channel widths apart and lumps (`rough`). Lakes go from a shallow shelf to a deep middle (5 to 14
blocks by radius) with broad shelves and holes. Seed 7 and 5578 in a 1200-block square: inland water 4.5 blocks deep on
average (was 2.6), up to 10.

## Surface (high path)

The finished main pass is copied to `scene_tex`; the water pass binds the depth buffer read-only and samples it.

- The surface is flat; waves live in the normal, snapped to 8 cells a block (pixel look).
- Refraction: the bed is sampled under the bent ray, falling back to the straight one when the bent sample lands in
  front of the water.
- Bed caustics: Voronoi edges on the 16-per-block texel grid, cut by the sun's shadow map at the bed.
- Per-channel absorption over the path in water (red first, then green), body colour from shallow to deep.
- Schlick Fresnel sky reflection, sun glare on quarter-block cells. Screen-space reflections of the world (`ssr`, look bit
  `LOOK_REFLECT`, `TERRANE_WATER_REFLECT=0` turns them off, 13 Dec 2026): banks and trees mirror at a glancing look.
- Foam: shore and offshore lines from the corner shares (snapped to the texel grid), contact foam where the bed is
  close under the surface (posts, rocks, figures), rings where a body crosses the surface, cascade streaks on ramps.
  Rivers and lakes above the sea get a softer shore line.
- Side faces (fall sheets, step faces) and ramps carry cascade streaks running down on the texel grid. Still water
  has the glare cells and rain rings only (the swell-crest blobs were removed on 13 Dec: soft pale spots in a lattice).
- `TERRANE_WATER=low` keeps the translucent sheet without the frame copy.

## Underwater

- `cam[3]` in the globals is 0 in air, else the drawn surface height over the eye (the body, or the camera cell when
  captures place the eye without stepping the body).
- Fog: `under_color` and `under_mix` (in `atmosphere.wgsl`), per-channel absorption, darker with depth, blue-purple at
  night, never black. Points above the surface are charged only for the water part of the path.
- From below: Snell's window shows the world above (the frame copy, bent), a mirror outside it.
- Bed caustics on lit ground below the surface (`shader.wgsl` `shade`).
- Light shafts: `fs_shafts`, a fullscreen march of the view ray through the water (10 steps, 40 blocks) that adds the
  caustic sheet along the bent sun, cut by the shadow map. `TERRANE_WATER_SHAFTS=off` drops it. The screen-space god
  rays do not run underwater.

## Crossing the surface

- Waterline: with the eye up to `LENS_BAND` (0.45) over the surface, `fs_lens` veils the part of the view whose point
  0.3 blocks along the ray is under the water, with a thin wobbling meniscus stepped on a 4-pixel grid.
- Wet lens: coming up wets the lens; drops run down it on the 8-pixel grid and a teal rim fades over `LENS_DRY` (1.8 s).
- Sound: `Audio::set_muffle` low-passes every playing and new sound (two one-pole stages, down to 520 Hz, level
  x0.55) while the head is under, easing over about a quarter second.
- Particles (`water_fx`): a crown of spray when a body drops in fast, bubbles round the head under water.
- Toggles: `TERRANE_WATER_LENS=off`, `TERRANE_WATER_FX=off`.

## Captures

Presets `water_coast`, `water_coast_low`, `water_under`, `water_under_up`, `water_far`, `water_lod`, `water_mouth`,
`water_mouth_top`, `water_line`, `lake_bed_under`, `lake_bed_top`, `river_bed_under` (seed 7). Input script `docs/workflow/input-scripts/water_wade.input` (rings when wading and swimming). Input script
`water_pour.input` (a bucket poured on the beach, creeping out).
