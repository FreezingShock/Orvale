# Forest floor fan on sea-level flats (13 Dec 2026)

## Made
- `Terrain::column`: forest floor needs `dry > 2`, the same rule `gen` uses to plant trees. Nate saw a bare triangle of
  forest floor at seed 9257 -1522,2202: a glade edge (`GLADE` fbm crossing its 0.64-0.72 band in ~5 blocks, straight
  in a small window) on Forest ground at exactly the sea's level, where tree_density was 0.95 but no tree can stand.

## Verified (and how)
- Scratch column dump (tree_density 0.10 -> 0.95 across dx 12-20, h 47, water 47); headless capture before/after at
  the spot: fan gone. /mnt/project-files/watersheds/forest-floor-fan/.
- `cargo test --release -p terrane_core -p orvale_core`: all pass.

## Not verified
- GPU look on the PC.

## Next
- The inlet next to it is a small stream whose course sits at the sea's level (level 47 in flat ground), so its water
  starts abruptly where the channel's bed rises over 47. A tapered spring head would read better.
