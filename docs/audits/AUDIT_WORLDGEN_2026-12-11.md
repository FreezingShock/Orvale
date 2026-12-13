# Audit phase 3: core and worldgen (11 Dec 2026)

Status: findings pass, read-only. Plan: `docs/audits/PLAN_FULL_AUDIT_2026-12-11.md`. Main at `9015ef8` and later (the
generation code did not change in between). The cost numbers come from the callgrind run in
`docs/audits/AUDIT_CHUNKS_2026-12-11.md` (`bench 7`, 372.4G Ir, 4-core Linux box). Write pass: `terrain.rs`, `plan.rs`,
`salt.rs` and `seabed.rs` are in open PRs #975 and #993. Nothing here is written until those land or the coordinator
clears the lane.

## Digests on main (the before-state for any refactor)

`cargo run --release -p orvale_core --bin digest`, 18 s on 4 cores:

| Seed | Digest |
| --- | --- |
| 7 | `713d3068711b6b1a` |
| 2026 | `95f1ce610c770752` |
| 1 | `f85db4b29f84eb34` |

## Findings, ranked

| # | Finding | Evidence | Tag | Effort | Risk |
| --- | --- | --- | --- | --- | --- |
| 1 | Neighbouring column sets recompute each other's heights. `Generator::columns` ran 5,784 times and called `Terrain::shape` 11.0M times, about 1,900 per set of 1,024 columns. Each level 0 set samples a 46 x 46 grid: the 34 x 34 heights plus the `wet` ring `SHORE_REACH` = 7 blocks out (`gen.rs:167`). So about 960 of its 2,116 height reads are the next sets' own columns. `shape` is 40% of all instructions (it calls `base_parts` with its fbm octaves, and `river` with `rivernet::nearest`). The fix to test: when a neighbour's set is already in the shared column cache, read its `height` and `water` for the ring, and skip `shape`. That cache is shared under a lock, not per thread, so it avoids the cross-thread misses that likely sank the per-thread surface memo (`TERRANE_SURFACE_MEMO`: 8.5% fewer Ir, but 4 to 7% slower on the PC). First check that a cached `Column`'s `height` and `water` equal `floor(s.h)` and `s.water` for the same point (`column_near` and `seal_bank` can change them, `gen.rs:203` to `220`). If they do not match, keep each set's raw 34 x 34 surface grid in the cache beside its columns and read that instead. Either way the output is identical. | callgrind: `Generator::columns` to `shape` 127G inclusive over 11.0M calls; `gen.rs:139` to `183` | Fix, behind a toggle | M | Same world if the equality holds; digests must match |
| 2 | `near_ocean` reads 8 fresh heights for every low column (6.5% of instructions). `Generator::columns` already builds a `wet` grid of every cell within `SHORE_REACH` = 7 blocks for the shore rules (`gen.rs:163`). Reading an "ocean" flag from that grid would make the beach test almost free. It would not be bit-identical: the grid samples the finished surface on the level's own cells, not `coarse_height` at 8 points 6 blocks out. So the beach edge moves by up to a block or so. That is a world change, so it needs Nate's yes. | `terrain.rs:682`, `terrain.rs:1064`, `gen.rs:163` | Fix (world change; ask) | M | Beach outline shifts slightly |
| 3 | No pinned digest. A refactor that silently changes the world passes CI; the digest bin is run by hand. A test with the three digests above (18 s release) would make every world change explicit in review: the PR that means it updates the constants. CI already runs `cargo test --release -p orvale_core`. | `crates/orvale_core/src/bin/digest.rs`; `ci.yml:72` | Fix, after #975 and #993 (both change the world) | S | Friction: every world PR edits one line |
| 4 | `rivernet::nearest` is 7.5% self. Two layout changes were tried and rejected (10 Dec). The cost is the number of queries, so finding 1 cuts it too, by about the share of ring reads it saves. | `AUDIT_LOAD_2026-12-09.md` | Covered by 1 | - | - |
| 5 | `tree::clump` (bushy crowns, 10 Dec) costs 3.0%, about 76k Ir per tree over 147,648 trees. Fine for now. Note it for the bench-before-after rule; the PR that added it had no bench line. | callgrind | Keep | - | - |
| 6 | Chamfer and bevel duplicates are gone: the launcher's `bevel_points`, `menu/look.rs` `chamfer_points` and `map/draw.rs` `chamfer` all call `terrane_core::chamfer::chamfer_corners`. The 9 Dec audit's item 4 is done. | grep `fn chamfer`, `fn bevel` | Keep (closed) | - | - |
| 7 | Clippy: one warning left, `terrain.rs:269` (`sea as f32` where `sea` is already `f32`). Waits for #975 and #993. | `cargo clippy -p terrane_core --all-targets` | Fix later | S | None |
| 8 | `seabed::water_depths` is now 1.0% (3.8G Ir), down from 5.6G. Fixed on 7 Dec; no regression. | callgrind | Keep (closed) | - | - |

## Order for the write pass

1. Finding 1 behind `TERRANE_RING_FROM_CACHE` (off by default): digests equal for seeds 7, 2026 and 1 with the toggle off and
   on; Ir before and after on `bench 7`; PC cold and warm `all_done`, 3 runs a side, through the queue. It turns on only
   if the PC says so.
2. Finding 3 right after #975 and #993 merge.
3. Finding 2 only with Nate's yes, with before and after shots of a beach at spawn.
