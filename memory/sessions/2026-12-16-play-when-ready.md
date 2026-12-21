# Play while the update runs (16 Dec 2026)

## Made
- The progress button is clickable during an update. Click queues Play ("Starting when ready"); click again cancels.
- When the update lands and the launcher itself did not change, the game starts at once. Never launches a half-built binary: the launch fires only on the Updated event, after build and swap.
- Queue is dropped on failure or when the launcher must restart.

## Verified
- `cargo check -p orvale_launcher` passes on Linux.

## Not verified
- Not run live on PC or Mac; not seen on screen. Atomic exe swap and pruning stale files still not done.

## Next
- PC check of the queued Play; atomic exe swap; prune stale files.
