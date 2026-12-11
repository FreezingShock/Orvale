# Full audit plan (11 Dec 2026)

Status: proposed. Waits for Nate's approval before any execution thread starts.
Written from main `c634fc0` (after #1006). Planning thread: "Plan a full project audit".
Nothing here changes code. Numbers are from reading and grep on the Linux cloud box; no PC or Mac timing was taken.

## 1. Verdict

Worth doing, but as five scoped audits plus a baseline, not one sweep. A single thread that reads "everything" runs out of context and goes shallow.

- Cheap, certain wins: thread start cost (about 55 KB of always-read docs, see section 2) and repo clutter (349 session logs at the top level, 51 undocumented `TERRANE_*` toggles). These help every later thread too.
- Real frame and load gains are possible but unproven. Prior audits already measured the biggest items (leaves are 56% of quads, godrays cost about 8 to 9 ms, see section 4). They need a PC bench before anyone claims a gain.
- Not feasible here: any claim about GPU time, frame rate or real load time. The cloud box has 4 cores and wall-clock swings about 30%. Use callgrind instruction counts there, and PC runs for anything visual or timed.

## 2. Measured baseline (11 Dec, main `c634fc0`)

| Metric | Value | Where |
| --- | --- | --- |
| Rust source, all crates | 153,052 lines | `crates/` |
| Largest files | `terrane_app/src/hud/mod.rs` 3,369; `orvale_game/src/menu/book.rs` 3,052; `terrane_app/src/app/character.rs` 2,690; `terrane_app/src/worker.rs` 2,599; `orvale_core/src/glyphs.rs` 2,282; `orvale_launcher/src/main.rs` 2,226 | `wc -l` |
| On-disk size | `crates/` 11 MB, `docs/` 2.2 MB, `memory/` 3.4 MB, `brand/` 2.9 MB | `du -sh` |
| Always-read start files | `CLAUDE.md` 3.9 KB + `docs/INDEX.md` 7.2 KB + `PITFALLS.md` 35.8 KB (168 lines) + `docs/WORKFLOW.md` 7.8 KB, about 55 KB in total | `wc -c` |
| PITFALLS appendix | 80 of its 168 lines sit under "Added by retrospective" | `PITFALLS.md` line 87 on |
| Session logs | 349 at the top of `memory/sessions/`, 267 in `archive/` | `ls` |
| Decisions | 33 files, 36 KB | `memory/decisions/` |
| Audit pages | 19 in `docs/audits/` | `ls` |
| `TERRANE_*` names | 91 in code, 41 listed in `docs/REFERENCE.md`, 51 not listed | grep |
| Drift check | 1 problem: a second tooltip painter in `orvale_game/src/menu/book.rs` (the duplicate baseline line from 9 Dec is still there) | `sh tools/check_drift.sh` |
| Open PRs | 9 (see section 6) | GitHub REST |

Note on start cost: project memory from 8 Dec recorded about 25 KB for the same four files. Today's total is about double that. Confirm the figure before using it in the scoreboard.

## 3. Rules for every phase

1. **Findings pass first, read-only.** Output is `docs/audits/AUDIT_<PHASE>_2026-12-11.md`. Each finding has `file:line` evidence, a tag (Keep, Fix or Defer), an effort (S, M or L) and a risk. Rank them.
2. **Read the prior audit before you read the code.** The 19 pages in `docs/audits/` already cover render, load, GPU cost, memory and map. Each phase lists the pages to read. Do not re-measure what they measured unless the code changed since.
3. **Write pass: one lane, small PRs.** Target under 400 changed lines per PR. A cleanup PR changes no behaviour. Any behaviour change gets its own PR.
4. **Perf changes sit behind a `TERRANE_*` toggle.** The default stays off until a PC bench says on. Each new toggle goes into `docs/REFERENCE.md` in the same PR.
5. **Check lanes and open PRs before any write.** Read `docs/workflow/lanes.md`. Then run `gh api 'repos/FreezingShock/Orvale/pulls?state=open&per_page=100'` and check whether another PR touches your files. If one does, wait, or ask the coordinator. Never edit a file another thread owns (see the lane lesson, 9 Dec).
6. **Benches.** PC jobs go through the thread "Run pending GPU checks on the PC": one job at a time, and only while Nate's game is closed. Write down the core count, seed and machine with every number. On the cloud box, compare callgrind Ir counts, not wall clock.
7. **Mac.** No heavy builds or launches on Nate's Mac while he is playing.
8. **Stability first.** Nate's order (10 Dec): fix LOD seams, see-through ground and chunk unloading before entities, creatures or underground. Perf must never drop when a feature is added.
9. **Fixed points stay.** `terrane_core` has no dependencies and no graphics. Block art is code-generated, not texture files. Worldgen stays deterministic from the seed. The look is called the Orvale look.
10. **Nothing gets deleted from `memory/` in this audit.** Only Phase 5 moves files, and only after Nate says yes (decision D1).
11. **Retro after each merge** (`docs/workflow/retro.md`, `tools/lesson.sh`).

## 4. Phases

Run in this order: 0, then 5a (the start-cost fix, because every later thread reads the start files), then 1, 2, 3 and 4, then 5b.

### Phase 0: Baseline (docs only, one PR)

- Record the numbers in section 2 as the before-state, plus: `cargo test --release -p terrane_core` time and result, `cargo check` warning count per crate (Linux, after `tools/setup_linux.sh`), `sh tools/check_drift.sh --strict`.
- Save as `docs/audits/BASELINE_2026-12-11.md`. Every later phase compares against it.
- Lane: Tooling, CI, docs. Effort S.

### Phase 5a: Start cost (docs, one PR, early)

- Split `PITFALLS.md`. Keep an always-read core (the Code and Repo sections, about 45 lines). Move the "Added by retrospective" lessons into the area pitfall files that `docs/INDEX.md` names (`docs/pitfalls/*.md`). Add a pointer line for each moved lesson.
- Target: the four start files under 15 KB in total.
- Check that `tools/memory_index.sh` and `docs/workflow/retro.md` still work after the split.
- Lane: Tooling, CI, docs. The file is shared: `PITFALLS.md` is owned by the docs lane, so one thread edits it at a time. Effort M.

### Phase 1: Chunks, streaming and loading (priority 1)

- Lane: Chunks, LOD, saves. Files: `crates/terrane_app/src/worker.rs`, `pool.rs`, `mesher.rs`; `crates/terrane_core/src/world.rs`, `chunk.rs`, `lod.rs`, `region.rs`, `edit.rs`, `mesh.rs`, `gencache.rs`.
- Read first: `docs/audits/AUDIT_LOAD_2026-12-09.md` (includes its rejected list), `AUDIT_RENDER_2026-12-08.md` (streaming section), `AUDIT_MEMORY_2026-12-09.md`, `docs/kb/engine/world-and-chunks.md`, `docs/kb/rendering/lod-and-culling.md`.
- Questions to answer with file:line evidence:
  - Unloading: does a dropped chunk free its mesh, its GPU buffers and its generated columns? Where is it still held?
  - Seams and see-through ground: which code path produces them now? (Nate's priority.)
  - Known cost, unverified since 7 Dec: `seabed::water_depths` regenerates columns for each water chunk (about 5.6G Ir). `mesh_padded_opts` self cost (about 6.7G Ir). `mesh_seams` was fixed on 7 Dec (#541); check nothing regressed.
  - Worker message sizes and the 48-message receive loop.
- Likely write candidates: stop regenerating columns already in hand; unload order; each behind a toggle.
- Gate: `cargo test --release -p terrane_core`; Ir counts before and after on the cloud box; then PC `parbench` and the stream scripts in `docs/workflow/input-scripts/` (`stream_fly_up`, `stream_teleport`, `stream_walk_far`, `seed_switch_twice`) with `TERRANE_CHUNK_LOG` and `TERRANE_STREAM_LOG=1`.
- Effort M to L.

### Phase 2: Renderer and GPU cost

- Lane: Engine rendering. Files: `crates/terrane_app/src/render/`, `shader.wgsl`, `water.wgsl`, `atmosphere.wgsl`, `actor.wgsl`, `glass.rs`; `crates/terrane_props`; `crates/terrane_ui`. Shared: `app/mod.rs`, `render/mod.rs`.
- Read first: `docs/audits/AUDIT_GPU_COST_2026-12-09.md` (pass order), `AUDIT_RENDER_2026-12-08.md`, `docs/kb/rendering/pipeline.md`.
- Known numbers (from project memory; re-check): leaves 56% of quads (5 Dec PC audit); godrays 8 to 9 ms and clouds about 3 ms on PC (10 Dec). A sky thread is working on godrays now, so do not edit sky files in this phase without asking the coordinator.
- Questions:
  - Pass order in `render/draw.rs`: any pass that draws nothing, or draws twice?
  - Leaf quad count and whether the inner layer can be dropped at distance (the leaf work is covered by `docs/game/FOLIAGE.md` and `docs/game/TREES.md`).
  - Shadow pass cost and whether it runs when the sun is down.
  - Fine-voxel prop draw count (`terrane_props`).
- Constraints: wgpu stays on the pin in `Cargo.toml` (30 as of #785). Check the crate version before you name it. Render changes are GPU-only: a headless capture cannot show a GPU bug, so each change needs a PC run.
- Gate: capture presets for look (check the PNGs), PC bench per change, Mac build must pass.
- Effort M to L.

### Phase 3: Core and worldgen

- Lane: Worldgen and terrain. Files: `crates/terrane_core/src/gen.rs`, `terrain.rs` (1,481 lines), `tree.rs`, `foliage.rs`, `plan.rs`, `salt.rs`, `seabed.rs`, `gencache.rs`; `crates/orvale_core/src/village.rs`, `sea_props.rs`, `ground.rs`.
- Read first: `docs/audits/AUDIT_2026-12-09.md` (duplicated chamfer and bevel helpers, Linux compiler warnings), `docs/kb/engine/worldgen.md`, `docs/kb/engine/determinism-and-gencache.md`.
- Questions: duplicated helpers that can merge (chamfer and bevel); the Linux warnings from Phase 0; any function that generates data already in a cache.
- Constraint: any refactor PR shows identical digests for seeds 7, 2026 and 1 (`cargo test --release -p terrane_core`, digests per `docs/kb/engine/determinism-and-gencache.md`). A PR that changes the world needs Nate's sign-off.
- Open PRs #975 (remove islands from generation) and #993 (spawn off sea islets) touch this lane. Start the write pass only after they land, or ask the coordinator.
- Effort S to M.

### Phase 4: UI, HUD and menus

- Lane: Menus, Hearthbook, HUD. Files: `crates/terrane_app/src/hud/` (`mod.rs` 3,369 lines, `pack.rs` 1,405), `crates/orvale_game/src/menu/book.rs` (3,052) and `book/viewer.rs` (1,312), `crates/orvale_core/src/hub/`, `buttons/`, `glyphs.rs`, `sprites.rs`.
- Read first: `docs/kb/PATTERNS.md` (the existing tooltip, plate and icon helpers), `docs/kb/app/menus-and-glass.md`, `docs/kb/app/hud-pack-readout.md`, `docs/kb/app/hearthbook.md`.
- Questions:
  - The drift problem: the second tooltip painter in `book.rs` should use the shared one from `PATTERNS.md`.
  - Repeated painters or layout code across the HUD and Hearthbook.
  - Per-frame allocation in HUD code (grep for `Vec::new`, `format!` and `String` in per-frame paths first).
  - Open perf item: menu open dropped the PC to 9 to 17 fps on 9 Dec (creative menu). Not measured since. Verify on PC before any fix.
- Collisions now: #1007 (block info panel, HUD), #977 (UI scale 50 to 200%, menus and HUD), #916 (block menus), #602 (grip options). Start the findings pass now (read-only). Start the write pass only when those merge, or the coordinator clears the lane.
- Gate: menu presets, `cargo test --release -p terrane_app`, the PC menu fps check.
- Effort M to L. Splitting `hud/mod.rs` or `book.rs` is a large PR and goes last.

### Phase 5b: Docs, memory and workflow (rest)

- `memory/sessions/`: 349 logs sit at the top level, though `docs/INDEX.md` says logs older than two days go to `archive/` (267 already do). Proposed: move the older ones with `git mv`, after Nate says yes (D1). Frozen files (`memory/archive/*`) stay as they are.
- `memory/decisions/`: check every file has a `Status:` line (the drift check covers this).
- `TERRANE_*` toggles: 51 names in code are missing from `docs/REFERENCE.md`. List each, mark it live or dead, add the live ones. Toggles that are on by default and have no reason to be on: list them for Nate.
- `docs/audits/`: add a short index page that lists each audit with its date and "superseded by" where that is true. Do not delete audit pages.
- `docs/workflow/drift-baseline.txt`: remove the duplicated line.
- `docs/plans/` still writes `orvale/src/...` paths (the lanes doc says so). Add a line saying the path moved, or fix the paths.
- Effort S for each item. The session-log move is one PR.

### Phase 6: Close-out

- After Phases 1 to 5, write `docs/audits/AUDIT_FULL_2026-12-11-close.md`: before and after against the Phase 0 baseline, the PRs merged, and what was measured on PC versus only read.
- Post one retro per phase (`docs/workflow/retro.md`), and one scoreboard line (`docs/workflow/scoreboard.md`).

## 5. Decisions for Nate (ask once, with a recommendation each)

- **D1. Move session logs to `archive/`?** Recommend yes. It is what `docs/INDEX.md` already says.
- **D2. Split `PITFALLS.md` into an always-read core and area files?** Recommend yes. It cuts every thread's start cost, and the rule set stays the same.
- **D3. Chunks first, renderer second?** Recommend yes. This matches the stability order from 10 Dec.
- **D4. New perf toggles default off until a PC bench passes?** Recommend yes. It is already the rule in `CLAUDE.md`.

## 6. Collision map (open PRs, 11 Dec)

| PR | Title | Lane | Phase that waits |
| --- | --- | --- | --- |
| #1007 | Block info panel at the top middle | HUD | 4 (write pass) |
| #1002 | Show worn equipment on the dwarf | Player and character | none (not in this plan) |
| #993 (draft) | Move spawn off sea islets | Worldgen, village | 3 |
| #977 (draft) | Widen menu and HUD size to 50 to 200% | Menus, HUD | 4 |
| #975 (draft) | Mainland window: remove islands from generation | Worldgen | 3 |
| #952 | Launcher: report the real reason when the pull fails | Launcher | none |
| #916 (draft) | Block menus: chest and furnace panel | Menus | 4 |
| #821 | Tidy top-level folders | Tooling, docs | 5a and 5b (coordinate) |
| #602 (draft) | First-person hand grip: 3 options | Player, held items | none |

## 7. Risks

- Audit numbers from the cloud box are instruction counts, not frame times. Do not quote them as fps.
- Splitting a 3,000-line file while another thread edits it causes merge conflicts. Split only in a free lane.
- Worldgen cleanups can change the world silently. The digest check is the guard; do not skip it.
- Haiku-written findings are a first pass. The execution thread (Opus 5.5 high) verifies each finding against the code before a PR.
- Some numbers in this plan come from project memory and are marked "re-check". Verify before you use them.

## 8. Thread plan

- Lead execution thread: Opus 5.5 high, follows this file, runs Phases 0, 5a, 1 to 4 and 5b in order, and starts one write thread per lane where a lane is free.
- Phase findings can run in parallel across lanes (they only read). Write passes never run in parallel inside one lane.
- PC jobs: all through the GPU queue thread, one at a time.
