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

## Follow-up: the flight waits were remeshes (PC run on 5b71fe10)
- The PC flight showed `bare 0` at every level and waits of 5 to 27 s. The wait clock started when a chunk was first wanted and never restarted, so a chunk on screen that was later remeshed (wall mask change at a level boundary) reported the time since it was first wanted. Not a regression: the 812b1938 numbers had the same artifact.
- Log now starts the clock when a chunk joins the queue and prints `new`, `bare` and `remesh` separately per level. A remesh is a chunk already on screen that is meshed again.
- Real finding: bare 0 in the flight means no hole was built late. What is left to measure is how many remeshes the flight costs (1,400 level-0 chunks in one window).
