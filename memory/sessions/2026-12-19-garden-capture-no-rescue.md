# Garden capture: no void rescue (19 Dec)
## Made
- TERRANE_NO_VOID_RESCUE=1 skips the Garden below-floor rescue (character.rs return_portal_step). Default off. tools/snap.sh sets it.
## Verified
- snap.sh DIM=garden with eyes at y 0, -10, -20 under the island: no teleport (shots in /mnt/project-files/garden-underside/v3). Lavapipe only.
## Not verified
- PC run.
## Next
- PC runner exports the flag for under-island captures.
