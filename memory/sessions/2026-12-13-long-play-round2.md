# 2026-12-13 Long-play round 2
## Made
Script log prints seed and ground; update_player prints slow steps (over 30 ms); audit page PC findings.
## Verified (and how)
Read PC logs of the rerun; fixed-seed cloud run of 8 fights (y 60 every time, no fall).
## Not verified
Cause of the 545 ms freeze; where the other ~2 GB of private bytes sits; fall-through on a real PC with fixed seed.
## Next
PC run with the new stderr marks and the seed/ground fields; add non-pool GPU buffers to the mem log.
