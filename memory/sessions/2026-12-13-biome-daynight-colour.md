# 2026-12-13 Day and night colour in Maple Spruce and Cherry Blossom

## Made
- Brighter, warmer block colours: maple_leaf [176,52,56] -> [210,72,54], maple leaf litter [184,58,50] -> [208,74,52],
  cherry_leaf [252,180,186] -> [252,166,184] (`orvale_core/src/blocks.rs`). No lighting or shader constants touched.
- Time-of-day sheets (dawn 6.9, noon 12.5, sunset 17.6, night 23.0; autumn and spring; cherry grove and maple slope,
  seed 7) in `/mnt/project-files/biome-daynight/` (before_*, after_*).
- Capture recipe: script with `seed 7` and `shot <name>+h=<hour>+d=<day> x y z yaw pitch` (d 12 spring, 60 autumn).
  Cherry (290,96,-330) yaw 3.1416 pitch -0.25; maple (108,84,-370) yaw 0 pitch -0.2.

## Verified (and how)
- Built `-p orvale_game --release`; headless lavapipe captures before and after. Not run on a real GPU.

## Not verified
- Summer and winter, fog-heavy distant views, the PC GPU look (lavapipe reads pinks lilac).

## Next
- At 17:36 and night, cherry still reads lilac and the maples dark maroon: the ambient sky colour (`ambient_sky` in
  `atmosphere.wgsl`) is blue-purple for every biome. A leaf-only warm bias would fix it but changes every canopy: Nate's call.
- Cherry grass (Block::Grass) follows the seasons and goes olive in autumn; Nate wants pale green all year (biome thread, PR4).

## Added: TERRANE_LEAF_WARM (off by default)
- Leaf-only warm sky light at dusk and night (`shader.wgsl`, bit 1 of `g.env.w`, set in `app/frame.rs`). Sheets for cherry, maple and
  an oak forest (seed 7, (100,76,-300) yaw 1.5708) at sunset and night, off vs on: `/mnt/project-files/biome-daynight/warm_off.png`, `warm_on.png`.
- Finding: at sunset cherry goes from lilac to clear pink and maples brighten; oak turns slightly olive; the night effect is subtle. Lavapipe only.
- Nate (13 Dec): the warm leaf light is ON by default ("i love the coloring"). `TERRANE_LEAF_WARM=0` or `off` disables it.
