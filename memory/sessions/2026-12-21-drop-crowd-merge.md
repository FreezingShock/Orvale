# Slow frames after a big Reap: crowd merging for drops

## Made
- A swept field left about 200 drops lying, each drawn every frame. With more than `CROWD_DROPS` (48) resting material
  drops, merging now reaches `CROWD_MERGE_RANGE` (3.2 blocks, was 1.6) and tops stacks up to 99, leaving the rest where
  it lies. `TERRANE_DROP_CROWD=0` turns it off. Below 48 drops nothing changes.
- `reap_sweep_perf.input` ends with two timed windows at one camera (drops lying, then picked up).
  `reap_sweep_control.input` runs the same stops with no sweep.

## Verified
- Unit test, 400-crop field: 200 drops to 50 (1 wheat, 2 seeds a crop), to 135 at 11 times that. No item lost.
- Software renderer, same camera, lying vs picked up. Before: p50 223 vs 165 ms, actor see-through pass 27.7 vs 0.4 ms.
  After: p50 216 vs 183 ms, that pass 11.3 vs 0.4 ms. p50 on this box moves about 10% between runs.
- `cargo test --release -p terrane_app` (441 passed). Both scripts pass their expects.

## Not verified
- The PC's GPU numbers: whether this closes the 3.8 to 8.8 ms gap there. The control and pickup windows will tell.
- Whether drops are the whole gap on the PC (only shown on a software renderer).

## Next
- PC run: control, sweep, sweep with `TERRANE_DROP_CROWD=0`, with `TERRANE_GPU_TIME=1` and `TERRANE_CHAR_PROFILE=1`.
- If still slow with 50 drops: cheaper halos and ground pools in a crowd (a look change, ask Nathan).

## Lessons
- `tools/lesson.sh timing`: compare one camera with drops lying and picked up.
