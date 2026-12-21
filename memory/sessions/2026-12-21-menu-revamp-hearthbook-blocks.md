# Menu revamp, part 3: Hearthbook and block menus

## Made
- Hearthbook home: in a short window the slots shrink from 50 to about 45 points, so a row's names no longer touch the row under
  them. At taller sizes nothing changes. `main_layout` holds the rule.
- One divider, `look::divider`: a gold hairline that fades at both ends round a diamond. It replaces the gray rule with a
  stray ember stub on every Hearthbook page, and heads the worlds, updates and credits pages.
- Furnace: a pixel flame that burns down and a pixel arrow that fills with gold, in place of two thin bars. The hint is
  short enough to sit under the arrow, and the slot labels are readable.
- Faster: the Pack turns to the book in 0.30 s (was 0.42) and back in 0.22 s (was 0.32), the level ring fills in 0.6 s
  (was 0.9), trading slides in 0.24 s (was 0.32).
- Anvil: the merge hint no longer runs to the panel's edge.

## Verified (and how)
- Captures at 1280x720 looked at. `furnace_menu.input` passes headless (lavapipe).
- Every home slot opens its page: `hearthbook_main_clicks.input` with its clicks written long-form, plus the unit tests
  that click each slot at three heights.
- Menu tests in orvale_game pass (35), and the terrane_app library tests.

## Not verified
- The faster turns on a real GPU. The chest and trading menus were only looked at, or not opened (trading).

## Next
- `menu_fit_chest.input` and `menu_fit_furnace.input` stand at the old spawn (-6.6, 55, 0.5), where nothing can be placed now;
  `world_map_menu.input` expects the old spawn too. `furnace_menu.input` has a spot that works.
- Map, chat, character select. Then the Oathblade colours (`brand/STYLE.md`) through every menu and the Codex.
