# Garden plaza landmarks (18 Dec 2026)

## Made
- The return Thinway and notice board were single hook blocks near spawn and looked like lone blocks in the PC shots (g1 brick, g4 pale). Now `garden_layout::landmark` builds them: a marble arch (two pillars, lintel, walk-through gap, hook in the lintel) at z=-10 and a notice board (two fence posts and a board) at x=8.

## Verified
- `cargo test --release -p orvale_core garden_layout`: 12 pass, incl. the new landmark test.

## Not verified
- Not seen in game. Thornbush rename waits on PR #1592.

## Next
- Re-shoot spawn views after merge; rename bramble hook to thornbush when #1592 lands.
