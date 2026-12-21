# Popup (toast) overhaul (21 Dec 2026)

## Made
- Toasts are cards in the tooltip plate: glyph well, label, title, wrapped detail, stat chips, repeat count,
  time bar. 16 chat colours per kind. New entrance, exit, hop and sweep. Table in `docs/game/TOASTS.md`.
- New kinds: Food, Fishing, CantDo, Warning, Saved, Defeat (were all Announcement or a hand-built push).
- The stack waits under menus, the Pack and unlock cards instead of expiring unseen.
- Nate's collection / level card (`tier_card`) and the pickup label are not touched.

## Verified (how)
- `terrane_core` toast tests and `orvale_core` notice tests. Captures `toast_cards`, `toast_more`, `toast_motion`,
  `toast_stack` on lavapipe at 1280x720.

## Not verified
- Animations in motion, and anything on a real GPU.

## Next
- Nate's notes on size, colours and motion.
