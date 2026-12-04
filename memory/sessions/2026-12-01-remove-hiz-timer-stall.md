# Remove Hi-Z occlusion; find the GPU timer stall

## Made
- Removed Hi-Z occlusion: `hiz.wgsl`, the pyramid and its build, pass B, the `TERRANE_CULL=full` mode, the stats counters,
  and the second args and `cand` buffers in `pool.rs`. Cull is one compute pass over the page records.
- `TERRANE_GPU_TIME` now times three passes (cull, main, water). The Hi-Z entry is gone.
- Added `gpu_time::slow`: prints any frame phase over 50 ms (acquire, submit, timer, present) when `TERRANE_GPU_TIME` is set.
  This is to find the ~1 s per frame the RTX showed with the timer on. Its cause is not known yet.
- Fixed the `TERRANE_CULL` doc: unknown values, including `full`, now mean frustum.

## Verified
- `cargo build --release -p terrane_app --locked`: builds with no new warnings.
- `cargo test --release -p terrane_app --locked`: 29 passed (new: params are 96 bytes).
- Lavapipe captures, frustum build against the culling-off build from before: spawn 151 px, far_view 12,656 px,
  ring_water 37,606 px, shadow_close 4 px, underwater 45,561 px. All within the earlier noise floors.
- `cargo fmt --check` on the changed files is clean. Two diffs remain on main (`main.rs:241` and `memory.rs:21`), not this change.

## Not verified
- The ~1 s per-frame stall on the RTX. Not reproduced here (lavapipe). The new `slow` lines should name the phase.
- Any timing for the removal itself. Removing Hi-Z should cut CPU work, but no PC number exists yet.

## Next
- PC: run with `TERRANE_GPU_TIME=1`, then send the `frame phase ... took N ms` lines (which phase, and how many frames).
- Once the stall is named, fix it or keep the timer off by default.
