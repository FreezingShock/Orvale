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
- **Current.** On the high path the red vertex byte is free (the depth is measured per pixel), so a top face of river
  water above the sea carries the current's angle there (`landform::river_flow`, from the drainage network's segment
  direction). The surface pattern and foam flecks drift downstream with it.

## Surface (high path)

The finished main pass is copied to `scene_tex`; the water pass binds the depth buffer read-only and samples it.

- The surface is flat; waves live in the normal, snapped to 8 cells a block (pixel look).
- Refraction: the bed is sampled under the bent ray, falling back to the straight one when the bent sample lands in
  front of the water.
- Bed caustics: Voronoi edges on the 16-per-block texel grid, cut by the sun's shadow map at the bed.
- Per-channel absorption over the path in water (red first, then green), body colour from shallow to deep.
- Schlick Fresnel sky reflection, sun glare on quarter-block cells.
- Foam: shore and offshore lines from the corner shares (snapped to the texel grid), contact foam where the bed is
  close under the surface (posts, rocks, figures), rings where a body crosses the surface, cascade streaks on ramps.
  Rivers and lakes above the sea get a softer shore line.
- Side faces (fall sheets, step faces) and ramps carry cascade streaks running down on the texel grid. Still water
  shows slow swell crests.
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
`water_mouth_top`, `water_line` (seed 7). Input script `docs/workflow/input-scripts/water_wade.input` (rings when wading and swimming).
