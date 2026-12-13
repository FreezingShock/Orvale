# Creative drag into the Pack, search box (10 Dec 2026)

## Made
- Creative drag ghosts (drag and click-held) draw on unclipped top layers (`ctx.layer_painter`), so a stack is never cut
  off at the grid's well.
- `drop_held`: a stack dragged from the grid, or held by click and carried with the button down, lands in the bag or
  hotbar slot under the pointer: an empty slot takes it, the same material tops up to the stack limit, anything else
  swaps (old stack goes to the hand). A press on the grid while holding a stack no longer starts a second drag.
- Creative search text centred vertically, 16 pt left inset for text and hint (Nate).
- Script `creative_drag_bag.input`.

## Verified (and how)
- Headless xvfb + lavapipe: creative_drag_bag 10/10; creative_menu, creative_trash, creative_drop_delete,
  creative_grab_place, inventory_gamemodes, creative_tabs_all, creative_search_focus all pass. orvale_game tests pass.

## Not verified
- Real mouse on the PC (Nate's case may have been a press-drag-release at high fps; scripts drive both paths).

## Next
- Shared label-tip content (hud_label_tip.rs, after PR #918), Profile/Pack gear match.
