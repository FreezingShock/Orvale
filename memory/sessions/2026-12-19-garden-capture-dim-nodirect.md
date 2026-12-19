# TERRANE_CAPTURE_DIM without DIRECT (19 Dec)
## Made
- app/mod.rs: TERRANE_CAPTURE_DIM now applies to any capture, not only TERRANE_CAPTURE_DIRECT ones. Without it a non-direct capture stayed in the home world, so under-island poses showed home-world trees.
## Verified
- Linux xvfb: DIM=garden + NO_VOID_RESCUE, no DIRECT, eye y -10: under-island view of the Garden.
## Not verified
- Windows/PC run.
## Next
- PC: set TERRANE_CAPTURE_DIM=garden and TERRANE_NO_VOID_RESCUE=1 for under-island scripts.
