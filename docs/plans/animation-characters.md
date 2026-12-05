# Animation and characters: plan

Status: plan only. No code was written from this file. Written 5 Dec 2026 from `origin/main` at 812bb7f. Decisions D1 to D4 are recorded in section 6 (answered by Nate, 5 Dec 2026).
Every number below is a starting proposal to measure and tune. None has been measured, and nothing here has been
compiled or seen running. Read the code it names before changing it: a figure in this file can be stale.

## 1. What exists now

- `crates/terrane_core/src/anim.rs`: a procedural pose for a seven-joint biped (HIPS, TORSO, HEAD, ARM_L, ARM_R,
  LEG_L, LEG_R). Nothing is keyframed. `Motion` (read off `player::Player`: velocity, on_ground, sprinting, sliding,
  crouching, flying, mantle, air_jump, jump, landed, run_speed, leg) goes into `Animator::update`, which uses damped
  springs and exponential easing (the private `spring` and `ease` helpers). Constants: STRIDE_WALK 0.62 blocks,
  STRIDE_RUN 0.8, TURN_RATE 13 rad/s, FLIP_TIME 0.42 s.
- `crates/orvale_core/src/character.rs`: the dwarf rig. Four kinds (Delver, Forgewright, Warden, Elder), about 1.5 blocks
  tall, built from fine voxels with a `Paint` map. Eyes are blue-purple.
- `crates/terrane_app/src/actor.rs`: figures and particles become triangles on the CPU every frame. A figure is a few
  thousand triangles, plus soft shadows. Particles are capped at `MAX_PARTICLES = 600`.
- `crates/orvale_core/src/character_fx.rs`: dust and spark specs with no graphics. `terrane_app/src/app/character.rs` turns
  them into particles.
- First-person hand: the third-person arm at the figure's own size (memory/sessions/archive/2026-12-04-first-person-hand-one-size.md).
  Its motion has not been seen on the PC.
- `crates/orvale_core/src/sprites.rs`: fox, songbird (`bird(up: bool)`, two wing poses) and a bat-like critter. All are
  static 10 x 10 x 10 templates facing +x. None of them move.
- Capture presets that already exist: `dwarf_third_person`, `dwarf_action`, `dwarf_hold`, `dwarf_flight`,
  `dwarf_fly_chase`, `hand_idle`, `hand_swing`, `hand_hold_axe`, `crack_8`, `edit_place_grass`, `place_grass_view`,
  `item_feel`, `stand_plaza`. Each one is a single frame.
- `app/character.rs` imports `orvale`, so it stays on `KNOWN_BREAKS` until the game seam exists.

Gaps:
- No villagers. No companions. Critters are still.
- Jump, landing, swing and held-item motion have never been checked by eye. The session notes say so.
- No preset shows motion over time.

## 2. Rules every item follows

1. **Engine or game.** Rig maths, easing, camera and actor drawing stay in `terrane_core` and `terrane_app`, with no game
   names. Figure shapes, colours and timings that belong to Orvale go in `crates/orvale_core`. Do not add to `KNOWN_BREAKS`.
2. **Look.** Flat palette colours, no textures, shade is blue-purple (never black), grid-snapped shadows. Do not scale or
   tilt terrain blocks for feedback. The block grid is a fixed point.
3. **Determinism.** Visuals use `dt` and counters, never a random source. Villagers and critters are placed from the seed,
   so one seed gives one village. Captures must repeat exactly.
4. **Cost.** Figures are rebuilt on the CPU each frame, so every PR states its budget (below) and a before and after
   number from `bench` or `TERRANE_FRAME_LOG_SETTLED`, with the core count and seed written down.
5. **Units.** One fine voxel is a tenth of a block. Speeds are in blocks per second. Angles are radians in code and
   degrees in this file.
6. **Reference clips.** The @cezoram_ clips are for technique and mood only. No characters, assets or frames are copied or
   committed. The repo is public.

### Budgets (proposed)

| Thing | Triangles (model) | CPU per frame | Count cap |
| --- | --- | --- | --- |
| Player dwarf | at most 4,000 | at most 0.15 ms | 1 |
| Villager | at most 2,500 | at most 0.05 ms | 12 animated within 40 blocks; the rest frozen |
| Companion | at most 2,000 | at most 0.05 ms | 1 |
| Critter (whole-sprite transform only) | at most 600 | at most 0.01 ms | 30 in view |
| Particles | n/a | at most 0.1 ms | 600 total (existing cap) |

Figure CPU in total: at most 1 ms on the PC bench. Frame time must not rise by more than 0.3 ms. Reuse buffers. Do not add
a per-frame allocation that grows with the number of figures.

## 3. Items

### A. Motion capture strip (do first)
- **What:** a multi-frame preset, `anim_strip <motion>`, that steps the animator at 1/30 s and tiles 8 frames into one
  contact sheet PNG. Motions: walk, run, jump, land, swing, hold, fly. Also a continuity test: no joint moves more than
  a set angle between frames (start at 25 degrees per frame and tighten it once the numbers are known).
- **How:** a new arm in `terrane_app/src/capture.rs`, written like the existing presets. A scripted `Motion` sequence
  drives `Animator::update`. The test is `crates/terrane_core/tests/anim_continuity.rs`.
- **Look:** 8 frames per motion, 2 px gaps, the Orvale background colour, one row per motion.
- **Budget:** test and capture only. No runtime cost.
- **Acceptance:** `cargo test --release -p terrane_core --test anim_continuity` passes. The preset runs headless on Linux.
  A GPU machine renders it and Nate sees the sheet in the project chat.
- **Owns:** `crates/terrane_app/src/capture.rs` (a small addition; say so in the PR), `crates/terrane_core/tests/anim_continuity.rs` (new).

### B. Easing helpers (do first, tiny)
- **What:** named curves the other items use: ease-out cubic, ease-in-out sine, back-out (about 8 to 10 percent overshoot),
  and the spring step that is already private.
- **How:** public functions in `crates/terrane_core/src/anim.rs`, or a new `tween.rs` with no dependencies. Unit tests:
  0 at t=0, 1 at t=1, monotone where the curve says so.
- **Budget:** negligible.
- **Owns:** `anim.rs` (new public functions only). Nothing else changes in this step.

### C. Player dwarf locomotion
- **What:** audit and tune what `anim.rs` already does. Add three things it lacks: jump anticipation, a landing recovery,
  and an idle breath. This is tuning, not a rewrite.
- **Timings (proposed):**
  - Walk stride 0.62 blocks and run stride 0.8 (existing). Arms lead by about 15 degrees when sprinting.
  - Idle breath: 3.2 s cycle. Chest rises 0.3 voxel, head 0.2 voxel. Starts after 0.5 s still, eased in over 0.4 s.
  - Jump: anticipation 0.08 s (knees bend about 15 degrees, arms swing back about 20 degrees, ease-in). Take-off 0.10 s
    (ease-out). Apex hold, then the fall with arms out.
  - Landing: the existing `squash` compresses for 0.12 s (ease-out), then a 0.18 s recovery spring. Start with stiffness
    about 180 and damping about 22, then tune.
  - Air-jump flip: FLIP_TIME 0.42 s (existing). Turn rate 13 rad/s (existing).
  - Feet must not slide. The existing `leg` value already does this, so keep it.
- **Look:** the dwarf is stocky. Legs swing less than a human's, and arms swing about 70 percent of the walk amplitude.
- **How:** phase logic in `terrane_core/src/anim.rs`. Proportions through `PIVOTS` and the rig in
  `orvale/src/character.rs`. `player.rs` is not touched; movement is out of scope.
- **Budget:** pose maths at most 0.02 ms.
- **Acceptance:** `anim_strip` walk, run, jump and land; the existing `dwarf_third_person` and `dwarf_action` presets. A PC
  play test of jump and landing, since neither has been seen.
- **Owns:** `terrane_core/src/anim.rs`, `orvale/src/character.rs`.

### D. Swing and break feedback
- **What:** the swing that plays while break is held, and what each hit does.
- **Timings (proposed):**
  - Wind-up 0.10 s (ease-in). Strike 0.07 s (ease-out, the fastest part). Recovery 0.20 s (spring with a little overshoot).
  - A cycle is 0.45 s while break is held. The next cycle starts when the recovery ends.
  - Arc by tool family: axe chop is a 110 degree shoulder arc from above. Pick is a 70 degree arc with a wrist flick.
    Hand is a 50 degree swipe. Swing speed does not depend on the tool (decision D1), so only break time changes.
- **Impact:** the strike frame raises a `Hit` event. The event moves the crack overlay one stage (the `crack_8` ladder, 8
  stages, following the existing break timer), spawns up to 6 chips in the block's own colour as dust, and for stone and
  iron adds sparks from `character_fx::sparks`.
- **Creative:** a one-shot break flashes the block's own colour for 0.08 s, then removes it. No texture.
- **Adventure:** no swing, because nothing can break.
- **How:** arc data in `orvale/src/character.rs`. Chip specs in `orvale/src/character_fx.rs`. Event to particles in
  `terrane_app/src/app/character.rs`. The break timer in `orvale/src/breaking.rs` is read, not changed.
- **Budget:** at most 6 live chips per break. Each chip is a few triangles.
- **Acceptance:** `hand_swing`, `hand_hold_axe`, `crack_8`, `dwarf_action`, and `anim_strip swing`. A PC play test on a real
  break.
- **Owns:** `orvale/src/character.rs`, `character_fx.rs`, `terrane_app/src/app/character.rs`.

### E. Held items
- **What:** the item in the hand moves with the hand for every family: axe, pick, sword, sapling and grass, block.
  Models come from the item models that #258 added.
- **How:** a hand socket on ARM_R, a point at the palm in model units. The item is a small fine-voxel model parented to it.
  Grip offsets per family go in `orvale/src/item_look.rs`. Read that file first. Its owner must agree to the change.
  Models are cached by item id, so a swap rebuilds once.
- **Motion:**
  - Switching the hotbar slot: the old item drops over 0.12 s (ease-in), and the new one rises over 0.18 s with about
    8 percent overshoot (back-out).
  - Placing: the arm pushes forward 0.12 s (ease-out), then returns over 0.20 s.
  - Sprinting: the item tilts back 12 degrees over 0.2 s.
  - Flying: the item is held low at the hip, as in the existing `flying` pose.
- **Budget:** one extra model per dwarf, at most 600 triangles.
- **Acceptance:** `dwarf_hold`, `hand_hold_axe`, `item_feel`, and `anim_strip hold` for a slot switch.
- **Owns:** `orvale/src/item_look.rs` (coordinate with the items owner), `orvale/src/character.rs`.

### F. First-person hand
- **What:** the hand's motion in first person: walk bob, idle sway, landing dip, raise on switch.
- **Timings (proposed starting points; read the current values in `app/character.rs` first):**
  - Walk bob: 0.06 block amplitude, one cycle per stride. Sprint 0.09. Eased in and out, so stopping does not snap.
  - Idle sway: a 4 s Lissajous curve, 0.01 block.
  - Landing dip: a spring from 0.08 block down, settled in 0.3 s.
  - Raise on switch: 0.18 s, back-out.
  - Offset is relative to the camera and keeps the hand low and to the right, clear of the crosshair.
- **How:** the hand transform in `terrane_app/src/app/character.rs`. Motion comes from `Animator`. The hand is the
  third-person arm at one size, so there is no second model.
- **Budget:** at most 0.02 ms.
- **Acceptance:** `hand_idle`, `hand_swing`, `hand_hold_axe`, with the crosshair checked clear in each. The real test is a
  PC play test.
- **Owns:** the hand part of `terrane_app/src/app/character.rs`.

### G. Villagers
- **What:** ambient villagers on the spawn plaza and village paths. Fine-voxel figures on the same seven-joint rig, at
  about 1.2 blocks tall (shorter than a dwarf). Three cloth looks, such as Cloak, Apron and Hood, in the Orvale palette.
- **States (all procedural):**
  - Idle: a 6 s weight shift. When the player is within 6 blocks, the head turns toward them over 0.5 s, holds for 2 s,
    then returns.
  - Walk: along the village path network in `docs/game/VILLAGE.md`. Stride 0.5 blocks. Turns before it stops at a waypoint.
  - Talk: when the player stays within 3 blocks and looks at them for 1 s, a 1.2 s nod and gesture plays. Each villager does
    this at most once per 30 s.
  - Work: a looping 1.6 s action (sweeping or chopping) at a work spot.
- **Determinism:** position, look and schedule come from the seed and the season clock. Nothing is saved, so villagers are
  ambient (decision D2).
- **How:** spawn points and paths from `orvale/src/village.rs`. A new `orvale/src/villager.rs` holds the look, schedule
  and states. Drawing goes through `terrane_app/src/actor.rs`.
- **Budget:** 12 animated within 40 blocks. Others are frozen at pose zero.
- **Acceptance:** `village_fields`, `village_aerial`, `stand_plaza`, and a new `villager_lineup` preset that shows the three
  looks in the four states. Check frame time with 12 villagers on screen.
- **Owns:** `orvale/src/villager.rs` (new). `village.rs` belongs to world-immersion, so coordinate before editing it.

### H. Critters
- **What:** the fox, the songbird and the bat-like critter move without a new rig. Each is one whole sprite with a
  transform and a pose index.
- **Songbird:** flaps by swapping `bird(false)` and `bird(true)` at 8 Hz in flight. Perched, it stays still. Hops are a
  0.3 block arc, one every 0.35 s.
- **Fox:** a 0.25 block trot hop on a 0.4 s cycle. It looks toward the player within 8 blocks. Within 4 blocks it flees at
  1.2 times its walk speed for 3 s, then returns to rest.
- **Bat-like critter:** a 0.15 block flutter at 3 Hz, circling a point 2 blocks away.
- **How:** behaviour in a new `orvale/src/critter.rs`. The transform and pose index are data passed to the instanced prop
  path in `terrane_props`. Templates stay in `orvale/src/sprites.rs`.
- **Budget:** at most 0.01 ms per critter, 30 in view.
- **Acceptance:** a new `critter_strip` preset with the three animals across a few frames, and `plants_meadow` to check
  scale against the grass.
- **Owns:** `orvale/src/critter.rs` (new). Template edits in `sprites.rs` belong to world-immersion.

### I. Companions
- **What:** a companion follows the player. Its shape is not decided. Take it from the Companions page in the Hearthbook
  (`central-menu/mockup_companions.png`). This plan assumes a small figure on the seven-joint rig at 0.6 scale.
- **Follow:** it stays 2.5 blocks behind and 1 block to the left. A spring (start with stiffness about 40, damping about 9)
  makes it lag on turns and settle after the player stops.
- **Poses:** it sits after 2 s of player stillness and stands again when the player moves 3 blocks.
- **Catch-up:** if it is more than 12 blocks away, it waits for flat ground near the player, then fades in over 0.3 s.
- **What it does** (stats, abilities) belongs to systems-mechanics. The picker belongs to menus-ui. This item only moves it.
- **Budget:** at most 0.05 ms.
- **Acceptance:** a `companion_follow` preset with a fixed frame list: walk, turn, stop, sit.
- **Owns:** `orvale/src/companion.rs` (new). Depends on the systems-mechanics stat hook and the menus-ui picker.

### J. Camera feel
- **What:** small camera motion that matches what the body is doing.
- **Timings (proposed):**
  - Stride bob in third person: 0.03 block vertical on a walk, 0.04 on a run, eased.
  - Landing kick uses the existing `Orbit::kick`. Its size scales with landing speed, is capped at 0.6 degrees of pitch,
    and decays over 0.25 s.
  - Sprint field of view: +4 degrees over 0.4 s (ease-out), then back over 0.5 s. First check whether
    `terrane_core/src/camera.rs` has a FOV field. If not, add one to the engine's view struct.
  - Each break hit: a 0.3 degree kick lasting 0.05 s.
  - Smoothing: exponential rate 14/s on follow position and 10/s on third-person yaw. Mouse look is raw, with no smoothing.
- **Setting:** "Reduce camera motion" in Settings. It scales bob, kick and FOV by 0.3. Its default is decision D3. The row
  goes in `orvale/src/settings.rs`, and the menu is menus-ui's.
- **Budget:** none measurable.
- **Acceptance:** `dwarf_fly_chase`, `dwarf_third_person`, `far_view`, and a PC play test for feel.
- **Owns:** `terrane_core/src/camera.rs` (kick and FOV), `orvale/src/settings.rs` (one row).

## 4. Order and ownership

Only one thread edits `anim.rs` at a time. Each item is its own PR, from a fresh `origin/main`, as the workflow requires.

1. **Phase 1:** A (capture strip) and B (easing helpers). Small, and every later item uses them.
2. **Phase 2, animation thread:** C, then D, E and F. This is the player's motion. Each item is verified with the strip
   before the next one starts.
3. **Phase 3, parallel with phase 2 by a second thread:** H (critters, low risk, cheap) and J (camera, in the engine camera
   file, so only one owner).
4. **Phase 4:** G (villagers) after world-immersion's village work has landed. I (companions) after the Companions page
   (menus-ui) and the systems-mechanics stat hook.

At most three code threads at once, per Nate's pace rule.

## 5. Acceptance for every item

- `cargo test -p terrane_core` passes, and the boundary guard passes.
- Both app builds are green on CI. This means it compiles, not that it looks right.
- Motion items attach an `anim_strip` sheet to the PR once the preset exists.
- Each motion item gets a PC GPU check and a play test from Nate before its numbers are called final.
- Performance: a `bench` before and after on the PC (i7-13700), with the core count and seed written in the PR.

## 6. Decisions

Nate answered these on 5 Dec 2026 (D1 and D2 explicitly; D3 and D4 by keeping the plan's recommendations).

- **D1. Decided: no.** The held tool does not change swing speed. Only break time changes, so the swing feels the same
  for every tool.
- **D2. Decided: ambient.** Villagers are ambient: seeded, not saved. Position, look and schedule come from the seed
  and the season clock.
- **D3. Decided: off.** "Reduce camera motion" is off by default (plan recommendation, kept by Nate's answer).
- **D4. Decided: the Companions mockup figure.** The first companion is the figure from the Companions page mockup
  (`central-menu/mockup_companions.png`), at 0.6 scale on the seven-joint rig (plan recommendation, kept by Nate's answer).

## 7. Notes for whoever picks this up

- Start with `terrane_core/src/anim.rs`, `orvale/src/character.rs` and `terrane_app/src/actor.rs`.
- Read the current hand values in `terrane_app/src/app/character.rs` before tuning them. The numbers above are guesses at
  where they should be.
- Check which of the existing presets still renders after any change, as well as the new ones.
- Nothing in this file has been measured or seen running.
