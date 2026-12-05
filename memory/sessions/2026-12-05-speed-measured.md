# Speed: two candidates measured, neither shipped

## Made
- Tried a direct block walk in `World::padded` (skips the 32 KB `to_dense` copy), behind `TERRANE_PADDED_DENSE`. Added a
  walker test and a test that both copy paths give the same bytes. The world digests for seeds 7, 2026 and 1 did not change.
- Timed it: `bench 7` gave 16.27 s and 16.02 s with the walk, 16.06 s and 16.01 s with the old copy. No measurable gain. Reverted;
  nothing shipped.
- Measured the serial cache read in `World::prepare` with a temporary timer: 0.016 s over 6,112 reads in `cachebench 7`, so about
  0.008 s per warm load of 1.4 s. Timer removed; nothing shipped.
- Ledger row 13 records both results and what is still open.

## Verified
- The walker and padded-path tests passed before the revert. The bench numbers are above. The digests matched.

## Not verified
- Windows and macOS timings. Only the Linux box was timed, and its run-to-run noise is about 0.3 s on a 16 s run.

## Next
- The big cost is cold generation and meshing (`bench`: 0.6 to 1.9 ms per chunk). Look there next, with a profile, not a guess.
- The region save rewrite waits for the ID thread's save version bump, as the coordinator asked.
