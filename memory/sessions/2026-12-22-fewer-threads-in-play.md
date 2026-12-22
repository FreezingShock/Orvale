# 2026-12-22 fewer mesh threads in play

## Found (PC, 93d99bbc, `dimension_stress.input`, two runs each, 23 trips a run)
| Setting | Frames over 50 ms | Settle, median ms |
| --- | --- | --- |
| Default, 12 threads | 95, 78 | 2495, 1793 |
| `TERRANE_MESH_THREADS=5` | 17, 21 | 1492, 1607 |
| `TERRANE_LOW_PRIORITY_WORKERS=1` | 68, 83 | 1675, 1862 |

- Lower priority covers the same pool and hardly helps, and 12 threads finish no sooner than 5. That fits threads waiting on
  something shared (the heap lock, page faults or memory traffic) better than a lack of CPU time. Which one is not proven.
- The longest settle, about 8.1 s, is every arrival in the Garden, at 5 and at 12 threads alike: its far rings, not a stall.

## Made
- In play a batch gets half the cores, at most 5 (24 cores: 5, 8: 4, 4: 2). On the title and until the ground is there it
  gets the full count as before. `TERRANE_PLAY_THREADS=12` is the old way; `TERRANE_MESH_THREADS` still sets both.

## Verified (how)
- `terrane_app` lib tests, with one for the counts; release build. The 4-core cloud box gets 2 either way.

## Not verified
- The new default on the PC, and any of it on the MacBook Air (6 before, 4 now, by the rule only).
- Opening a world from the list: the rest of the view, after the ground is there, now loads on 5 threads.

## Next
- PC: `dimension_stress.input` default, `TERRANE_PLAY_THREADS=12`, `TERRANE_MAP_THREADS=2`; `open_world_load.input` default against
  `TERRANE_PLAY_THREADS=12`.

## Lessons
- More threads can finish no sooner and still stall the frame: `docs/pitfalls/timing.md`.
