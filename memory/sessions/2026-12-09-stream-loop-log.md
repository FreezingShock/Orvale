# 9 Dec 2026: stream log shows where the world thread's time goes

## Made
- `TERRANE_STREAM_LOG=1` now also prints, every 2 s, `stream loop:` batches, chunks, seconds spent preparing batches (serial on the world thread), waiting for meshes, and reselecting, plus queue length, chunks on screen and stale chunks.
- The per-level `stream lodN:` line adds `bare`: chunks whose ground nothing drew when their batch started. Only those are holes; the rest are refinements, so a long wait on them costs detail, not ground. Levels now go up to the view's level count, not 0 to 2.

## Verified (and how)
- Builds; `cargo test --release -p terrane_app --lib worker` passes. The log output itself was not run in a flight.

## Not verified
- Why LOD2 waits 2 s on average and 11 s at worst in the PC flight (A/B on #730 showed the same before and after). Parbench says the loader does thousands of chunks per second on 4 cores, so ordering or the world thread's loop is the suspect, not mesh speed.

## Next
- PC flight run with the new lines: if `prepare` or `reselect` dominates a window, fix that; if `bare` waits are short while the all-chunk waits are long, the holes are already gone and the remaining wait is refinement.
