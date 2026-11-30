# Orvale

A world awaits...

Orvale is Nathan's voxel project: **Terrane**, a custom voxel engine in Rust, and the game on top of it,
which takes the **Orvale look** visual direction. You spawn in a landmark plaza; terrain is endless in every
direction, with other one-of-a-kind landmarks placed around it.

Names: Orvale is the repository and project. Terrane is the engine (and the crate prefix). The Orvale look is the visual direction (formerly Farcairn). See `memory/DECISIONS.md`.

[![CI](https://github.com/FreezingShock/Orvale/actions/workflows/ci.yml/badge.svg)](https://github.com/FreezingShock/Orvale/actions/workflows/ci.yml)

## Run it

    cargo run --release -p orvale_launcher        # the launcher: version, settings, Play
    cargo run --release -p terrane_app            # the game directly, seed 7
    cargo run --release -p terrane_app -- 2026    # any other seed
    cargo test --release -p terrane_core          # world core tests
    cargo run --release -p terrane_core --bin worldmap -- 7 maps    # stats and a top-down map

On Windows, double-click `Orvale.vbs`: it pulls `main`, builds, and opens the launcher with no console window.
Its errors go to `build_log.txt`. `run.bat` still starts the game straight away with a console.
On a Mac, double-click `Orvale.command` (or `update_and_run.command` to keep the messages on screen). Both run
`update_and_run.sh`: they pull `main`, build, and open the launcher. Rust and the Xcode command line tools must be installed.

Controls: click to capture the mouse, WASD to fly, Space up, C down, Shift fast, left click to dig,
Esc opens the pause menu (Esc again closes it: Resume, Settings, Change seed, Save and quit). F6 starts a new world with a random seed; F7 opens the seed prompt (a number, some words, or empty for random). Each seed keeps its own saves. Edits save to `saves/seed_<n>/` when you close the window or change seed.

## Layout

| Folder | What is in it |
| --- | --- |
| `crates/terrane_core` | World generation, chunk storage, meshing, level of detail, cache, saves. No dependencies. Tested. |
| `crates/terrane_app` | Window and renderer (wgpu 24, winit 0.30). |
| `crates/orvale` | Shared Orvale pieces: version, settings file, theme tokens, bundled fonts. No graphics code. |
| `crates/orvale_launcher` | The launcher window (eframe, glow): version, settings, Play. |
| `docs/` | Engine notes, reference dissection, brand directions, GitHub and CI setup. |
| `memory/` | Decisions, session log, handoff and project instructions, so a new Claude session can pick up where the last one stopped. |
| `reference/` | Palettes and the browser style lab. The @cezoram_ frames and contact sheets are kept locally only (see below). |
| `brand/` | The three brand boards and `ui-mockups/`, the Orvale look UI first pass (title, HUD, map and journal, settings). |
| `maps/` | Generated world maps. |
| `backups/app_v1/` | The first renderer, kept as a fallback. |
| `.github/` | CI workflow and Dependabot for actions. |
| `CLAUDE.md` | Standing instructions for Claude when working in this folder. |

## Reference frames are not in this repo

The 250 reference frames come from another creator's clips. They are for technique and mood only and
are not redistributed here. On Nathan's machines they live at `reference/frames.zip` (extract in place
to get `reference/frames/`) and `reference/contact_sheets/`, both ignored by git.

## How changes land

Work on a branch, open a pull request, and let auto-merge squash it into `main` once CI passes.
Required checks: `core-tests`, `app-windows`, `app-macos`. Details in `docs/GITHUB_SETUP.md`.
