# Orvale on Terrane: instructions for Claude

**Orvale** is the game. **Terrane** is the engine it runs on. Keep them apart (see "Engine vs game" below).
Repository: `FreezingShock/Orvale`. Local folder: `C:\dev\Orvale` on the PC (it stays on `main`; work there in a
worktree, see `docs/WORKFLOW.md`). The MacBook Air clone is `/Users/natea/Projects/Orvale`.

## Before you change anything, read

1. This file.
2. `PITFALLS.md`: mistakes already made once. Do not repeat them.
3. Every file in `memory/decisions/` and the newest file in `memory/sessions/`.
4. The docs for the part you touch: `docs/engine/` for engine work, `docs/game/` for game work,
   `docs/engine/REFERENCE_DISSECTION.md` and `docs/game/BRAND_DIRECTIONS.md` for anything visual.
5. `docs/WORKFLOW.md` if you are a thread working in parallel with others.
6. `docs/REFERENCE.md` for environment variables, capture presets and bench tools.

When a decision changes, add a file to `memory/decisions/`, named `<YYYY-MM-DD>-<slug>.md`. At the end of a
working session, add a file to `memory/sessions/`, named `<YYYY-MM-DD>-<slug>.md`, saying what changed, what was
verified (and how), and what was not. `memory/DECISIONS.md` and `memory/SESSION_LOG.md` are frozen history:
read them, do not append to them. Appending made every thread's PR conflict with the others.

## Engine vs game

| | Terrane (engine) | Orvale (game) |
| --- | --- | --- |
| Code | `crates/terrane_core` (world, no deps), `crates/terrane_app` (window, renderer, menus, capture), `crates/terrane_ui` (egui layer), `crates/terrane_props` (instanced props) | `crates/orvale` (game code: version, settings, Orvale look tokens, build palette, Hearthbook data and sprites, plant placement, breaking, game modes; depends on `terrane_core`). Its menus are drawn in `terrane_app` for now. `crates/orvale_launcher` is the launcher |
| Docs | `docs/engine/` | `docs/game/`, `brand/` |
| Knows about | Blocks, chunks, meshes, LOD, saves, rendering | Landmarks as story, journal, HUD, menus, Orvale look, critters' behaviour |
| Rule | Never imports game code or game names | Uses the engine through its public API only |

Engine code stays generic: no Orvale names, UI text or story in `terrane_*` crates.

**Known breaks of the rule (4 Dec 2026, not fixed yet).** `terrane_app` depends on `orvale` (67 uses in 25 files),
and `terrane_core/src/village.rs` holds Orvale's village content. Both are meant to move. Do not add new ones;
`PITFALLS.md` lists them with the move still to do.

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

Branch, PR, auto-merge (squash) into `main` once `core-tests`, `app-windows` and `app-macos` pass.
Open the PR ready for review, not as a draft, and turn on auto-merge in the same step (see `docs/WORKFLOW.md`).
Never push to `main` directly, never force-push it. This overrides any general "commit to main" habit.

## How to work with Nathan

Lead with the answer, then the reasoning. Make technical decisions yourself and list them briefly. Be direct about
what is weak and how to fix it. Give complete code, not fragments. Explain a graphics term the first time it appears.
Say plainly when something was not compiled or not seen running: green CI means it compiles, not that it looks right.
Check crate versions before naming them. Recommend threads when asked; start the ones he names.

Current priorities are not written here. The "Next" list in the newest file in `memory/sessions/` is the working list.
