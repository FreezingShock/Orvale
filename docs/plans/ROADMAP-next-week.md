# Orvale: roadmap for next week (updated 5 Dec 2026)

Status: **plan.** Sequences the area plans on `main` into waves of at most four threads, with no two threads in a wave
editing the same file. Where the game should go is in `docs/game/VISION.md` (living). Today's audit is
`docs/audits/AUDIT_2026-12-05.md`.

## 1. Answer first

- **The area plans replace the first roadmap.** The thirteen W-plans I wrote earlier were a duplicate of work the area
  threads had already planned in more depth. I removed them. Only `W03-pc-gpu-checks.md` is kept, because no area plan
  covers the PC checks.
- **Start with four threads:** #325 (button skills) is already merged, so start with the Title menu, IDs and saves, and the spawn biome (6 Dec: the seed picks it).
  Then the rest by wave.
- **The PC checks come first in practice.** Nothing from 5 Dec has been seen on a GPU. The PC run in `W03` tells the
  plant-stall and overdraw work whether it is needed.
- **Three things need Nate's answer before they start:** the decision in `systems-mechanics.md` section 2 (D1, the gear
  loop gate), the mining-cave digest re-baseline (`skill-areas.md` section 4), and the music default (`VISION.md`).

## 2. What is on `main` and open now

| Item | Status | Plan |
| --- | --- | --- |
| #325 button skills: save, Hearthbook page, perks, chimes, tiers | Merged (closed, checked 6 Dec 2026 on GitHub) | `systems-mechanics.md` 3.2 |
| #343 leaves as volumetric bushes | Closed, merged (6 Dec); not GPU-checked | `leaves-bushiness.md` |
| #334 F3 top-left debug readout | Closed, merged (6 Dec) | `menus-ui.md` MU-12 (F3 thread) |
| #250 Mac updater | Open, not auto-merge | Needs Nate |
| #76 fine water under coarse ground | Draft, no owner | Leave alone |
| #95 stat and gear loop (old) | Closed, superseded by `skill-stats.md` | — |

## 3. Plans on `main`

| Plan | Covers | Owns (main files) |
| --- | --- | --- |
| `systems-mechanics.md` | Crafting, drops, pack, IDs part 2, saves, fishing, crops, ores, quests, collections, combat, gear loop | `save/codec.rs`, `buttons/save.rs`, `gameplay/*`, `hub/` data functions |
| `skill-stats.md` | 72 stats in six skills, grouped unlocks, button tiers | `catalog.rs`, `gameplay/profile.rs` (after IDs) |
| `skill-areas.md` | Unique zones: tree tiers, ponds, caves, enemy rings, crop fields, the Gilded family | `terrane_core/src/zone.rs` (new), `areas`, `ground.rs` (with world) |
| `world-immersion.md` | Autumn spawn, landmarks, water bands, weather and rain, ambient sound and music, grass, rendering performance | `terrain.rs`, `plan.rs`, `water.rs`, `weather.rs`, `sound/*`, `render/mod.rs`, `shader.wgsl` |
| `menus-ui.md` | Title, menu morphs, buttons, Options, pause, Hearthbook, HUD, chat | `menu/*`, `hud/*`, `toast.rs`, `chat.rs` |
| `animation-characters.md` | Animation continuity, characters, cast and swing | `anim.rs`, `character.rs`, `anim_continuity.rs` (new) |
| `launcher-devtools.md` | Launcher updates, news, version tags | `orvale_launcher/src/process.rs`, `main.rs` (Updates sheet) |
| `leaves-bushiness.md` | Volumetric leaves, near rings | `shader.wgsl` (leaf kinds), `mesh.rs` (leaf volume), `worker.rs` |
| `stability-next.md` (#324) | GPU start checks, TRN5 save check, cold generation and meshing speed | `world.rs`, `mesh.rs`, `terrain.rs` (speed only) |
| `W03-pc-gpu-checks.md` | GPU and PC checks for landed work | None (session log only) |

## 4. Waves

Each wave runs at most four threads. A wave starts when the threads it needs have merged.

### Wave 1 (now)

| Thread | Plan and items | Owns |
| --- | --- | --- |
| A | (#325 merged 6 Dec) settle D1 with Nate | `buttons/*`, `hub/` (per #325) |
| B | `menus-ui` Title: MU-1, MU-2, MU-3 | `menu/title.rs`, `menu/look.rs`, camera hook in `app/frame.rs` |
| C | `systems-mechanics` 3.7 IDs part 2, then 3.8 saves | `save/codec.rs`, `catalog.rs`, `terrane_core/src/ids.rs` |
| D | `world-immersion` W1 autumn spawn (approved 5 Dec), W3 marsh speckle | `terrain.rs`, `gencache.rs` (list only), `tests/core.rs` |

W03 (PC checks) runs alongside Wave 1. It edits no files.

### Wave 2

| Thread | Plan and items | Needs |
| --- | --- | --- |
| E | `menus-ui` Menus: MU-4 to MU-8 (morphs, hover, Options, pause) | B merged (MU-6 before MU-7) |
| F | `menus-ui` Hearthbook MU-9 (Opus 5.5 low) | A merged (Skills page reads the ledger) |
| G | `stability-next` steps 1 to 4: cold generation and meshing | #324 steps only. Owns `world.rs`, `mesh.rs` |
| H | `systems-mechanics` 4.2 crops and 4.7 crop rule | D merged (`ground.rs` tilled block needs world's OK) |

### Wave 3

| Thread | Plan and items | Needs |
| --- | --- | --- |
| I | `world-immersion` A1 ambient beds, M1 to M3 music director | Options slider from E |
| J | `leaves-bushiness` volumetric leaves | G merged (both touch `mesh.rs`; G goes first) |
| K | `skill-areas` order 1 and 2: gates and combat rings (orvale only, no world change) | A merged |
| L | `menus-ui` HUD MU-10, MU-11 | E merged (MU-6) |

### Wave 4

| Thread | Plan and items | Needs |
| --- | --- | --- |
| M | `systems-mechanics` 4.1 fishing and `skill-areas` P1, P2 ponds (after WA1) | WA1 from `world-immersion` (water) |
| N | `skill-stats` steps 1 and 2 (stat catalogue, stat levels, save line) | 3.7 IDs merged (C) |
| O | `world-immersion` R1 plant stall, R2 overdraw A/B | W03 PC results |
| P | `systems-mechanics` 4.3 ores, 4.5 quests, 4.6 collections | C and N merged |

### Gated (do not start until its condition is met)

- **Mining caves** (`skill-areas` 3.3, order 7): the largest change. Needs the PC GPU run of the open questions, and the
  re-baseline of the digests in its own commit (its section 4 says how).
- **Combat and enemies** (`systems-mechanics` 4.4, `skill-stats` section 6): last of the new mechanics, after the enemy layer
  and the PC check.
- **Gear loop** (`systems-mechanics` 3.9): after D1 is settled by Nate.
- **Launcher and animation-characters** run on their own plans' order. I have not read their build-order sections, so
  this roadmap does not sequence them. Their owned files do not overlap with the waves above, except `character.rs`
  (animation's; cast and swing changes go through it).

## 5. Files that more than one plan touches

These are the collisions the plans name. Two threads never edit the same one in the same wave.

| File | Plans | Rule |
| --- | --- | --- |
| `mesh.rs` | stability (G), leaves (J), grass G2 (world) | G before J. Grass waits for J |
| `render/mod.rs` | weather S1, overdraw R2, shadows R3 | One at a time, in that order |
| `sprites.rs` | fish, crops, enemies | Split into `sprites/` modules first (systems thread) |
| `hub/mod.rs` | every hub page | Each thread changes only its own data function |
| `character.rs` | animation (owns) | Cast, swing and button poses go through animation |
| `ground.rs` and the block registry | world (owns), crops (H) | H asks world for the tilled soil block |
| `sound/playback.rs` | ambient (I), music (I), Options | I owns it |

## 6. Decisions

Settled 5 Dec (also in `VISION.md`): autumn spawn for every seed; rain in spring; no snow tint; villagers ambient; three
quality presets; version tag on every merge; tool tier does not change swing speed; no cap on double-drop chances;
Gilded as a crop family; another top-tier crop beside Gilded Maize (to propose).

Still open:

1. **D1, the gear loop gate** (`systems-mechanics.md` section 2). Needed before 3.9.
2. **Button hub tiers** (in #325). The thresholds need Nate's numbers.
3. **Music on by default, and the first loop** (`VISION.md`, `world-immersion.md` section 11).
4. **Stat roster sign-off** (`skill-stats.md`). Check the plan for what it asks Nate to approve before code starts.

## 7. Cost

Waves 1 and 2 use most of the agent time. The PC checks cost almost nothing. Each thread runs the standard steps from
`docs/WORKFLOW.md`: branch from fresh `main`, the tests in the plan, a capture preset for every visual change, a session
log in `memory/sessions/`, and a PR with auto-merge.
