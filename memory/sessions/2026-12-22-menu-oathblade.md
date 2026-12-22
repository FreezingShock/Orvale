# Menus in the Oathblade look

## Made
- Every glass menu panel has the brand's trim: radius 10, a 2 point gold border and a fainter gold line inside it
  (`look::trim_shapes`), over the brand's night gradient. It follows the glass while one page morphs into another.
- Buttons: radius 8 with a 1.5 point gold edge that lightens on hover. The divider is a 2 point gold rule with the cyan gem.
- One set of helpers does this, so the title, pause, options, worlds, updates, credits, Pack, Hearthbook, trading,
  furnace, sign and dimension wheel panels all changed together. The stone fallback has the same gold.
- Fonts, layouts, HUD plates and tooltips are unchanged. The hotbar's glass does pick up the new corners and blue.
- "In-game Codex" is read as the Hearthbook: the game has no other Codex screen. The published one is the website's.
- The block-menu scripts wait longer for the aim to settle.

## Verified (and how)
- Looked at 1280x720 headless: title, options, worlds, credits, updates, pause, trading, furnace, inventory, Hearthbook.
- terrane_app (441), orvale_game (52) and boundary tests pass. `furnace_menu` and `trade_menu` scripts pass.

## Not verified
- A real GPU, the morph in motion, the sign editor and the dimension wheel.

## Next
- Look at the sign editor and the wheel. World rows and the sky buttons still have cut corners.

## Lessons
- After a block is placed headless, the aim can take over 8 frames to reach it: `wait 24` before `expect aimed`.
  In `docs/pitfalls/input-scripts.md`.
