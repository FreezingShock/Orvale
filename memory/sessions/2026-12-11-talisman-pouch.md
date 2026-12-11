# Talismans pouch page (11 Dec 2026)

## Made
- The Hearthbook Talismans page is now a pouch with no slots (`orvale_game/src/menu/book/talismans.rs`): talismans sit
  six to a row in sorted order (rarity, family, rank), each over a soft glow and a bar in its rarity colour; outranked
  ones are dimmed and their hint names the talisman that beats them. Empty places show as faint dots.
- In: shift-click a talisman in the bag or hotbar while the page is open, or drop one anywhere on the pouch, or click
  the pouch with one held. It flies in on the HUD's drag ghost and lands on its sorted place; the others slide aside
  (`animate_value_with_time`, 0.18 s). Out: shift-click (flies to the first free bag slot), drag onto a bag slot, or
  click to pick it up. Dropping one onto a bag slot holding another talisman swaps them.
- Header pill "BAG n/12" with a segment per place (gold when full); it flashes red when the pouch refuses one (full,
  or the bag has no room for one coming out). The pouch edge turns gold while a talisman is carried over it.
- Bonuses column: each stat the counting talismans give, summed, in the shared tooltip stat-row style, then
  "N counted, M outranked". Rows that do not fit end in "and N more".
- Core moves (`gameplay/slots.rs`): `Slot::Pouch`, `Slot::PouchItem(i)`, `to_pouch`, `from_pouch`, `pouch_takes`, and
  the pouch arms of `apply`, `shift_move`, `pick`, `place_held`. Three tests.
- HUD (`terrane_app/src/hud/mod.rs`): `pouch_now`/`pouch_seen` (the page's rectangle, swapped at the end of the frame so
  the bag's shift-click knows the page is open), `pouch_refused`, `pouch_shift`, `fly` (a landing ghost), `pouch_aim`
  (the page keeps the ghost aimed at the sliding place), `pouch_landed` (a drop lands on its sorted index).
- Scripted input: `expect pouch <n>` (`Profile::pouch_len`), script `talisman_pouch.input`.
- Tile blurb: "Charms you carry. The best of each family adds to your stats."

## Verified (and how)
- `cargo test -p orvale_core` (760 passed), `cargo test -p terrane_app --lib -- hud script_input` (130 passed),
  boundary guard.
- Headless capture `hud_book_talismans` and the scripted run `talisman_pouch.input` on lavapipe: 8 of 8 checks pass
  (shift-click in, drag in, sorted landing, shift-click out). Shots in `/mnt/project-files/talismans/pr2/`.

## Not verified
- The animation at real frame rates (lavapipe runs at 1 to 2 fps, so the flight is seen only in steps). Not seen on
  the PC GPU or the Mac.
- The red refusal flash and a full pouch were not captured.

## Next
- PR 3: Equipment in the Pack and Your Profile.
- The Bonuses list cuts off at about five rows with twelve talismans; a hover card with the full list would fix it.
- Recipes or drops for higher ranks; a source for the +3 bag upgrade.
