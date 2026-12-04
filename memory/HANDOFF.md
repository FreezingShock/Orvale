# Handoff

Everything a new session needs is in this repo. Nothing important lives only in an old chat.

## Where things stand

State as of the checkout at `7a5296f` (Hearthbook layout, #161), 4 Dec 2026. The newest files in `memory/sessions/` and
`memory/decisions/` hold the detail; this page is the summary.

- **Main has moved past this checkout.** On GitHub, `origin/main` is at `bf47ca0`: #163 (capture hold for the settle gate,
  merged 01:46 UTC) and #166 (dwarf's hand in first person, merged 01:48 UTC) are on it. They are not in this checkout, and
  this page does not check them. Run `git log origin/main -1` before relying on anything here.
- **Works** (headless captures on Linux, or on the PC where a doc says so): an endless world from a seed; the spawn village
  in the plaza; seven landmarks in two rings; eleven biomes; trees (seven species) and ground plants; water with a sea
  floor and underwater light shafts; breaking and placing blocks; three game modes (Survival, Creative, Adventure); chat
  with `/tp` and `/gamemode`; the title screen, pause menu, Options with rebindable keys, the G mode picker, the Hearthbook
  (M), toasts and the chat box; saves; the launcher.
- **Seen on the PC** (per session logs): the app runs there, with PC captures of the #150 lighting and the underwater
  shafts, and frame logs of the plant presets after #155. Everything else is marked "not seen on the PC GPU" in its doc.
- **Open PRs, not shipped:** #95 stat and gear loop design doc (draft); #118 inventory, hotbar, craft and drops (draft);
  #120 gear models and icons; #138 launcher memory sized from the machine; #140 sky, day-night cycle and seasons.
- **Known risks:** the LOD crossfade (#142) broke the plaza views on the PC only, and was reverted in #145. Headless captures
  can miss problems like that, so render changes need a PC capture run after merge.

## How a working session goes

`docs/WORKFLOW.md` has the full steps. In short:

1. Read `CLAUDE.md`, `PITFALLS.md`, every file in `memory/decisions/`, the newest file in `memory/sessions/`, and the docs
   for the part you touch.
2. Branch from a fresh `origin/main`. On the PC, work in a worktree (`C:\dev\orvale-<slug>`); `C:\dev\Orvale` stays on `main`.
3. Test: `cargo test --release -p terrane_core`, plus `-p orvale` and `-p terrane_app` where the change needs them. Build
   `terrane_app`. Where there is a screen, run the capture presets (`docs/REFERENCE.md`) and look at the PNGs. Say what was
   not seen running.
4. Open the PR ready for review, not as a draft, and turn on squash auto-merge in the same step. Required checks:
   `core-tests`, `app-windows`, `app-macos`.
5. The session file in `memory/sessions/` and any decision file in `memory/decisions/` go in the same PR.
6. After merge, the PC runs `update_and_run.bat` (a Mac runs `update_and_run.sh`), and Nathan says what he saw. Build
   errors are in `build_log.txt`.

## Where the numbers are

| What | Where |
| --- | --- |
| Default view distance (6 chunks) and detail levels (5) | `Settings::default` in `crates/orvale/src/settings.rs`. Ranges: view 2 to 12, levels 3 to 6 |
| Shadow map size, reach, sun direction | `crates/terrane_app/src/render/shadow.rs` (`SHADOW_SIZE`, `SHADOW_REACH`, `SUN`) |
| Shadow grid, sky, fog, lantern light | Top of `crates/terrane_app/src/shader.wgsl` (`SHADOW_GRID`, `ZENITH`, `HORIZON`, `FOG_DENSITY`, `LAMP_REACH`) |
| Land shape | `base_height` in `crates/terrane_core/src/terrain.rs` |
| Biome rules and tree density | `column_with` in the same file |
| Landmark list, ring distances | `crates/terrane_core/src/plan.rs` (`UNIQUE`; rings at about 600 and 1,300 blocks) |
| Landmark shapes | `landmark_block` in `crates/terrane_core/src/gen.rs` |
| Block colours | `crates/terrane_core/src/block.rs` |
| Tree species, choice, reach | `crates/terrane_core/src/tree.rs` (`choose`, `MAX_REACH` 6, `MAX_HEIGHT` 18) |
| Ground plants | `crates/orvale/src/placement.rs` (rules per biome) and `sprites.rs` (templates) |
| Breaking times, crack stages | `crates/orvale/src/breaking.rs` |
| Game modes | `crates/orvale/src/mode.rs` |
| Default keys | `DEFAULT_KEYS` in `crates/orvale/src/settings.rs` |
| Build palette (1 cobble, 2 glass) | `crates/orvale/src/palette.rs` |
| Environment variables, capture presets, bench tools | `docs/REFERENCE.md` |

## Fallback copy (do not use blindly)

`backups/app_v1/` holds `main.rs` and `shader.wgsl` from before the `terrane_app` module split (3 Dec). Copying them over
the current files would not match the modules now in `crates/terrane_app/src/`. Check that a build passes before
relying on any backup.

## Online artifacts (in Nathan's Claude account; not re-checked in this pass)

- Orvale look UI mockups: title, HUD, map and journal, settings. https://claude.ai/artifact/R8GCnFbw9AtmAX51skpFPs.
  Copies in `brand/ui-mockups/`, summary in `docs/game/GAME.md`.
- Voxel Style Lab: browser study of the full look, including water, clouds and rain not yet in the engine. Source copy in
  `reference/style-lab/`.
- Voxel Engine Blueprint: the long-form design doc. Short form in `docs/engine/ENGINE_NOTES.md`.
- Voxel game brand directions: the three boards. Copies in `brand/`.
- Still missing from the reference pack (as of 30 Nov, not re-checked): the clips "Download (8)" and "Download (9)",
  including the water wheel.
