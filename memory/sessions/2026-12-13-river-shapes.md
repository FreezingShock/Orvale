# River terraces, meanders, deltas and marsh braids (13 Dec 2026)

## Made
- `landform::river_under`: a capped channel narrows to `CASCADE_HALF` (1.0) as the cap pulls it down 0-1.5 blocks.
- `rivernet`: `meander`, `braids`, `side_channels`, `side_seg`, `Features::extra`, `shapes_on`; cell pad `SHAPE_REACH`.

## Verified (and how)
- `cargo test --release -p terrane_core -p orvale_core`: pass.
- Scratch counts in a 100x100 node square: deltas 9 (seed 7) and 13 (2026); first try found none (great is judged at
  the downstream node, a sea node at a mouth; and every node by the sea counted as flat).
- lod_match land 649/2559/658, water 296/0/165 (limits 745/2600/745, 350).
- Strips r 400 (sea/above): 7 3/5, 2026 0/0, 1 0/0, 5578 2/0 = 10 (main 7). Tried and reverted: sinking two-wide
  flush bars (made more strips), SHAPE_ABOVE_SEA 3 (counts moved, not fewer). Strip sink tolerance now 2 over water.
- Quick callgrind seed 7: 127.86G vs main 125.78G (+1.7%); shapes off about main. PTS 13 cost +4.5% for no visible
  gain over 9 at one S-bend per segment, so PTS stays 9. Note: `bench` is built by `-p terrane_core --bins`, not by
  `-p orvale_game` (a stale bench gave identical Ir three times).
- Headless captures: /mnt/project-files/watersheds/part4/.

## Not verified
- Real GPU look. Seed 7 766,-850: the big river's slightly capped edge still shows some wide steps.

## Next
- River sampling speed-up (perf audit: #1159 made load 28% slower; tighten segment reach with exact output).
