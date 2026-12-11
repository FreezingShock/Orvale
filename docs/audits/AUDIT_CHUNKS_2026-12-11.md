# Audit phase 1: chunks, streaming and loading (11 Dec 2026)

Status: findings pass, read-only. Plan: `docs/audits/PLAN_FULL_AUDIT_2026-12-11.md`. Main at `6c27969`/`9015ef8` (code
unchanged between them). Instruction counts (Ir) are from `valgrind --tool=callgrind` on `target/release/bench 7` on
the 4-core Linux box. Ir counts are stable between runs; wall clock on this box is not. No PC or GPU number is in this
page. A PC run of the gate scripts was asked for through the coordinator. Its results go in a section at the end.

## Profile today (bench 7, 372.4G Ir)

The bench generates and meshes the seed 7 view five times: once cold, then once per build order. So every share below is
a share of that mix, not of one real load.

| Inclusive | Function | Notes |
| --- | --- | --- |
| 53.0% | `Generator::columns` | Column sets: height, water, biome per column. |
| 40.1% | `Terrain::shape` | Called 13.5M times (11.0M from `Generator::columns`); it calls `base_parts` (and so `fbm`) each time. |
| 27.0% | `Shared::mesh_from` | Meshing, 15,280 chunk meshes. |
| 23.9% | `mesh_padded_core` | Bit-mask faces, AO and greedy merge; 21.9% is its own self time. |
| 21.9% | `Terrain::column_full` | |
| 9.6% | `landform::river` | 7.5% of it is `rivernet::nearest` (13.1M queries). |
| 6.5% | `terrain::near_ocean` | 5.8M calls to `base_parts`, from the beach rule added on 10 Dec (#938). |
| 3.0% | `tree::clump` | The bushy crowns (10 Dec). |
| 1.8% | `memset` | 108,923 zeroed buffers, about 52 KB each: fresh `vec![0; n]` per chunk. |
| 1.0% | `seabed::water_depths` | Was about 5.6G before 7 Dec. Fixed; now 3.8G. |

Self cost: `noise::fbm` 22.5% (84G; `noise::value` is inlined into it), `mesh_padded_core` 21.9%, `rivernet::nearest`
7.5%, `base_parts` 4.0%, `offshore` 3.8%.

Compared with 10 Dec: the load audit's base was 334.9G with the surface memo off (`AUDIT_LOAD_2026-12-09.md`). Today it
is 372.4G on the same bench, about 11% more instructions. The new callers named above (`near_ocean`, `tree::clump`,
`landform::climate_raw` at 2.2%) account for most of it. Features landed since then without a bench line in their PR. The
rule in `CLAUDE.md` is "bench before and after"; this shows it was skipped.

## Findings, ranked

| # | Finding | Evidence | Tag | Effort | Risk |
| --- | --- | --- | --- | --- | --- |
| 1 | The beach test reads 8 extra heights per low column. The comment says "stays rare"; on the seed 7 view it is 6.5% of all instructions. It runs for every column 0 to 2 blocks above the sea with coarse height under 51, which near the spawn plain is most of them. | `terrain.rs:682` `near_ocean`, called at `terrain.rs:1064`; callgrind: 24.1G inclusive, 5.8M `base_parts` calls | Fix | S to M | Changes biome labels if done wrong: digest check required |
| 2 | Neighbouring column sets recompute each other's heights: each level 0 set reads about 2,116 heights for 1,024 columns, because the shore grid reaches 7 blocks past its edge. Corrected on 11 Dec: an earlier version of this row said "about 7 times per column". That figure divided total `shape` calls by columns built and was wrong. Detail and fix: `AUDIT_WORLDGEN_2026-12-11.md` #1. | callgrind: `Generator::columns` to `shape`, 11.0M calls over 5,784 sets | Fix, behind a toggle | M | Same values if the cache equality holds; digest check |
| 3 | Load cost grew 11% since 10 Dec with no bench in the PRs that added it. | This page versus `AUDIT_LOAD_2026-12-09.md` | Fix (process) | S | None |
| 4 | About 7 zeroed buffers per chunk mesh (108,923 calls, 6.8G Ir). Thread-local reuse would remove the zeroing that is not needed. | callgrind `memset` callers: 5.7G from an unnamed alloc site, 1.0G from `mesh_padded_core` | Defer | S | Low |
| 5 | The hole counter checks only the centre column of a dropped chunk (`opens_hole`, `ground_is_bare`). A drop that leaves a corner of ground bare is not counted. So `expect holes 0` can pass with a partial hole on screen. The PRIORITIES gate says "zero holes, judged by eye" for the same reason. | `worker.rs:1813` `opens_hole`, `worker.rs:1792` `ground_is_bare` | Fix (test tool) | S to M | None to gameplay; only the check |
| 6 | `covered()` walks (2^dL)^3 cells for each stale chunk on every pass. A level 4 chunk over a level 0 queue is 4,681 hash lookups. The cost is unmeasured in the app; `TERRANE_STREAM_LOG` does not time it. | `worker.rs:1766` | Defer, measure first | S | Low |
| 7 | `worker()` is one 825-line function (`worker.rs:285` to `1110`) holding the stream loop, edits, crops, wetness, saves and the stats heartbeat. Every streaming fix touches it. | `worker.rs` | Defer (split last, in a free lane) | L | Merge conflicts |
| 8 | The pool's GPU pages are never freed, so vertex memory only grows to its peak. Known since 9 Dec. | `pool.rs:867` `remove` frees ranges, never pages | Keep (known) | M | GPU-only |
| 9 | Unloading: a dropped chunk frees its pool range, water, collision and props (`app/frame.rs:209`). World chunk data leaves by LRU under a byte budget, not by view (`world.rs:393`). Generation caches are capped (`gencache.rs` `LOADED_CAP` 48 regions, by count, not bytes). No leak found by reading. | as named | Keep | - | - |
| 10 | Ledger row 4 ("saved edits load only at level 0, so a dug hole can revert") is stale. Coarse chunks now apply saved and live edits on their sample corners (`world.rs:324` `apply_coarse_edits`, test `only_corner_edits_show_at_coarse_levels`). A one-block hole still vanishes at distance, because a coarse cell samples only its corner. That is LOD sampling, not a revert. | `world.rs:308` to `338` | Fix (docs) | S | None |
| 11 | Side walls at level borders (`lod::open_faces`) are the seam guard. The top face is never walled, on purpose. No new seam path was found by reading. Seams and see-through ground need the PC gate run; nothing more can be said here. | `lod.rs:357` | Keep, wait for PC | - | - |
| 12 | The upload loop takes at least 48 messages a frame, and more while under `UPLOAD_BUDGET_SECS`, up to `UPLOAD_MAX_MSGS`. Stats moved off the mesh queue (#675). Fine as written. | `app/frame.rs:173` | Keep | - | - |

## Write pass

- Lane check: `terrain.rs` is in open PRs #975 and #993, so findings 1 and 2 wait for them, or for the coordinator's say.
  `worker.rs` and `pool.rs` are free.
- Order: 5 (hole counter, test tool only) first. Then 1 and 2 behind toggles, with digests for seeds 7, 2026 and 1, before
  and after Ir here, and a PC load bench (cold and warm `all_done`, 3 runs a side) through the queue. 6 only if the stream
  log shows it. 7 last.
- Ledger row 4 and PRIORITIES item 9 are corrected in this PR.

## How to reproduce

```sh
cargo build --release -p terrane_core --bin bench
valgrind --tool=callgrind --callgrind-out-file=cg.out target/release/bench 7    # about 19 minutes on 4 cores
callgrind_annotate cg.out | head -40
callgrind_annotate --tree=caller --inclusive=yes cg.out | grep -B12 '\*  ???:terrane_core::terrain::base_parts '
```

## PC gate run

Asked for 11 Dec, about 16:50 UTC. The PC was not available (Nathan, 11 Dec), so the job is now section 7 of
`VERIFY_PLAN_2026-12-11.md`, to run in one session later. The cloud half ran instead: section 8 of that page.

## Cloud results (11 Dec, after #1015)

- Finding 2 shipped as `TERRANE_RING_FROM_CACHE` (#1015, off). Ir 372.4G to 360.1G (-3.3%); digests equal on and off.
- Headless stream scripts with the 9-point hole counter (#1013): holes 0 in all of them, toggle on and off.
  The only failures are lavapipe settle timeouts on the far teleports, on both sides. Details in the plan, section 8.
