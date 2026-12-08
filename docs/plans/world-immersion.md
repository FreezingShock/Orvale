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
   measured on `ae2f694`, so its "current" column is stale. Nathan (5 Dec) wants the grass kept dense, so the thinning targets are dropped (G1). The job is to make the density cheap (G2).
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
- Each item that changes the world runs `cargo run --release -p orvale_core --bin digest` for seeds 7, 2026 and 1, and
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
| 1 | W1 Autumn village biome | Approved by Nathan (5 Dec). The first thing he sees | Nothing |
| 2 | R1 Plant stall, R2 overdraw A/B | Open GPU questions since 4 Dec, and they block the grass work | PC run |
| 3 | G1 and G2 Dense grass, made cheap | Nathan likes a lot of grass (5 Dec). Density stays; the cost moves | R2 for the cost check |
| 4 | S1 Weather (rain in spring, snow in winter) | Biggest jump in immersion for the least world change | Nothing |
| 5 | A1 Ambient beds (villagers ambient only) | Cheap, no world change, makes the biomes feel different | Nothing |
| 6 | W2 Landmarks by terrain | Changes the world; needs the digest review | W1 merged, to keep the digest diff readable |
| 7 | M1 to M3 Music system | Nathan wants many songs playing almost all the time (5 Dec) | Wave 1 scores written |
| later | W3 marsh fix, W4 valleys, M4 combat tension | Small or deferred | Nothing / a flow-based method / the combat thread |

The "Lead stability, speed and audits" thread works on R items in parallel. Before a R item starts, check the open PR list
for the files it touches, so two threads do not edit `world.rs`, `render/mod.rs` or `app/sky.rs` together.

## 3. Worldgen

### W1. Force the autumn village biome at spawn (approved by Nathan, 5 Dec)

- **What.** Every column inside the spawn plaza's flat pad is biome **Autumn** (grass block in olive, autumn trees; `OliveGrass` is retired), and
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
- **Decision.** Approved for every seed. The village will change heavily, so expect more spawn-area changes later. A
  saved world keeps its edits; cached chunks are rebuilt from the new rule.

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
- **How (files).** New `crates/orvale_core/src/weather.rs` (rules: state, schedule, intensity, all pure functions of the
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
- **Decision.** Rain in spring is approved (Nathan, 5 Dec).

## 6. Ambient sound and music

### A1. Ambient beds per biome and time of day (sound under the music)

- **What.** A quiet bed that follows the biome under the player, with a 2-second crossfade. Meadow and autumn: wind and
  birdsong by day, crickets by night in autumn. Forest and pine: wind in branches, a woodpecker by day. Marsh: frogs at
  dusk and night. Beach and shore: waves and lapping (WA2). Highland: thin wind. Desert and snow: wind only. Winter
  forest: a low wind and nothing else. Birds and crickets are short procedural chirps, not samples.
- **How (files).** New `crates/orvale_core/src/sound/ambient.rs` (mapping from biome, season and hour to a set of layers),
  using the existing `synth::render` (`Part`, `Rng`). The renderer supplies the biome under the camera, already read
  by `app/sky.rs` `watch_biome`.
- **Look / sound.** Quiet by default: about -24 dB under the footstep and block sounds. Nathan decides the default
  volume in settings.
- **Perf budget.** Layers are pre-rendered into short loops at load (each under 2 s) and mixed in the playback callback.
  Under 1% of one core in the callback. CI does not hear sound, so this is checked by ear on the PC.
- **Acceptance.** Unit tests: every biome maps to at least one bed; the crossfade never exceeds the limiter in
  `limit.rs`. Nathan listens on the PC at dusk in marsh and in meadow.
- **Owned files.** `sound/ambient.rs` (new), `sound/mod.rs` (one `mod` line), `sound/playback.rs` (mixer hook).

### M1. The music director (state, not a playlist)

- **What.** One director picks the track family from the state, every few seconds: biome under the player, season,
  hour, game mode (survival, creative, adventure, spectator), location tags (village, mining area, wall, forge, castle,
  trail, shore, landmark), and later tension (combat, danger). It never picks the same track twice in a row, and it
  never repeats the last three tracks of a family.
- **How (files).** New `crates/orvale_core/src/sound/music/director.rs` (the rules: state in, track family out; pure
  functions, testable with no audio device). New `crates/orvale_core/src/sound/music/mod.rs`.
- **Look / feel.** Nathan wants music playing almost all the time. So the director keeps a soft pad under the track at
  all times, and a track starts only after the previous one has faded. There is no full silence except in menus.
- **Perf budget.** Director: under 20 microseconds per call, called about once a second.
- **Acceptance.** Unit tests: the same state always gives the same family; every biome and season has at least one
  track; no track repeats within three picks; a mining-area state picks a mining family.
- **Owned files.** `sound/music/` (new), `sound/mod.rs` (one `mod` line).

### M2. The track library: original songs, written as data

- **What.** Many songs, each two to four minutes, rolled out in waves. Wave 1 is four tracks: village autumn, meadow day,
  forest night and a mining cavern. Each track is a family member, tagged with the states it fits.
- **How (files).** Songs are score data in Rust (tempo, key, chord and melody events) in
  `sound/music/scores/*.rs`. The existing procedural synth (`sound/synth.rs`) renders them. This keeps the "All Rust"
  rule and needs no audio files.
- **Feel.** Take the pacing and mood of Minecraft's soundtrack as a reference: sparse piano-like tones, slow pads, long
  gaps between phrases, short simple motifs that come back. Write every melody from scratch. Do not transcribe,
  imitate a melody, or reuse chords or progressions from any existing game. Describe the qualities, not the notes.
- **Decision (my call, flagged).** Score data in Rust, not recorded audio files. If Nathan wants recorded or licensed
  audio later, that changes the rule about assets and needs his OK.
- **Acceptance.** Each track renders without NaN or clipping (peak under 0.9), with no click at the loop boundary, and
  Nathan listens to wave 1 on the PC.
- **Owned files.** `sound/music/scores/` (new), nothing else.

### M3. Fades, mixing and memory

- **What.** Fade-in over 8 to 12 seconds at a track start. Crossfade of 6 seconds on a track change, never a hard cut.
  Fade out over 2 seconds when a menu opens. Music has its own volume slider in Options, default low, and it ducks to
  30 percent while paused.
- **How (files).** `sound/music/playback.rs` (the crossfade and the ring buffer), `sound/playback.rs` (the mixer hook,
  shared with A1), Options slider in `orvale_game/src/menu/` (owned by the menus thread; ask it first).
- **Perf budget.** A three-minute track is about 11 MB as 16-bit mono at 32 kHz. So tracks render ahead on a worker
  thread in 10-second blocks into a ring of at most two tracks (about 24 MB). Playback costs under 2 percent of one core.
  Nothing is rendered at load, so start-up does not grow with the library.
- **Acceptance.** A timer shows the render stays ahead of playback at 2 tracks in memory. Nathan checks the fades by ear.

### M4. Later: tension and combat states

Once combat exists, the director adds a tension family that fades in over 10 seconds and returns to the calm family after
a quiet minute. No file here; it waits for the combat thread.

## 7. Village life

Dropped for now (Nathan, 5 Dec): the village will change heavily, so chimney smoke, lantern ignition and sway wait.
Villagers are ambient only (Nathan's answer), which means no villager AI and no villager items in this plan. The
ambient beds in A1 are the only sound that the village needs from this plan.

## 8. Grass and detail props

### G1. Keep the grass dense (decided by Nathan, 5 Dec)

- **What.** Keep meadow and marsh dense. Nathan likes a lot of grass, so the grass spec's thinning targets (22 to 28 percent
  meadow cover) are dropped. The clump grid from #155 and the denser meadows from #228 stay. The job is to make the same
  density cheap, in G2.
- **How minecraft does it (checked).** Minecraft draws grass as a cross of two quads per tuft, baked into each chunk's
  mesh, so the whole chunk is one draw with the rest of the terrain. Far chunks are culled by the frustum, and the
  distance fog hides the rest. Tall grass tints come from a per-biome colour map, not per-blade data. A web search found
  only a summary of this (vkguide, "High-performance voxel and mesh rendering", describes Minecraft-like grass as an
  X-shaped two-quad mesh per clutter unit). I did not check Minecraft's source or its docs. Treat the details as a
  reference to test, not as fact.
- **How (files).** `placement.rs` keeps the density rules as they are. `sprites.rs` keeps the sparse variants from the
  grass spec (section 3b), which add shape variety without thinning.
- **Look.** Same density, same palette tints. Nothing changes in the world, so the digests stay equal.
- **Acceptance.** `placebench` unchanged or faster. The two grass tests from the spec stay as the biome tests they are.
  PC `plants_*` presets compared with `/mnt/project-files/plants_*.png`. Nathan says whether it reads right.
- **Owned files.** `placement.rs`, `sprites.rs`.

### G2. Dense grass, made cheap

- **What.** Two levels of grass cost. Within about 40 blocks of the camera, grass is instanced per tuft as now. Beyond
  that, grass is baked into the chunk mesh as cross quads, so it costs the same as terrain, with the frustum culling
  and the chunk LOD that already exist. Each chunk stores its grass in one buffer, built on a worker thread when the
  chunk meshes, and rebuilt only when the chunk changes.
- **How (files).** `terrane_props/src/lib.rs` (the instance path, near only), `terrane_core/src/mesh.rs` (grass cross
  quads for far levels, shared with the leaf work, so check the open PRs first), `terrane_app/src/cull.rs` (count
  grass per chunk for the cull). The far-cross path reuses the existing cutout pass (RENDERING_ROADMAP S4).
- **Perf budget.** At 1080p on the RTX 3060 Ti: at most 1.5 million grass triangles in view, 60 fps settled at the
  plant presets (measured with `TERRANE_FRAME_LOG_SETTLED=1`). Chunk grass build under 2 ms on a worker thread. Each chunk's
  grass buffer under 64 KB.
- **Acceptance.** Captures at 20, 60 and 120 blocks from a meadow: no hard ring at the seam (the seam is the LOD edge),
  no shimmer when the camera moves. `propbench` and `bench` before and after on the same commit. PC GPU run after merge.
- **Owned files.** `terrane_props/src/lib.rs`, `terrane_app/src/cull.rs`. `mesh.rs` only with the leaf thread's agreement.
- **Depends on.** R1 (plant stall) and R2 (overdraw A/B) first, so the cost is measured before and after.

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
- **Owned files.** `render/mod.rs` (shared: keep the diff small), `shader.wgsl` (shared with the sky thread; land R2 first or after it).

### R3. Shadow map: texel snapping and culling (PERFORMANCE item 4)

Already written up in PERFORMANCE.md. Its "Suggested order" is the plan. Shadows are grid-snapped per the fixed
points, which is the texel snapping item. Not repeated here.

### R4. Vertex size (PERFORMANCE item 1)

Vertex data is about 12 times larger than it needs to be (`expand`). Already written up. Do not start it while the
stability thread has a PR on `mesh.rs`.

## 10. Owned files, summary

| Item | Files it may edit | Shared-file risk |
| --- | --- | --- |
| W1 | `terrain.rs`, `gencache.rs` (list only), `tests/core.rs` | `terrain.rs` (W3 same thread) |
| W2 | `plan.rs`, `salt.rs` (one constant) | `salt.rs` |
| W3 | `terrain.rs` | same as W1 |
| WA1 | `water.rs`, `water.wgsl` | U1 thread |
| S1 | `orvale/src/weather.rs`, `terrane_app/src/weather.rs` (new), `render/mod.rs` (one line), `app/sky.rs` (fog input) | `render/mod.rs`, `app/sky.rs` |
| A1 | `sound/ambient.rs` (new), `sound/mod.rs`, `sound/playback.rs` | `sound/playback.rs` (M3 same thread) |
| M1 to M3 | `sound/music/` (new), `sound/mod.rs`, `sound/playback.rs` (M3), Options slider (ask the menus thread) | `sound/playback.rs` |
| G1 | `placement.rs`, `sprites.rs` | `sprites.rs` (sprite thread) |
| G2 | `terrane_props/src/lib.rs`, `terrane_app/src/cull.rs`, `terrane_core/src/mesh.rs` (only with the leaf thread) | `mesh.rs` (leaves) |
| R1 | `frame_stats.rs`, `world.rs` (later) | `world.rs` (stability thread) |
| R2 | `render/mod.rs`, `shader.wgsl` | same as S1 (`render/mod.rs`) and the sky thread (`shader.wgsl`) |

Not owned here: launcher, menus, animation and characters, systems and mechanics, ROADMAP.

## 11. Decisions (answered by Nathan, 5 Dec)

1. **W1** force the autumn village biome at spawn for every seed: yes.
2. **S1** rain in spring: yes.
3. **S2** winter snow tint on desert and steppe: no (item removed).
4. **Village life**: dropped for now, since the village will change heavily. Villagers are ambient only.
5. **G1** grass: keep it dense. The thinning targets are dropped, and G2 makes the density cheap (5 Dec).
6. **M1 to M3** music: wanted, many songs, playing almost all the time, each two to four minutes, by environment,
   game mode and time (5 Dec). Original music only, inspired by the pacing of Minecraft's soundtrack, not copied.
7. **M2 format** (my call, to confirm): songs are score data in Rust, not audio files.

## 12. Not verified

- Nothing above was rendered or heard. The spawn biomes come from `Terrain::column` on this box; the captures and the
  PC have not been run for any item.
- The probe used `World::new(seed, 96 << 20, None)` and the spawn column at (0, 0); it did not use a save.
- The grass spec's Ghost of Tsushima figures are secondhand (the spec says so).
- The leaves plan (`claude/project-thread-8amtt9`, `a6c56e8`) was not read in full.
- Per-item budgets (3,000 particles, 0.5 ms, 1% of a core, 1.5 million grass triangles, 2 ms per chunk) are proposals.
- How Minecraft draws grass (G1) comes from one web summary and general knowledge. It was not checked against Minecraft's source or docs.
- Music is not composed yet. Wave 1 is a plan, and no track has been heard.
