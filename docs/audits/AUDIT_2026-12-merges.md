# Audit after the 4 Dec 2026 merges

Status: **Audit.** Read from `origin/main` at `7022992` (PR #289), 25 commits after `c9f59b6` (PR #259, the base of the
December audit in `docs/audits/AUDIT_2026-12.md`). Nothing here was played or seen on a GPU: this container has no Vulkan driver
installed, so no capture ran. Each claim says whether it was run, read from code, or measured.

Requested by Nathan through the project coordinator: find what today's merges broke or left behind. Look for dead code,
duplicated logic, bad interactions between systems, engine and game boundary leaks, and panics and unwraps. Fix the
real issues in small PRs, one area each, without touching files an open PR is editing.

## 1. Answer first

- **Main is green where I could run it.** `terrane_core` and `orvale` tests pass on Linux (exit 0). Nothing was run on
  Windows or macOS, and the app crates were only compiled, not tested, in this container. The two merges that broke main (#283, #286) were fixed by #288, and the tree compiles.
- **No finding would break saves or play today.** I read the save path, the coarse-edit path, the worker pool, the
  break rules and the drop merge, and found no double-count, panic on damaged input or lost-save path. Details in
  section 4 ("checked and fine").
- **The most useful fix I could make in one PR is tests.** The saved-edit path that #283 added (`RegionStore::load_edits_in`)
  had no tests. This PR adds five (`crates/terrane_core/tests/region_edits_in.rs`). They pass, so there is no bug to fix
  there, only behaviour to lock in.
- **Two real costs are left, and both need a decision or a PC check before a change.** A per-frame cost in the chunk
  draw order (render, Finding 2) and a scan that grows with the number of edits (Finding 1). Both are in section 3.

## 2. What was run

| Check | Command | Result |
| --- | --- | --- |
| Core and orvale tests, on `origin/main` | `cargo test --release -p terrane_core -p orvale` | Pass (exit 0). Every test binary passes; the largest has 255 tests and 1 ignored |
| Boundary guard | `cargo test --release -p terrane_core --test boundaries` | 2 passed |
| New region tests | `cargo test --release -p terrane_core --test region_edits_in` | 5 passed |
| Clippy, core and orvale, all targets | `cargo clippy --release -p terrane_core -p orvale --all-targets` | 0 errors; 21 warning sites: 2 in `terrane_core` (`anim.rs`), 19 in `orvale` (style, section 3 item 7) |
| Formatting | `cargo fmt --all -- --check` | Clean after this PR |
| Game and launcher compile | `cargo check --release -p orvale_game -p orvale_launcher --locked` | Compiles with 0 warnings, so no dead-code warnings in the app crates (ALSA dev headers installed first) |
| Diff scan of today's added lines | `git diff c9f59b6 origin/main -- crates` | Read: unwraps, `allow` attributes, engine names, silent error drops |

## 3. Findings, ranked

Severity: **Medium** = a cost on a path players hit, or a path that grows with play time. **Low** = no effect on play
today, or a maintenance risk. No High findings.

1. **Medium. The coarse-edit overlay scans every in-memory edit on each coarse chunk load.** `live_edits_in`
   (`crates/terrane_core/src/world.rs`, from #283) filters the whole `edits` map for each coarse chunk built, both in
   `apply_coarse_edits` and in `Shared::chunk`. The cost grows with the number of edited chunks, which grows with play
   time, and it is on the load path. #283 measured 512 coarse chunks with a saved edit set (0.59 to 0.63 s with, 0.58 to
   0.61 s without) and did not measure many in-memory edits. *Read from code, not measured.* Fix: index the in-memory
   edits by finest region, so a coarse box looks up only its regions. `world.rs` is in draft PR #76, so this waits for
   #76 to merge or close.

2. **Medium (render). The chunk draw order is rewritten every frame, even when sorting is off.** `Pool::write_order`
   (`crates/terrane_app/src/pool.rs`) runs each frame from `render/draw.rs:85`. Since #289 sorting is off by default. It
   still allocates a distance array of `pages × 2 × 4096` floats, a rank vector per page and kind, and writes the
   identity order to the GPU for every page every frame (about 32 KB a page). *Read from code, not measured.* Fix: when
   sorting is off, write the identity order once when a page is made and skip the per-frame work. Not done here: it is a
   render change, and this container cannot run a GPU capture. It needs the PC check before it ships. `pool.rs` is not in
   an open PR.

3. **Low (test gap, now closed in this PR). The saved coarse-edit path had no tests.** `RegionStore::load_edits_in` and the
   saved half of `apply_coarse_edits` had no test; the three `coarse_tests` in `world.rs` cover in-memory edits only.
   This PR adds `tests/region_edits_in.rs` (negative coordinates, region edges, the exclusive upper bound, all three axes,
   empty and backwards boxes, cleared chunks, reopen after flush). All pass, so the code was right. Coverage of the
   overlay itself with saved edits is still missing: a follow-up should add it to `coarse_tests` once #76 merges.

4. **Low (latent). The coarse fallback in `Shared::chunk` relies on `prepare` having loaded the batch.** A coarse chunk
   built on a mesh thread takes only the edits in its view. The view holds the batch's positions, not the finest positions
   inside a coarse box, so it can miss saved edits. Meshing cannot reach this today: `World::prepare` puts every batch
   position in memory first, so the fallback is not taken. Nothing enforces that. Fix: a `debug_assert!` in the fallback
   that the position is a view miss on purpose, or a test that meshes a batch with saved coarse edits. The #283 session
   log names this seam question as not measured.

5. **Low. The region cache never evicts.** `RegionStore::regions` keeps every region file it has read for the rest of the
   session. Coarse chunks now read regions across the whole view, so the set grows as the player explores. Saved files are
   small, so this is a memory question, not a speed one. Measure before changing.

6. **Low. The worker pool keeps every thread it ever started.** `par.rs` (`POOL`) grows to the largest count any call asked
   for and never shrinks. Lowering the worker-threads setting (#268) leaves the extra threads idle. The lifetime erasure
   in `par_map` is a `transmute` where an explicit pointer cast would show the intent. Both are sound as written: each item
   runs under `catch_unwind`, and the caller waits for every worker before the closure's frame ends. `par.rs` is in open
   PR #290, so this waits for #290.

7. **Low (style). Clippy warnings.** `orvale/src/gameplay/tip.rs:76` (items after a test module, from #251 or #262), `hub/mod.rs:832`
   (needless borrow), `placement.rs:440` (eight arguments), `sprites.rs` (seven `is_multiple_of` rewrites) and `theme.rs`
   (nine constant assertions), plus two in `terrane_core/src/anim.rs`. None is a bug. PITFALLS asks for lint fixes in their
   own PR.

8. **Low (boundary). Engine files still name the game, on the allowlist.** `terrane_core` names "village" in `gen.rs`,
   `plan.rs` and `terrain.rs`, and "cairn" in `salt.rs`. The guard passes because each is on the second list in
   `boundaries.rs` (`KNOWN_BREAKS` and the game-word exceptions). No new file breaks the rule. Today's merges added no new
   engine name outside `terrane_app`'s known files.

## 4. Checked and fine

- **Region read failures.** The December audit's worst finding (a failed read treated as an empty file, so the next save
  wiped older edits) is fixed: `RegionStore::region` records the file in `unreadable`, and writes wait until a read works.
  `tests/region_read.rs` covers it.
- **Region and player parsers on damaged input.** `region::decode` and `parse` bound every read and refuse a length that
  cannot fit. The player codec (`save/codec.rs`) has no unwrap outside its tests. Its equipment arrays are sized to
  `Action::ALL` (six each), so the indexes it takes cannot run past them.
- **Saving.** `Saver::save` skips unchanged bodies, keeps the last body on failure, and tells the player once. A failed
  autosave retries every 30 seconds. `start` falls back to the backup and sets the damaged file aside.
- **Drop merging.** `merge_drops` skips a drop once it is a ghost (it excludes ghosts from both sides), and `pick_up`
  never takes a ghost. A merged stack is counted once.
- **Break rules.** `break_seconds` checks instant break and tool tier before hardness; Adventure and unbreakable blocks
  return `None`. The outline in `app/frame.rs` uses the same function, so the two agree.
- **Panics in today's code.** The unwraps added today are in tests, except the pool's lock and thread-start expects in
  `par.rs` (invariants, see Finding 6).
- **The world-save failure path (#281).** `save_world` reports every failure, and `SaveRecovered` is sent once after a
  success.

## 5. Hand-offs

- **To the coordinator, for after #76 merges:** Finding 1 (index in-memory edits by region) and the coarse-overlay tests
  in Finding 3.
- **To the render thread, with a PC check:** Finding 2. It needs a run of the capture presets on the PC before and
  after, since the change touches the GPU order buffer.
- **To the thread that owns `par.rs` (#290):** Finding 6, after #290 merges.
- **Lint PR:** Finding 7, one PR, with the clippy count before and after.

## 6. Changes in this PR

- `crates/terrane_core/tests/region_edits_in.rs`: five tests for `RegionStore::load_edits_in`.
- This document, and `memory/sessions/archive/2026-12-04-audit-after-merges.md`.

No code outside the tests changed.

## 7. Not verified

- Nothing was run on Windows or macOS. CI does that.
- Nothing was seen on screen. No GPU in this container, so Finding 2 is a code read.
- The coarse fallback (Finding 4) was reasoned about from `prepare`, not run with a saved-edit batch.
- Clippy counts are for `terrane_core` and `orvale` only. The app crates were checked for compile errors only.
