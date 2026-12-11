# Full audit close-out (11 Dec 2026)

The full audit (`PLAN_FULL_AUDIT_2026-12-11.md`, Nathan's go-ahead 11 Dec 15:47 UTC) is closed on the cloud side.
Eight PRs merged (#1009 to #1016). Nothing ran on a GPU: the PC and the Mac were unavailable from 17:16 UTC
(Nathan), so every GPU question is one batch in `VERIFY_PLAN_2026-12-11.md` section 7, to run later.

## Before and after (cloud box, 4 cores)

| Measure | Baseline (#1009) | After (main 7ad716a) | Change |
| --- | --- | --- | --- |
| Start reading (CLAUDE, INDEX, PITFALLS, WORKFLOW) | 54,646 bytes | 24,491 bytes | -55% (PITFALLS 35,837 to about 5,700) |
| Compiler warnings | 17 | 2 | -15 (2 left in files other lanes own) |
| Clippy, terrane_core | 6 | 1 | -5 (`terrain.rs:269` waits for #975 and #993) |
| Tests, terrane_core | 419 passed | 420 passed | +1 (#1015's test) |
| Tests, orvale_core / terrane_app | not counted | 804 / 317 passed, 0 failed | A book test that never ran now runs (#1011) |
| Drift check | 1 known | 1 known | Same (`book.rs` tooltip, a row layout, not a second painter) |
| `TERRANE_*` names not in REFERENCE | 52 | 0 | All listed (#1012) |
| Top-level session logs | 348 | 142 | 213 moved to archive (#1012) |
| Digests, seeds 7 / 2026 / 1 | `713d3068711b6b1a` / `95f1ce610c770752` / `f85db4b29f84eb34` | same | World unchanged |
| callgrind Ir, `bench 7`, default settings | 372.4G | 372.4G | Unchanged by default; 360.1G (-3.3%) with `TERRANE_RING_FROM_CACHE=1` |
| Quads, `bench 7`, fancy leaves | 2,291,320 | 2,291,320 | Unchanged; 2,245,922 with `TERRANE_INNER_DEPTH=2` |
| Hole counter | centre column only | centre plus 8 corners | Partial holes now count (#1013); 0 false holes in 16 headless runs |
| Audits index | none | `docs/audits/README.md` | Added (this PR) |

## PRs merged

| PR | What |
| --- | --- |
| #1009 | Baseline numbers |
| #1010 | PITFALLS core and area files; `tools/lesson.sh` never writes PITFALLS |
| #1011 | Warnings 17 to 2, clippy 6 to 1, a test that never ran, a test that never asserted |
| #1012 | Phase 1 findings (chunks), every toggle in REFERENCE, 213 old session logs archived, two stale ledger rows |
| #1013 | Hole counter checks 9 points; a partial hole now fails `expect holes 0` |
| #1014 | Phase 2 to 4 findings (render, worldgen, UI); a wrong figure in phase 1 corrected |
| #1015 | `TERRANE_RING_FROM_CACHE` (off): column sets read their shore ring from neighbours' cached heights |
| #1016 | Verification plan, `tools/verify_cloud.sh`, cloud results, three retro lessons |

## Measured versus only read

| Finding | How it was checked |
| --- | --- |
| Load cost +11% since 10 Dec; where it goes | Measured: callgrind, cloud |
| Beach rule `near_ocean` 6.5%; shore ring re-sampling | Measured: callgrind, cloud |
| Ring cache: same world, fewer instructions | Measured: digests, parbench faces, callgrind, 16 headless stream runs |
| Leaf inner layer: quads and look | Measured: bench quads, headless pictures. GPU cost not measured |
| Hole counter blind to corners | Measured: unit test, headless stream runs |
| Creative menu 9 to 17 fps; glass blur is the likely cost | Read only. Needs the PC frame log (plan, step 4) |
| Shadow pass draws per chunk; godrays 8 to 9 ms | Read only (godrays from a 10 Dec PC run) |
| Pool GPU pages never freed; `covered()` cost; 825-line `worker()` | Read only |
| Icon keys allocate a String per frame | Read only |
| Seams and see-through ground | Read only; nothing new found. Needs the PC gate run |

## Still open

| Item | Waits on |
| --- | --- |
| PC batch: stream scripts, leaf A/B, creative menu frame log, ring load A/B, GPU check (plan section 7) | The PC |
| Ring toggle default on | PC load A/B passing (D4) |
| Leaf inner depth 2 or 3 | PC GPU numbers, then Nathan picks the look |
| Pinned digest test; `terrain.rs:269` clippy | #975 and #993 (both touch `terrain.rs`) |
| `near_ocean` read from the `wet` grid (about 4% fewer instructions; changes the world) | #975 and #993, then Nathan's yes on before and after beach pictures |
| Frozen menu backdrop behind `TERRANE_MENU_BACKDROP` | The PC frame log showing the world pass is the cost; #977 and #916 (menu files) |
| Icon key as `u64`; mesh buffer reuse; `worker()` split; HUD and book splits | Low value or a free lane; deferred |
| Collections `ladder` field, armour `dwarf` import warnings | Their owners (#1002, Collections lane) |

## Retro

- Lessons written (via `tools/lesson.sh`): a derived figure needs its own count; a counting test must assert;
  `bench 7` understates cross-chunk cache wins.
- What went well: findings first, then small PRs one lane at a time; every world-touching change carried digests.
- What went badly: one wrong figure reached a merged page (#1012, corrected in #1014), and three findings wait on
  two long-open worldgen PRs.
