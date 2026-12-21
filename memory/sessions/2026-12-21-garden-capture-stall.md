# Garden capture stall (21 Dec 2026)

## Made
- A capture pose standing in a gateway no longer steps through it. The Garden's spawn is its return portal, so a shot
  there swapped to the home world and waited for ever on the Garden's world thread.
- Corrects the note in the first-view log: the chunks did not remesh forever. The repeats were crop growth.

## Verified
- Headless `DIM=garden tools/snap.sh`, three poses starting at the spawn, before and after PR 1856: all saved
  (first at 33 to 44 s, then 6 to 10 s each). Before this fix the spawn pose never saved.
- Seen in those shots: cherries clear of the avenue view, yard walls one block high.

## Not verified
- No automated test: the check needs a window and a GPU device.
- The game itself is unchanged outside captures.

## Next
- Frame-time run for PR 1856 on the PC.
