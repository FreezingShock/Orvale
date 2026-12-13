# 2026-12-13 Menu size, one item per variant, one name per family

## Made
- Creative list: chest facings and lid state, the anvil's second orientation and the lit furnace are no longer separate items (`models::is_variant`, test `a_stateful_block_is_one_creative_item`).
- `variants::family_key`: stairs, slabs, lanterns, logs, chest, anvil, furnace and wet tilled dirt read as one name in the creative list, tooltips, hotbar title and the look-at plate (`recipe::block_name`, `block_info::display_name`, creative `title`). Test `names_shown_have_no_facing_or_state`.
- Block menus size to their content (`pack::menu_height`), chest slot sizing no longer reserves empty room; `TERRANE_MENU_FIT=off` for a before and after.
- Furnace script waits 30 s (game time ticks slower at a low frame rate, so 16 s smelted nothing in one run).

## Verified (how)
- orvale_core, terrane_core, terrane_app tests pass. Headless captures at 1280x860 (`menu_fit_*.input`), before and after in /mnt/project-files/chests-furnaces/menus/.

## Not verified
- At 1280x720 the well is capped by the room, so nothing changes there; the biggest change is on a 1080p window (not captured: the scripts' click positions assume 1280 wide windows).
- The picked-gear states of the anvil and table at the new size (the script's pick click missed). Table at 320 px should show about three enchantment rows.
- Real GPU, Mac, Windows.

## Next
- Item keys still carry the facing (`thatch_stair_south`); only the displayed name was unified. Merging the keys would break saves.
