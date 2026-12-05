# Orvale on Terrane: instructions for Claude

**Orvale** is the game. **Terrane** is the engine it runs on. Keep them apart (see "Engine vs game" below).
Repository: `FreezingShock/Orvale`. Local folder: `C:\dev\Orvale` on the PC (it stays on `main`; work there in a
worktree, see `docs/WORKFLOW.md`). The MacBook Air clone is `/Users/natea/Projects/Orvale`.

## Before you change anything, read

1. This file.
2. `docs/INDEX.md`: the crate map and the area table. It names the docs and decisions for each area and says what
   to run before merge. Read only the rows that match your task. For how the code works (functions, data flow,
   perf toggles, tests), read `docs/kb/INDEX.md` and the one file for your subsystem.
3. `PITFALLS.md`: mistakes already made once. Read the section for your area and the **Repo and parallel threads**
   section. Do not repeat them.
4. `docs/WORKFLOW.md`: the steps, from branch to hand-back. Every thread follows it.
5. The decisions and sessions for your area, found by keyword, not by reading the folders:
   `tools/memory_index.sh decisions <keyword>` and `tools/memory_index.sh sessions <keyword>`. Read the files it lists.

When a decision changes, add a file to `memory/decisions/`, named `<YYYY-MM-DD>-<slug>.md`, with a `Status:` line. At the
end of a working session, add a file to `memory/sessions/`, named `<YYYY-MM-DD>-<slug>.md`, with the sections Made,
Verified (and how), Not verified and Next. Both go in the same PR as the change. `memory/DECISIONS.md` and
`memory/SESSION_LOG.md` are frozen history: read them, do not append to them. Appending made every thread's PR conflict
with the others.

## Engine vs game

| | Terrane (engine) | Orvale (game) |
| --- | --- | --- |
| Code | `crates/terrane_core` (world, no deps), `crates/terrane_app` (window, renderer, frame loop, capture), `crates/terrane_ui` (egui layer), `crates/terrane_props` (instanced props) | `crates/orvale` (game rules and data: village, palette, breaking, placement, Hearthbook data, settings, sound, game modes), `crates/orvale_game` (the game binary and its menus, HUD and character code), `crates/orvale_launcher` (the launcher) |
| Docs | `docs/engine/` | `docs/game/`, `brand/` |
| Knows about | Blocks, chunks, meshes, LOD, saves, rendering | Landmarks as story, journal, HUD, menus, Orvale look, critters' behaviour |
| Rule | Never imports game code or game names | Uses the engine through its public API only |

Engine code stays generic: no Orvale names, UI text or story in `terrane_*` crates.

**Known breaks of the rule.** `crates/terrane_core/tests/boundaries.rs` lists every engine file that still names the game
in `KNOWN_BREAKS`. The guard runs in `core-tests`. The list may only shrink: a new engine file that names the game fails
CI, and a listed file that stops naming it must come off the list. The count changes with every move, so read the list,
not a number in a doc. The move plan is `memory/decisions/2026-12-04-engine-game-split.md` (stages S0 to S5). Do not add
a break. Make the file generic instead, or put the code in the game crate.

## Fixed points (Nathan changes these, nobody else)

- Owner: Nathan. Lead with the answer, then reasoning. Be direct about what is weak.
- One language: Rust. No C++ interop. Graphics through wgpu, pinned to 24 until the app is confirmed running, then 30.
- `terrane_core` stays free of graphics and of dependencies, and keeps passing `cargo test`.
- No textures. Flat palette colors, grid-snapped shadows, fog into sky color.
- Blocks for terrain, fine voxels (about 1/10 block) for props and critters. Editing is block scale.
- Generation is deterministic from the seed and independent of chunk load order.
- Spawn in a landmark plaza at the origin. Terrain is endless. Other landmarks each exist once.
- Orvale's look is the "Orvale look" (formerly called Farcairn): sunset palette, blue-purple shade (never black),
  Marcellus and Spectral type, cairn mark.
- The @cezoram_ reference clips are for technique and mood. Do not copy that game's characters or
  assets, and never commit the frames (public repo).
- Say when something is unverified. Check crate versions before naming them.
- Both Windows and Mac must build. CI checks both.

## How changes land

Branch from a fresh `origin/main`, open the PR ready for review (not a draft), and turn on squash auto-merge in the same
step. Auto-merge lands it once `core-tests`, `app-windows` and `app-macos` pass. Never push to `main` directly, never
force-push it. Docs-only PRs skip the two app builds. Full steps, and the REST commands for cloud sessions, are in
`docs/WORKFLOW.md`. Before you call a PR merged or open, check it on GitHub.

## How to work with Nathan

Lead with the answer, then the reasoning. Make technical decisions yourself and list them briefly. Be direct about
what is weak and how to fix it. Give complete code, not fragments. Explain a graphics term the first time it appears.
Say plainly when something was not compiled or not seen running: green CI means it compiles, not that it looks right.
Check crate versions before naming them. Recommend threads when asked; start the ones he names.

Current priorities are not kept in this file. Ask the coordinator, or read the Next section of the newest session log
for your area.
