# Session: Pack name tag and storage counts (5 Dec 2026)

## Made
- The Oak Axe title above the hotbar is held back while the Pack is open (`app/chat_keys.rs`). With the Pack open, the
  hotbar sits inside the Pack's bottom row, so the title landed on the Pack's edge. The Pack already marks the selected
  slot, so nothing is lost. The title still shows with the Pack closed.
- Storage vs Pack counts: no code change. #254 made the bag rows their own slots, and the Storage page and the Pack
  both draw the bag through `pack::bag_grid_with` from the same profile. The mismatch in the 4 Dec playtest was the
  old hotbar-slot read, so it is gone by construction.

## Verified
- Headless capture (lavapipe, 1280x720) of `hud_pack` and `hud_title` on this branch. The Pack has no title; `hud_title`
  still shows "Oak Axe" above the hotbar.
- Temporary log on the Storage page (removed before commit): slots 0 to 2 hold the three stacks the header counts as
  "3 / 36 slots", so the count and the bag agree.

## Not verified
- No preset draws the Storage page with a seeded bag, so the Storage and Pack numbers were not compared on screen.
  Adding one would touch `capture.rs`, which other threads own.
- Oak Axe still shows a tree sprite in the hotbar and Pack, from the earlier playtest. Not fixed here.
- Not seen on a GPU.

## Next
- Ask whether the item title should move above the Pack instead of hiding while it is open.
- Add a `hub_storage` capture with a seeded bag, to confirm the counts on screen.
