---
name: launcher-stills-season-panel
description: Session 8 Dec 2026: the season/day/time panel baked into the launcher stills; bake recipe marker BAKE_REV.
---
# Session: season panel in the launcher stills (8 Dec 2026)

## Made
- Nate's "day label" is the season panel ("Autumn · Day 1 · 8:30 AM") at the top of the carousel stills, not the
  card clock line (#660 removed that; the card line is still on his build).
- Baked sets in `target/panoramas/<milestone>/` were made before the bake ran with `TERRANE_CAPTURE_CLEAN`, so the
  panel stayed in them and `complete()` kept reusing them.
- Fix: each set now carries `bake.txt` with `BAKE_REV` ("2"). A set without the current marker is not complete, so the
  next launch rebakes it. The test helper writes the marker.

## Verified
- `cargo test -p orvale_launcher`: 2 pass.
- Clean capture of `leaves_close` from the debug game build under Xvfb: no season panel. Picture:
  `/mnt/project-files/launcher-day-label/stills_clean_leaves_close.png`.

## Not verified
- The launcher's own rebake on Nate's machine (needs a launch with the game built there).
- Release build of the game.

## Next
- Nate's build is `5547b88`, 86 commits behind `main` (`4b61646`). Its badge reads the newest tag reachable from that
  commit (`v0.5.21`). Main's newest tag is `v0.6.76`. Asked whether the card clock line should come back.
