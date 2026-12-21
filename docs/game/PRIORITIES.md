# Orvale: the order of work

Status: **Decided by Nate, 10 Dec 2026** (relayed by the coordinator in the project chat). This page is the order every
thread follows. `docs/game/ROADMAP.md` is an older ranking proposal; where the two disagree, this page wins.
Dated: Nate's later direction can be newer than this page. Ask the coordinator before you pick work from it.

## The order

1. **Refine, polish and personalise what exists.** Look, feel and content of the current game: UI text, menus, block art,
   tooltips, sounds, the village, the Hearthbook. This runs alongside step 2 only where it does not touch the render path.
2. **Stability first: the render and streaming gate (below).** Fix every LOD seam, see-through ground, unloading chunk and
   far-view glitch on the list in this page. Nothing in step 3 or 4 starts until the gate passes on Nate's PC.
3. **Entities and creatures.** Ambient critters as fine voxels (about 1/10 block), perf-budgeted, each behind a toggle.
4. **Underground.** Most likely one Deepdelve landmark, not dig-anywhere mining. Decision pending in draft PR #955.

## Rule: performance never drops when a feature is added

- Every PR that adds content or changes a hot path states its cost. Bench before and after on the PC with the same seed
  and view, and write down the core count and seed.
- A feature that costs frame time or load time ships behind a toggle, default off, until it is benched and Nate says yes.
- A change to the renderer or streaming is not done until a GPU run is reported (`GPU check: pass` or
  `GPU check: differs on <shot>`). A headless capture alone never closes it.
- The current numbers to beat are the ones in `docs/kb/rendering/lod-and-culling.md` and the PC run notes in project
  memory. If a number is missing, measuring it is the first task.

## The stable gate (step 2)

The gate is met when all of these hold on the PC (Windows, RTX 3060 Ti), on one build, with the same seed:

| Check | Pass rule | Script or source |
| --- | --- | --- |
| Fast flight | No frame with sky-colour holes in ground, no chunk-sized walls, no floating water sheet. Judged on the PNGs and by the chunk log. | `stream_fast_flight.input`, `stream_fly_up.input` |
| Teleport | Sea and ground are loaded before the 2 s shot. No frame shows a flat water sheet over missing ground. | `stream_teleport.input`, `ocean_teleport_flight.input` |
| Walk far | No dither ghosts after landing; no chunk unloads while it is still in a finer ring. | `stream_walk_far.input` |
| Seed switch | Reveal runs once per chunk. No replayed reveal. | `seed_switch_twice.input`, `seed_switch_reveal.input` |
| Leaves at distance | No coarse leaf cube hides ground behind it; holes at lod 1+ within the agreed limit. | `leaves_forest_edge.input` |
| Map feed | Worst map feed lag under 1 s on the stream log (`TERRANE_MAP_LOG`). Today it is about 2.1 s. | `TERRANE_MAP_LOG`, `stream_walk_far` |
| Frame time | p99 on the forest and far-view presets no worse than before the PR (within run-to-run noise, about 5%). | `bench`, `parbench`, `TERRANE_FRAME_LOG` |

Notes on the rules:

- The 1 s map feed limit and the 5% noise band are my proposal, not measured. Nate should confirm or change both before
  the gate is called met.
- "Zero holes" is judged by eye on captures and by the chunk log. There is no automatic hole counter yet. Building one
  (count sky-colour pixels under known ground in a fixed view) is a good first task for the stability thread.
- A gate run is one PC job at a time, through the PC thread, and never while Nate's game is open.

## Known render and streaming bugs, ranked

Ranked by how much they break the far-view experience Nate asked to keep. No GitHub issues are open on the repo (checked
10 Dec); this list comes from `docs/audits/AUDIT_RENDER_2026-12-08.md`, the streaming and leaf session logs, and
`docs/STABILITY_LEDGER.md`. Status is from those notes. Almost none of the fixes are seen on a GPU yet.

1. **Fast-flight holes, walls and grey chunk walls** (audit #11). Three causes in `worker.rs` and `lod.rs` were fixed
   (staged bounds, urgent order, housekeeping every pass). Model test passes; real-mesh-rate test on the PC is open.
   Repro: `stream_fast_flight.input`.
2. **Coarse leaves hide the ground behind them** (audit, 9 Dec). Fixed in `gen.rs` (`COARSE_LEAF_SHARE_DIV`). Not seen on a
   GPU. Repro: `leaves_forest_edge.input`, seed 7.
3. **Floating translucent teal sheets over forest** (audit #12). Fixed in `gen.rs` coarse columns. Remaining: the cell top
   rounds up to its cell size, up to 17 blocks at level 4. Not seen on a GPU; Nate's seed is unknown.
4. **Map feed lag, worst about 2.1 s, source not located** (`streaming-lod` notes, 8 Dec). Logging split is in (#587).
   A PC run of `stream_walk_far` with `TERRANE_MAP_LOG` is still open. This is the one with no known cause.
5. **Teleport sea sheet over missing ground** (audit #1). Fixed in `Pool::chunk_gate`. Still to check on the PC.
6. **Dither band after teleport** (streaming notes). Believed to be the normal LOD crossfade (`TERRANE_CROSSFADE=off` removes
   it). Not compared against a walked-in view. Open.
7. **Leaves: holes and see-through canopy at lod 1+, and the third leaf layer's GPU cost** (audit #6, #7; 2.12 ms to 4.26 ms
   p99 suspected, not proved). A/B with `TERRANE_INNER_DEPTH=2`. Open.
8. **Centre-screen vertical shading edge in leaf and plaza close-ups** (`rendering-perf` notes). Called "old seam". Not
   located. Open.
9. **Saved edits revert past the finest ring: a dug hole can go back** (`STABILITY_LEDGER` row 4). Stale: coarse chunks
   apply edits on their sample corners (`AUDIT_CHUNKS_2026-12-11.md` #10). A small hole vanishing at distance is LOD sampling.
10. **Creative menu drops to 9 to 17 fps** (9 Dec, PC). The menu probably redraws the world each frame. Not a seam, but it
    is the biggest frame-time cliff. Open.
11. **Plant stall of 0.8 to 1.6 s near crops** (`rendering-perf`). Needs a Mac span run. Open.
12. **Water and glass draw order by chunk key** (audit #4). Low risk while water is one sheet. Open.
13. **GPU timer causes p99 spikes** (10 Dec). Turned off by default in #868. Confirm on the PC.
14. **Mac launch: wgpu out of memory in the hosted smoke test** (9 Dec). No Mac launch check exists yet. Open.

## What "done" means for each step

- Step 1 is done per feature, when the feature is merged and Nate has looked at it.
- Step 2 is done when the gate table passes on one PC build and the list above has each item marked fixed with a GPU
  report, or parked with Nate's yes.
- Step 3 starts only after that. Each critter PR carries its bench numbers.
- Step 4 starts after Nate answers PR #955.

## Open for Nate

1. Confirm the 1 s map-feed limit and the 5% frame-time band.
2. Choose the seed for the gate runs (Nate's world is not known to the repo; `saves/last_world.txt` on the PC has it).
3. Say whether the gate needs a Mac run too, or whether the PC alone is enough for now.
