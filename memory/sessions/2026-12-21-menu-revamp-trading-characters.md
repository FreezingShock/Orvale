# Menu revamp, part 4: trading, character select, chat

## Made
- Trading: offer cards fill the row and shorten (98 to as little as 68 points) so whole rows show. At 1280x720 the grower's
  nine offers all fit; before, the second row was cut in half and needed a scroll. `card_size` holds the rule.
- Character select: the line under the title, the name plates and the panel used the bare race colour as small text, which
  nearly vanished on the night sky. The hue is now lifted toward cream. Rules, icons and plates keep the full colour.
- Chat: a `/give` row no longer repeats the item id on its right.
- `menu_fit_chest`, `menu_fit_furnace` and `world_map_menu` stand at the new seed 7 spawn. New: `trade_menu.input`.

## Verified (and how)
- The four scripts pass headless (lavapipe), and the pictures of trading, character select and `/give` were looked at.
- `card_size` has a unit test; terrane_app library tests (441) and the boundary guard pass.
- The three spawn scripts ran before the last merge of main; `trade_menu.input` ran after it.

## Not verified
- Nothing here ran on a real GPU. Trading was seen at 1280x720 only.

## Next
- The Oathblade colours (`brand/STYLE.md`) through every menu and the Codex, once the colour constants merge.

## Lessons
- A villager with a flower in front of them is not hit by the use key: `face_crowd 2.8 <job>` stands past it, and
  `job` alone picks the elder, who has a quest and no wares. Written in `docs/pitfalls/input-scripts.md`.
