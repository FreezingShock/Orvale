# Maple fern (14 Dec 2026)

## Made
- `fern_maple` (one block) and `fern_maple_double` (two blocks): the tall fern's shape in the greens turned warm red (`sprites::maple_cols`, about 55 to 60 percent toward red; Nate: "warm red but not fully"). Untinted: keeps its colour all year.
- Maple Spruce mix now: fern 14, fern_maple 24, bracken 8 (was fern 26, bracken 10). `placement::doubled` maps fern_maple to its double (share from `Rules.tall`, 0.30 there). Breaking drops tall_grass.
- Stacked on PR #1359 (small fern rework): needs it merged first.

## Verified (and how)
- `cargo test --release -p orvale_core` (new assertion: Maple Spruce grows the maple fern). Spritesheet render /mnt/project-files/tall-plants/maple_fern.png.

## Not verified
- In-game look and GPU cost (same vertex counts as the green ferns). The spruce refresh thread may also edit the Maple Spruce mix lines: merge by keeping both.
