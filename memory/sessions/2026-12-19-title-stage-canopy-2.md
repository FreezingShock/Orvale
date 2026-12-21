# 2026-12-19 Title stage canopy clearance, round 2

## Made
- Clearance over leaves 3 -> 8 blocks, crown reach h/2+8 -> h/2+14, height smoothing widened (16 s) and averaged (20 s), table 4 Hz, no per-frame max with the ground need (it caused a 10-block pop at a cliff).
## Verified (how)
- `cargo test -p orvale_core --lib title_stage`, `cargo check -p terrane_app`.
## Not verified
- PC lap rerun at ~78 s (t_9) and the rest of the loop.
## Next
- If the lap now floats too high elsewhere, lower the clearance.
