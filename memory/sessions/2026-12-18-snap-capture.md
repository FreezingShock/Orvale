# Fast cloud 3D capture (`tools/snap.sh`)

## Made
- `tools/snap.sh`: one command, many views in one launch. Lines are `name x y z yaw pitch` (degrees) or `name x y z at tx ty tz`,
  with `h=` `d=` `wx=` options. `DIM=garden`, `SEED=`, `VIEW=`, `SIZE=`, `OUT=`, `CLEAN=0`. Writes the capture script, runs Xvfb + lavapipe
  from a stable folder (`~/.cache/orvale-snap`) so `cache/gen` survives between runs, no UI (`TERRANE_CAPTURE_CLEAN`).
- `TERRANE_CAPTURE_DIRECT=1` (only set by snap.sh): the world starts at the first pose, not the spawn plaza (the plaza load was
  about 11 s of a 14 s first shot); `TERRANE_CAPTURE_DIM` starts the capture inside a dimension; the per-frame chunk-intake
  budget is 1 s instead of 4 ms (the cause of most of the wait: on lavapipe a frame is slow and only 48+ chunks came in per frame).
- `TERRANE_CAPTURE_VIEW=<chunks>,<levels>`; `saved` lines now say seconds since launch and since the last picture.

## Verified (cloud box, 4 cores, lavapipe)
- Before: 4 home-world shots at the default view 123 s (about 31 s a shot, 110 s with a warm gen cache); with `VIEW=3` 29 s (14 s of it the spawn load).
- After: same 4 shots, `VIEW=3` 18 s (7.6 s first, 2.6-4.8 s after); `4,2` 31 s; Garden far view `4,3` 38 s -> 17.5 s, `3` 17.8 -> 9.9 s.
- Pictures looked at: Garden at ground level and from above, home world with horizon (`4,2` shows coast and far hills, `3` a flat sky band).
- Boundary guard and capture preset tests pass.

## Not verified
- Mac and PC are untouched in behaviour when the flag is off, but not run. Garden shots show the island as generated today; no placement checks yet.
- The Garden keeps no generation cache (authored map), so its first-shot cost is generation + meshing every run.

## Next
- A creative "save region as structure" tool; the rulebooks (placement, detail, terrain) that threads read, using snap.sh to check themselves.
