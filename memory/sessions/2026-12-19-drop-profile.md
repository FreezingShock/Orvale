# Drop and character-span profile (19 Dec 2026)

## Made
- `TERRANE_CHAR_PROFILE=1` (`char_prof.rs`): mean/worst ms of each part of the `character` span, every 2 s to stderr.
- `drop_stress.ps1` baseline fixed: `old` now sets TERRANE_GPU_PARTICLES=0 (instancing is on by default since #1696), so the
  A/B is against the pre-#1692 path. The 3 May-19 Dec PC runs where all configs matched were all new-default.

## Verified (how)
- Cloud (lavapipe, CPU contended): in the farm storm the actor upload is the largest part of the span (6-11 ms mean), then
  the drops' draw; creatures, villagers, particle pools are each under 0.3 ms.
- terrane_app tests 417 pass.

## Not verified
- PC numbers for the split (needs the runner).

## Next
- If the PC split shows upload and drop draw dominating, instance the drop model bodies behind a toggle with a pixel diff.
