# Stone families, sands and walls (15 Dec 2026)

## Made
- 19 new blocks, each with slab, stair and wall (red sand: slab only): basalt, smooth basalt, deepslate, smooth deepslate,
  deepslate tiles/bricks, tuff, polished tuff, tuff bricks, gravel bricks, smooth sandstone, sandstone tiles/bricks,
  mossy stone brick, red sandstone (+ smooth, tiles, bricks), red sand. Sandstone gained stairs. All in `POLISH_DEFS`,
  `POLISH_SLABS`, `WALLS`, `STAIR_BASES` (`blocks.rs`); recipes in `recipe_sets.rs`.
- 15 new art patterns (numbers 36 to 50) in `art.rs`, `art_paint.rs` and `shader.wgsl` (CPU and GPU twins). Reworked looks
  for granite (reddish), diorite (no black), dark stone, slate, deepslate, stone brick, polished stones, sand, sandstone.
- Walls: no post in a straight run, taller post, thicker arms, capstone tops, plinth feet, ashlar courses (`carpentry.rs`).
- `TERRANE_STONE_LAB` and preset `stone_lab`; `bin/stonesheet` for mockups. Screens: /mnt/project-files/stone-families/.

## Verified
- `cargo test --release` for terrane_core, orvale_core, terrane_app: all pass. Boundary guard passes.
- Headless capture (Xvfb + lavapipe) of `stone_lab` ran: all six rows saved and look as the mockups do.

## Not verified
- Real GPU look (PC, Mac); shader code was only compiled by naga in tests and run on lavapipe.
- Wall collision (old 0.6 x 1.5 box) with the thicker arms; walking along a run.
- Load and mesh cost: 13+ new wall sprite sets (9 pieces each) add to the sprite table; not benched.
- Unrelated: `cargo fmt --all` reformats many files in the repo on this toolchain; I reverted those and kept my files.

## Next
- Generate basalt, deepslate, tuff and red sand in the world (underground parked, no mesa biome).
- Bench sprite table size and chunk mesh time before and after on the PC.
- Wall collision to match the new arm width; Nate's open note on gravel bricks and sandstone tops.
