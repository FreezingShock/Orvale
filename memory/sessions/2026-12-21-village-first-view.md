# Open up the village and Garden first views (21 Dec 2026)

## Made
- Garden house yard walls are one course high again, lantern posts at dy 2 (same spacing). Ground plants are cleared
  on the ring and beside it, so grass cannot hide the wall.
- The two north cherry planters in the Garden entry plaza moved from (+-6, -5) to (+-8, -3) from the pad centre, so
  the view up the avenue from the spawn opens. All four cherries kept.
- Village meadow ring, 41 to 54 blocks out (`village/ring.rs`): flower drifts, hedge in two quarters and stone wall
  in the other two, hay bales, lone trees out to 50 blocks. Roads out are kept clear.
- Engine: `SpawnContent::reach()` lets the spawn content place blocks past the landmark's radius.

## Verified
- `cargo test --release` for `terrane_core` and `orvale_core` (all pass, includes `house_yard_rings_are_whole`).
- Headless software captures of the village, seed 7 (plaza now at -96,-85): spawn view, south approach, aerial.

## Not verified
- The Garden changes were not seen on screen. `DIM=garden tools/snap.sh` never took its first picture, on main too
  (checked at ce60908): chunks finish loading, then one to three chunks remesh forever.
- No GPU check. No load bench for the ring.

## Next
- PC captures of the Garden spawn, a yard wall and the village ring.
- Fix the Garden capture stall.
