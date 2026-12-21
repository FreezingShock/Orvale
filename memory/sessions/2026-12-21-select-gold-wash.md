# 2026-12-21 Character select gold wash

## Made
- app/frame.rs: the pool's reveal clock no longer holds while a scene (the character hall) is up. The hold waits up to
  8 s for the spawn to load (`advance_held`, `FRONT_MAX_WAIT`); the hall's chunks arrive with the front's rim glow (255,
  gold) and the held clock never faded it, so the whole hall showed gold until the world preloading behind it finished,
  then cleared in about a second. The earlier fix (neutral sky tint in a scene, 19 Dec) was not the cause.

- app/frame.rs: `pool.instant` is also on while a scene is up, so the hall's chunks show at once with no rim glow.

## Verified (and how)
- Headless (Xvfb + lavapipe, seed 7, scripted world list -> select): mean colour of a shot per second. Before: 137,103,75
  (gold) for 8 s (11 s with TERRANE_PRELOAD=0), then 61,44,52. After: 62,45,53 from the first full second.
- Ruled out by A/B: TERRANE_POST=0, GODRAYS=off, HAZE=0, GOLDEN=0, RING=off, PRELOAD=0 (all still gold).
- Creation view looks clean after the change.

## Not verified
- On a real GPU (needs Nate's PC or Mac). Play into the game after the change was not seen (the scripted name typing did not reach the field here).
- Bench of select entry time; preload, button and transition polish not started in this PR.

## Next
- Preloaded world chunks inserted during the select now also show at once (no reveal at Play): look at Play on a GPU.
- Time from "world chosen" to first lit hall frame, and preload cost on the 8 GB Mac.
- Headless fine shots (150 ms apart) after the change: black, then the lit hall (62,45,53) by the third shot, no gold at any point.
