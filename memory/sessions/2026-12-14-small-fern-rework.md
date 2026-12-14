# Small fern rework (14 Dec 2026)

## Made
- `fern` and `bracken` now use the double fern's frond shape (`sprites::fern_fronds`), squeezed into one block: three ranks of arching fronds with leaflets, no bare stem. Nate (14 Dec): loved the tall fern, the small one was too short.
- `fern_double` shares the same generator, output unchanged.

## Verified (and how)
- `cargo test --release -p orvale_core`; spritesheet render of fern, double fern, bracken (/mnt/project-files/tall-plants/small_fern_rework.png).

## Not verified
- In-game look and GPU cost: the single fern went from 1,356 to 2,568 full-detail vertices (1.9x), the double fern is 5,100. Ferns are common in pine forest and forest, so a GPU A/B (tall_pine) matters. Fallback if costly: drop the leaflets on the single fern.

## Next
- Nate's call on the look; the fern bush base could be fuller.
