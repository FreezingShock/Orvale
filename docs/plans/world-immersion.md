# World, immersion and rendering: plan

Status: **plan only, no code.** Written 5 Dec 2026 by the "Plan world, immersion and rendering" thread, checked against
`origin/main` at `812bb7f`. Each item is a hand-off for a later thread. Owned files are the files that thread may edit;
no two items share a file on purpose. Numbers marked *measured* were run on the Linux build box (software, no GPU) unless
they say PC. Anything not run is marked *not verified*.

## 0. What the check found (read this first)

1. **The spawn village has no fixed biome.** The village is whatever biome the noise gives the origin. Measured with
   `Terrain::column` over the 1,257 sample points within 40 blocks of spawn (every second block):

   | Seed | Spawn biome | Spawn ground height | Samples in the village disk |
   | --- | --- | --- | --- |
   | 7 | Marsh | 54 | all Marsh |
   | 2026 | Snow | 191 | all Snow |
   | 1 | Desert | 53 | all Desert |

   The flat plaza takes the height, so the whole disk shares one biome. The seasons memory says a new world starts in
   autumn, and the village should look like it. Seed 2026 spawns on snow at height 191, which is not a cozy village.
   Item **W1** fixes this. Nathan has not yet OK'd the world change, so W1 is a decision.
2. **Grass is already clumped on main.** `placement.rs` has the 6-block jittered clump grid (#155, "clumped sparser
   grass") and meadow got denser again in #228. The grass spec (`/mnt/project-files/grass-research/grass-spec.md`) was
   measured on `ae2f694`, so its "current" column is stale. Item **G1** re-measures before any retune.
3. **No weather exists.** `grep` finds no rain, snow or precipitation code. The sky clock, the season names and the sun's
   path exist (`terrane_core/src/sky.rs`, `orvale/src/seasons.rs`, `terrane_app/src/app/sky.rs`).
4. **No ambient sound or music exists.** Sound is procedural synthesis in Rust (`orvale/src/sound/`: `synth.rs`,
   `playback.rs`, `limit.rs`) and covers block place, break, footsteps and landing only.
5. **The leaves plan is not on `main`.** `docs/plans/leaves-bushiness.md` is in commit `a6c56e8` on the branch
   `claude/project-thread-8amtt9`. This plan does not repeat it. Leaves are referenced only where they meet the
   grass, sky or season work.
6. **Water and render-pass work is already written up.** `docs/engine/RENDERING_ROADMAP.md` has U1 (underwater state and
   depth fog), U2 (light shafts), U3 (caustics), U4 (surface from below). `docs/engine/PERFORMANCE.md` has the overdraw,
   shadow and vertex-size findings. This plan points at them and adds only what they lack.

## 1. Rules every item follows

- Fixed points from `CLAUDE.md`: all Rust, wgpu 24 (not upgraded), `terrane_core` with no dependencies and no graphics,
  no textures (flat palette colours only), grid-snapped shadows, fog into the sky colour, blue-purple shade and never black,
  sea level 47, leaves and ground grass share one colour per biome.
- Generation is a pure function of the seed and the position. A rule that reads a neighbouring chunk breaks
  `tests/load_order.rs`. Anything visual that is not world data (weather, particles, sound) is client-side only, and
  every client must agree on it from the world clock alone.
- Each item that changes the world runs `cargo run --release -p orvale --bin digest` for seeds 7, 2026 and 1, and
  `worldmap` for the same seeds, and reports the changed lines. Items that do not change the world must show equal digests.
- Perf budgets are per item below. A perf item measures before and after on the same commit with `bench` or `placebench`,
  and records the seed and core count (PERFORMANCE.md, "How to measure").
- A visual item adds a capture preset in `presets()` (`crates/terrane_app/src/capture.rs`), looks at the PNGs, and asks
  the PC for a GPU run after merge. Headless captures miss GPU-only bugs (the LOD crossfade, #142, was reverted for that
  reason).
- Use `TERRANE_CAPTURE_HOLD` with `TERRANE_FRAME_LOG_SETTLED=1` for any timing, so loading does not count.

## 2. Priority order

| Order | Item | Why this place | Blocks on |
| --- | --- | --- | --- |
| 1 | W1 Autumn village biome | The first thing Nathan sees, and it is wrong for two of three test seeds | Nathan's OK on the world change |
| 2 | R1 Plant stall, R2 overdraw A/B | Open GPU questions since 4 Dec, and they block the grass work | PC run |
| 3 | G1 Grass density | Visible on every meadow; stale numbers need a re-measure first | R2 for the cost check |
| 4 | S1 Weather, S2 winter ground tint | Biggest jump in immersion for the least world change | Season rules from Nathan (S2) |
| 5 | A1 Ambient beds | Cheap, no world change, makes the biomes feel different | Nothing |
| 6 | V1 Village life | Smoke, lanterns, leaves; small props on top of S1 | S1 for falling leaves |
| 7 | W2 Landmarks by terrain | Changes the world; needs the digest review | W1 merged, to keep the digest diff readable |
| 8 | A3 Music | Large job; needs a decision on whether Nathan wants music at all | Nathan's decision |
| later | W3 marsh fix, W4 valleys | Small or deferred (WORLDGEN.md) | Nothing / a flow-based method decision |

The "Lead stability, speed and audits" thread works on R items in parallel. Before a R item starts, check the open PR list
for the files it touches, so two threads do not edit `world.rs`, `render/mod.rs` or `app/sky.rs` together.

## 3. Worldgen

### W1. Force the autumn village biome at spawn (decision: recommended yes)

- **What.** Every column inside the spawn plaza's flat pad is biome **Autumn** (grass `OliveGrass`, autumn trees), and
  the biome change feathers out over about 16 blocks past the pad, so the grass colour does not show a hard edge.
- **How (files).** `crates/terrane_core/src/terrain.rs`: in `column_with`, after the biome is chosen from height,
  temperature and moisture, override it when the column is inside the spawn pad (`spawn_lm.rim_distance(x, z)` against
  `pad`, the same test `village_top` uses). Feed the override into the four-biome grass colour blend so the blend
  does not pull in the marsh or snow green. Biome-dependent tree density is taken from the Autumn row, so the
  village keeps its trees cleared to 56 blocks (VILLAGE.md). No new salt, so no seed moves. Add a test
  `spawn_village_is_autumn_for_every_seed` for seeds 7, 2026, 1 and 2 in `tests/core.rs`.
  `terrain.rs` is in `gencache.rs`'s source list (`include_str!`), so the disk cache of generated chunks is
  invalidated for every seed. Say that in the PR.
- **Look.** Rust-orange and olive ground under the cairn, with the Autumn tree mix at the edge. Matches the autumn
  start in `seasons.rs` (`START_SEASON` 2).
- **Perf budget.** One `rim_distance` call per column, already computed by `village_top`. No measurable change in
  `bench 7`; accept up to +2%.
- **Acceptance.** `worldmap` for seeds 7, 2026, 1 shows the disk Autumn. Digest lines change only inside 1.4 radii
  (56 blocks) and the feather ring; check that by diffing the digest of a 96-block window. Captures: `spawn` and
  `spawn_far` presets on seeds 2026 and 1, which are the two that spawn on snow and desert today.
- **Owned files.** `terrain.rs`, `gencache.rs` (the source list only), `tests/core.rs`.
- **Decision for Nathan.** Accept the world change for every existing seed (the spawn of an existing save does not move,
  since the save keeps its edits and cached chunks are rebuilt from the new rule). Recommendation: yes, because seeds 2026
  and 1 show snow and desert at spawn today.

### W2. Landmarks placed by terrain (WORLDGEN.md plan item 4)

- **What.** Watch towers and obelisks take high ground near a ridge, the lighthouse a cape, the ring a valley. Each
  landmark still exists once. Each slot tries 24 sites today and keeps the one that scores best on ground height only.
- **How (files).** `crates/terrane_core/src/plan.rs`: add a per-kind terrain score (ridge, cape, valley) and a random
  choice among the top three sites per slot, seeded from `salt::LANDMARK_*` (add a new salt, do not reuse one).
- **Look.** Landmarks read from the distance as silhouettes on ridges, which helps `far_view` captures.
- **Perf budget.** Planning runs once per world; keep it under 5 ms at load (`bench 7` reports it).
- **Acceptance.** `worldmap` for three seeds; each landmark appears once (the `UNIQUE` list), no landmark overlaps
  water (test), digest diff reported. Captures: `far_view` on one new landmark per seed.
- **Owned files.** `plan.rs`, `salt.rs` (one new constant), `tests/core.rs` landmark tests.

### W3. Marsh speckle and clay (small)

- **What.** Marsh clay patches (`MARSH_MUD`, scale 0.04) read as speckle on the top-down map (WORLDGEN.md weak spot).
  Move the clay to a larger scale (about 0.012) and keep it within 6 blocks of water.
- **How (files).** `terrain.rs` (the marsh branch near line 362).
- **Acceptance.** `worldmap` before and after for seed 7 (the seed whose spawn is marsh); a `marsh` preset.
- **Owned files.** `terrain.rs` (same owner as W1, so do W3 in the same thread or after W1 merges).

### W4. Valleys (deferred)

Carving valleys from value-noise contours made closed rings (WORLDGEN.md). Valleys need a flow-based method. Not in this
round. Recorded so nobody restarts the value-noise attempt.

## 4. Water

Water is covered by RENDERING_ROADMAP U1 to U4. Items below add only what those do not cover.

### WA1. Shallow water colour in three flat bands

- **What.** Shallow water (depth 0 to 2) takes a lighter flat teal, mid depth a plain teal, deep water the darkest teal.
  Three bands, no blending, so no textures and no gradient buffers. Underwater fog (U1) stays as written.
- **How (files).** `crates/terrane_app/src/water.rs` and `water.wgsl` (the depth is already in the water pass for U1).
  Coordinate with the U1 thread; if U1 is not merged, do WA1 after it.
- **Look.** Flat palette colours. Shade stays blue-purple, never black, in the deep bands too.
- **Perf budget.** No extra draw calls; one uniform compare per fragment.
- **Acceptance.** Captures `water_shallow`, `water_deep` on seed 7 (the sea level is 47, so the beach is at 47 to 49). PC check
  for the band edges, which can show a GPU-only shimmer.
- **Owned files.** `water.rs`, `water.wgsl`.

### WA2. Shore sound (goes with A1)

Waves and lapping on the beach and marsh edge, listed in A1. No separate file.

## 5. Sky, weather and seasons

### S1. Weather: rain, snow, leaves and fog

- **What.** One weather state per in-game hour, chosen from the season and a hash of the day index, so every client gets
  the same weather from the world clock alone. Spring and autumn: rain in about one day in three. Winter: snow in about
  one day in two. Summer: a dry week's worth of clear days and one storm a fortnight. Haze thickens before rain (fog
  density up, into the sky colour, the fixed point). Falling leaves in autumn over tree tops, with no collision.
- **How (files).** New `crates/orvale/src/weather.rs` (rules: state, schedule, intensity, all pure functions of the
  world time). New `crates/terrane_app/src/weather.rs` (renderer: one instanced draw of flat quads, no textures).
  Read the clock from `terrane_core::sky`. Touch `app/sky.rs` only to add the fog input, and tell the sky thread.
- **Look.** Rain: 1-voxel-wide streaks in a palette blue-grey, slanted with the wind, no alpha. Snow: 2 to 3 pixel flakes
  in white and palette cream, drifting. Leaves: 2 by 2 pixel flakes in the tree's own colour. Nothing is textured.
- **Perf budget.** At most 3,000 particles in view, placed in a 24-block cylinder around the camera and recycled, not
  spawned. CPU under 0.5 ms per frame; GPU under 1 ms at 1080p on the RTX 3060 Ti (to be measured on the PC).
- **Acceptance.** Deterministic test: two runs at the same world time give the same weather state (`tests` in
  `orvale/src/weather.rs`). Captures `weather_rain`, `weather_snow`, `weather_leaves` at fixed clock times. PC GPU run.
- **Owned files.** `orvale/src/weather.rs`, `terrane_app/src/weather.rs` (new), a one-line addition to `render/mod.rs`
  and `app/sky.rs` (fog input only). Those two shared files are the collision risk; check the open PRs first.
- **Decision for Nathan.** Whether rain occurs in spring at all (recommended: yes, about one day in three).

### S2. Winter ground tint (season rule)

- **What.** In winter, ground above sea level and below 90 blocks takes a pale snow tint, as a shader uniform on the
  grass colour. No world edit, no re-mesh. Snow biomes already show snow.
- **How (files).** `shader.wgsl` (a `season_snow` uniform), `ground_color.rs` (the per-biome grass colour). The biome
  colour still comes from the table; only the uniform changes.
- **Look.** Flat pale tint, grid-snapped as the shadows are. Seasons recolour only green-grass biomes, so desert and
  steppe stay as they are unless Nathan says otherwise.
- **Perf budget.** A uniform, zero CPU cost beyond the existing one.
- **Acceptance.** Captures `season_winter_spawn`, `season_autumn_spawn` at the same position. Check that the spawn plaza
  still reads as paving in winter.
- **Owned files.** `shader.wgsl`, `ground_color.rs`. Decision needed on steppe and desert.

## 6. Ambient sound and music

### A1. Ambient beds per biome and time of day (no music)

- **What.** A quiet bed that follows the biome under the player, with a 2-second crossfade. Meadow and autumn: wind and
  birdsong by day, crickets by night in autumn. Forest and pine: wind in branches, a woodpecker by day. Marsh: frogs at
  dusk and night. Beach and shore: waves and lapping (WA2). Highland: thin wind. Desert and snow: wind only. Winter
  forest: a low wind and nothing else. Birds and crickets are short procedural chirps, not samples.
- **How (files).** New `crates/orvale/src/sound/ambient.rs` (mapping from biome, season and hour to a set of layers),
  using the existing `synth::render` (`Part`, `Rng`). The renderer supplies the biome under the camera, already read
  by `app/sky.rs` `watch_biome`.
- **Look / sound.** Quiet by default: about -24 dB under the footstep and block sounds. Nathan decides the default
  volume in settings.
- **Perf budget.** Layers are pre-rendered into short loops at load (each under 2 s) and mixed in the playback callback.
  Under 1% of one core in the callback. CI does not hear sound, so this is checked by ear on the PC.
- **Acceptance.** Unit tests: every biome maps to at least one bed; the crossfade never exceeds the limiter in
  `limit.rs`. Nathan listens on the PC at dusk in marsh and in meadow.
- **Owned files.** `sound/ambient.rs` (new), `sound/mod.rs` (one `mod` line), `sound/playback.rs` (mixer hook).

### A2. Village sounds (bells, lanterns, smoke)

Bell on each full hour in the village (a struck tone with a 3-second decay), a soft lantern hum at night within
7 blocks of a lantern (`LAMP_REACH`), and the crackle of chimney smoke in V1. Same files as A1.

### A3. Music (decision first)

- **What.** A slow procedural loop per season, a pad plus sparse notes, rendered in Rust at load. Off by default until
  Nathan says otherwise.
- **Decision for Nathan.** Does Orvale want music at all? If yes, the first step is one loop (autumn) and one
  settings toggle. The rule "All Rust" holds (procedural, not files).
- **Perf budget.** Rendered once per season change, not per frame; under 2% of one core while playing.
- **Acceptance.** Loop length is a whole number of bars and the first and last sample match (no click). Nathan listens.
- **Owned files.** `sound/music.rs` (new), `sound/mod.rs`.

## 7. Village life (visuals)

### V1. Chimney smoke, lantern ignition, swaying grass

- **What.** Each lit house (`village.rs` lit houses) gives a thin column of smoke, flat grey-blue, rising and drifting
  with the wind; lanterns come on at dusk and go out at dawn, with a short ramp of the light pool; grass and leaves sway
  with a shader time term (amplitude 1 voxel at the top, zero at the root).
- **How (files).** Smoke: `terrane_app/src/weather.rs` (the same instanced quad path as S1, one more particle kind).
  Lantern ignition: `orvale/src/village.rs` for the state, `shader.wgsl` for the ramp (`LAMP_REACH`). Sway: `actor.wgsl`
  or the prop shader; the sway term is a vertex-shader addition, no CPU work.
- **Look.** Smoke is 2 to 4 blocks tall, in palette grey-blue, fading by a step (no alpha ramp).
- **Perf budget.** Smoke: at most 40 live puffs in view. Sway: under 0.2 ms GPU more than today, checked on the PC.
- **Acceptance.** Captures `village_dusk` and `village_dawn`; two captures one second apart show smoke moved and sway visible.
  The pools are still not judged on the PC GPU (VILLAGE.md Open), so the PC check is needed.
- **Owned files.** `orvale/src/village.rs` (state only), `terrane_app/src/weather.rs` (smoke, shared with S1; do S1 first).

### V2. Villagers and critters

Owned by the animation and characters thread. This plan names the hooks only: a villager's idle spot near a
house, and the bell in A2 as a cue. No file here.

## 8. Grass and detail props

### G1. Re-measure, then retune meadow density

- **What.** The spec's targets (meadow 22 to 28% cover, forest 15 to 20%, desert 2 to 4%) are right in intent. Its
  "current" numbers are from `ae2f694`. Before any change, re-measure cover per biome on `origin/main` with the spec's
  probe (`/mnt/project-files/grass-research/density_probe_main.rs`) for seeds 7, 2026 and 99.
- **How (files).** `crates/orvale/src/placement.rs` (`rules()`, `place()`, the two tests the spec lists in section 3e).
  `sprites.rs` for the sparse variants (section 3b), which the sprite thread may already own; check the open PRs.
- **Look.** Clumps read as patches with thinner edges, fewer single plants. Flowers capped at a fill of 0.3 in meadow.
- **Perf budget.** Plants per chunk down by about half; `placebench` at or under 8 microseconds per chunk (now about
  6.5 on the Linux box, measured on 4 Dec). Frame cost: measured on the PC with R2's toggle.
- **Acceptance.** `placebench` before and after; the two updated tests; PC `plants_*` presets compared with
  `/mnt/project-files/plants_*.png`. Nathan says whether the look reads right.
- **Owned files.** `placement.rs`, `sprites.rs` (sparse variants only, if the sprite thread has not merged its change).
- **Note.** #228 (denser meadows) is the newest rule. Nathan's view of "denser" is the reference; the target numbers
  need his OK before they replace #228.

## 9. Rendering performance

### R1. The plant stall (0.8 to 1.6 s near crops)

- **What.** On the PC, frames near crops stall for 0.8 to 1.6 s (the open GPU question in `stability-next.md` and the
  4 Dec ledger). Candidates to rule in or out, one at a time: the prop pump (`PropLayer::pump`, 1.5 ms a frame, PERFORMANCE.md
  "The pipeline on main"), the per-chunk `to_dense()` in `World::padded`, buffer upload size of plant chunks, and the sprite
  instance buffer rebuild.
- **How (files).** `terrane_app/src/frame_stats.rs` and the frame log (`TERRANE_FRAME_LOG_SETTLED`), instrumented with
  a per-stage timer. No behaviour change in the first PR.
- **Acceptance.** A frame log on the PC at `plants_forest` and `plants_meadow` that names the stage taking the time,
  then a fix PR that brings the stall under 50 ms or says it is not the cause.
- **Owned files.** `frame_stats.rs`, and `world.rs` only after the stability thread's PR on it is merged.

### R2. Overdraw A/B behind a toggle

- **What.** Measure overdraw by drawing plants with depth write on and off, and fragment count per pixel from a debug
  view. Keep the result behind an environment variable so it can be compared on the PC.
- **How (files).** `render/mod.rs` (a toggle, one branch), `shader.wgsl` (debug colour mode).
- **Acceptance.** Frame log at `plants_meadow` with and without the toggle on the PC, same commit. Recorded numbers,
  not a guess.
- **Owned files.** `render/mod.rs` (shared: keep the diff small), `shader.wgsl` (shared with S2; land R2 first or after S2).

### R3. Shadow map: texel snapping and culling (PERFORMANCE item 4)

Already written up in PERFORMANCE.md. Its "Suggested order" is the plan. Shadows are grid-snapped per the fixed
points, which is the texel snapping item. Not repeated here.

### R4. Vertex size (PERFORMANCE item 1)

Vertex data is about 12 times larger than it needs to be (`expand`). Already written up. Do not start it while the
stability thread has a PR on `mesh.rs`.

### R5. Grass distance thinning

Grass spec section 3d: between 0.6 and 1 times the prop LOD distance, keep a plant by a hash threshold. No alpha, no
texture. Do it after G1 so the two changes can be measured apart.
- **Acceptance.** `propbench` before and after; a far-view capture shows no hard ring at the seam.
- **Owned files.** `placement.rs` (after G1), `terrane_props/src/lib.rs`.

## 10. Owned files, summary

| Item | Files it may edit | Shared-file risk |
| --- | --- | --- |
| W1 | `terrain.rs`, `gencache.rs` (list only), `tests/core.rs` | `terrain.rs` (W3 same thread) |
| W2 | `plan.rs`, `salt.rs` (one constant) | `salt.rs` |
| W3 | `terrain.rs` | same as W1 |
| WA1 | `water.rs`, `water.wgsl` | U1 thread |
| S1 | `orvale/src/weather.rs`, `terrane_app/src/weather.rs` (new), `render/mod.rs` (one line), `app/sky.rs` (fog input) | `render/mod.rs`, `app/sky.rs` |
| S2 | `shader.wgsl`, `ground_color.rs` | `shader.wgsl` |
| A1, A2 | `sound/ambient.rs` (new), `sound/mod.rs`, `sound/playback.rs` | none |
| A3 | `sound/music.rs` (new), `sound/mod.rs` | none |
| V1 | `village.rs` (state), `terrane_app/src/weather.rs` (after S1) | `village.rs` |
| G1 | `placement.rs`, `sprites.rs` | `sprites.rs` (sprite thread) |
| R1 | `frame_stats.rs`, `world.rs` (later) | `world.rs` (stability thread) |
| R2 | `render/mod.rs`, `shader.wgsl` | same as S1 and S2 |
| R5 | `placement.rs`, `terrane_props/src/lib.rs` | after G1 |

Not owned here: launcher, menus, animation and characters, systems and mechanics, ROADMAP.

## 11. Decisions for Nathan

1. **W1**: force the autumn village biome at spawn for every seed (recommended yes). Changes the world for seeds 2026 and 1.
2. **S1**: rain in spring at all (recommended yes).
3. **S2**: winter snow tint on steppe and desert too (recommended no).
4. **A3**: music at all, and whether it is on by default (recommended: off by default, one loop first).
5. **G1**: the target meadow cover, 22 to 28%, against the denser #228 (his call).

## 12. Not verified

- Nothing above was rendered or heard. The spawn biomes come from `Terrain::column` on this box; the captures and the
  PC have not been run for any item.
- The probe used `World::new(seed, 96 << 20, None)` and the spawn column at (0, 0); it did not use a save.
- The grass spec's Ghost of Tsushima figures are secondhand (the spec says so).
- The leaves plan (`claude/project-thread-8amtt9`, `a6c56e8`) was not read in full.
- Per-item budgets (3,000 particles, 0.5 ms, 1% of a core) are proposals, not measurements.
