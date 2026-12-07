# Session: creative menu fixes from Nate's PC test (2026-12-07)

## Made
- Placement: the window is centred across and above the hotbar, like the Pack, and sits below the mode toast (50 px).
- Open and close: the window rises and fades with the Pack's motion. Closing it fades it out first, so the Pack no
  longer flashes from the wrong place (the old glitch).
- Tooltips: every item uses the shared item tooltip (`show_tip`). Tabs and the Pack button have a small tooltip plate.
- Icons: each category tab has a code-drawn 12 by 12 icon (no artwork).
- Pack tab strip: in Creative mode the Pack's gear face shows the nine creative tabs beside the crafting grid. One click
  opens the window on that tab. Engine geometry in `pack::tab_strip`, drawn by the game through `Game::creative_strip`.
- Transitions: a tab change or a search change turns the grid in (`creative_turn`), and the wheel scroll eases
  (`creative_scroll_pos`).
- Stacks: a click or a drag takes `STACK_LIMIT` (99), the bag's limit on main. No save migration: old counts stay valid.
- Hud fields: `creative_t`, `creative_turn`, `creative_scroll_pos`, `creative_mode`. Game trait: `creative_strip`.

## Verified (and how)
- `TERRANE_INPUT=docs/workflow/input-scripts/creative_menu.input`: 7 of 7 PASS (counts now 99 and 198).
- `cargo test --release` for terrane_core (180 + boundary guard), orvale_core (408), terrane_app (194), orvale_game (11).
  `cargo fmt --check` clean. Clippy: no warnings in the touched files.
- Headless captures (Xvfb, software renderer): before_creative.png / after_creative.png, before_pack.png /
  after_pack_tabs.png in creative-menu/.

## Not verified
- Software renderer only. Tooltips, the turn and the scroll animation were not captured in motion, only at rest.
- The Pack tab strip is small (25 px tiles). It may need a size change once Nate sees it on the PC.
- "Every item in the game": the creative list covers every registered item (12 gear items including 10 tools,
  5 materials, 64 blocks, 1 food). These are NOT items yet, so they cannot be in the menu:
  armour pieces (no armour items registered), trinkets Belt and Gloves, and the collection items Honeycomb, Pearl,
  Wool and Ember. Iron Ore and Clay exist as blocks and are listed. Needs design decisions before adding.

## Next
- Nate's decision on the missing items (armour, two trinkets, four collection items).
- PC capture after merge.
