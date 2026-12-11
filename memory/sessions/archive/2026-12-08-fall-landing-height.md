# Session: fall landing height and ledge bands (8 Dec 2026)

## Made
- `Fall` now starts a fall from the last resting height (`Fall::rest_at`, called before each physics step), not from
  the first airborne frame. The first frame had already dropped one physics step, so the loss came out short at low
  frame rates (PC GPU run on main 150086d6: 6 blocks gave 86.4, 20 blocks gave 17.9).
- Unit tests: a fall from a ledge top counts the full height; a body put down in the air (teleport) counts from where
  it was put.
- Ledge scripts: bands tightened to 84.5-85.5 and 14.5-15.5. Both now wait until the spawn has settled
  (`expect pos -4 55 -4 1`) before the drop, because a late spawn settle puts the body back with no fall. The
  20-block script waits 20 s, because the slow fall on a software renderer lands after the old 9 s wait.

## Verified
- `cargo test --release -p orvale_core health`: 13 pass.
- Headless (Xvfb, lavapipe): 6-block drop 85.0 (x2); 20-block drop 15.0 (x2); water drop passes.
- `cargo fmt --check` clean.

## Not verified
- The PC GPU run is the coordinator's; the new bands are checked headless only.

## Next
- Hostile mockup for approval.
