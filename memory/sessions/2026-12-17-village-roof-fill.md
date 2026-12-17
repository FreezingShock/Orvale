# Village roof fill (2026-12-17)
## Made
Gable roofs overhang each end by one block (lx = -1 and w); those steps had no lining. `detail::state` now puts the same upside-down stair (`Half::Top`) under them as under the rest of the roof.
## Verified
cargo test -p orvale_core -p terrane_core passes (1273). Headless capture of the tavern gable end in /mnt/project-files/village-overhaul/houses/r5/.
## Not verified
Real GPU; hip-roof eaves (t = 0) and steep roofs (solid already) were left alone.
## Next
Check the other gables (barn, chapel) from below if Nate still sees gaps.
