# 2026-12-12 Combat fixes (Nate picked all three on the audit card)
## Made
Hit cooldown 0.3 to 0.2 s; sword guard halves hostile damage and push; air slam landing hits creatures within 2.5 blocks (no crit, ability knockback).
## Verified (and how)
orvale_core tests pass (973). 
## Not verified
terrane_app not compiled here (no ALSA headers); CI is the first compile. Nothing seen running.
## Next
PC run of combat presets plus a fast-click, slam and guard script.
