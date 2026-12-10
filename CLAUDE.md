# Orvale on Terrane: instructions for Claude

**Orvale** is the game. **Terrane** is the engine it runs on. Keep them apart: engine code (`crates/terrane_*`) never
names the game. Do not add a file to `KNOWN_BREAKS`; make it generic or move the code to the game crate. Table of crates and docs: `docs/engine/BOUNDARY.md`. The guard is `crates/terrane_core/tests/boundaries.rs`.
Repository: `FreezingShock/Orvale`. PC checkout `C:\dev\Orvale` stays on `main`; work in a worktree (`docs/WORKFLOW.md`).

## Before you change anything, read

1. This file, then `docs/INDEX.md` (read only your area's row), `PITFALLS.md`, and `docs/WORKFLOW.md`.
2. Decisions and sessions by keyword, never by folder: `tools/memory_index.sh decisions <keyword>` and
   `tools/memory_index.sh sessions <keyword>`. Read the two or three files they list.
3. Code: `docs/kb/MODULE_MAP.md` first, grep before read (`docs/workflow/read-cheaply.md`).

When a decision changes, add `memory/decisions/<YYYY-MM-DD>-<slug>.md` with a `Status:` line. At the end of a working
session, add `memory/sessions/<YYYY-MM-DD>-<slug>.md` with the sections Made, Verified (and how), Not verified and Next.
Both go in the same PR as the change. `memory/archive/DECISIONS.md` and `memory/archive/SESSION_LOG.md` are frozen:
read them, never append. Older session logs are in `memory/sessions/archive/`.

## Fixed points (Nathan changes these, nobody else)

- Owner: Nathan. Lead with the answer, then reasoning. Be direct about what is weak.
- One language: Rust. No C++ interop. Graphics through wgpu, pinned to 30 (the app runs on it since #785; egui 0.38 needs egui-wgpu 0.36 or newer).
- `terrane_core` stays free of graphics and of dependencies, and keeps passing `cargo test`.
- No image textures. Block faces are pixel art made in code from the world position (`docs/game/BLOCK_ART.md`, Nathan,
  7 Dec 2026). Flat palette colors, grid-snapped shadows, fog into sky color.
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
what is weak. Give complete code. Say plainly when something was not compiled or not seen running: green CI means it
compiles, not that it looks right. Check crate versions before naming them.

Order of work (Nate, 10 Dec): refine and polish what exists; then the stable render and streaming gate; then entities
and creatures; then underground. Full order, the gate and the bug list: `docs/game/PRIORITIES.md`. Performance never drops
when a feature is added: bench before and after, and put perf work behind toggles. Day-to-day tasks: ask the coordinator,
or read the Next section of the newest session log for your area.
