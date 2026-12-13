# Shared label tooltips (10 Dec 2026)

## Made
- LabelTips seam in the engine HUD, game painter hud_label_tip.rs; Pack face, crafting and creative tab tips moved
  onto it, at the pointer, with colour tags. Script label_tips.input (shots).

## Verified (and how)
- label_tips.input headless: four shots in /mnt/project-files/menu-overhaul/label_tips.png. Boundary guard, terrane_app
  295 and orvale_game 27 tests pass.

## Not verified
- Real GPU; tip feel while moving the pointer fast.

## Next
- Other small tips (Hearthbook tiles, hotbar buttons) can move onto LabelTip one by one.
