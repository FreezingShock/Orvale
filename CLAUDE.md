# Orvale on Terrane: instructions for Claude

**Orvale** is the game. **Terrane** is the engine it runs on. Keep them apart (see "Engine vs game" below).
Repository: `FreezingShock/Orvale`. Local folder: `C:\dev\Terrane` on the PC (the laptop clone may live elsewhere).

## Before you change anything, read

1. This file.
2. `PITFALLS.md`: mistakes already made once. Do not repeat them.
3. Every file in `memory/decisions/` and the newest file in `memory/sessions/`.
4. The docs for the part you touch: `docs/engine/` for engine work, `docs/game/` for game work,
   `docs/engine/REFERENCE_DISSECTION.md` and `docs/game/BRAND_DIRECTIONS.md` for anything visual.
5. `docs/WORKFLOW.md` if you are a thread working in parallel with others.

When a decision changes, add a file to `memory/decisions/`, named `<YYYY-MM-DD>-<slug>.md`. At the end of a
working session, add a file to `memory/sessions/`, named `<YYYY-MM-DD>-<slug>.md`, saying what changed, what was
verified (and how), and what was not. `memory/DECISIONS.md` and `memory/SESSION_LOG.md` are frozen history:
read them, do not append to them. Appending made every thread's PR conflict with the others.

## Engine vs game

| | Terrane (engine) | Orvale (game) |
| --- | --- | --- |
| Code | `crates/terrane_core` (world, no deps), `crates/terrane_app` (window, renderer) | Today inside `terrane_app`; new game-only code goes in a future `crates/orvale` that depends on the engine |
| Docs | `docs/engine/` | `docs/game/`, `brand/` |
| Knows about | Blocks, chunks, meshes, LOD, saves, rendering | Landmarks as story, journal, HUD, menus, Orvale look, critters' behaviour |
| Rule | Never imports game code or game names | Uses the engine through its public API only |

Engine code stays generic: no Orvale names, UI text or story in `terrane_*` crates.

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
Never push to `main` directly, never force-push it. This overrides any general "commit to main" habit.
