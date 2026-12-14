# 2026-12-14 Toasts stay clear of menus

## Made
- Toasts (level-ups etc.) are no longer drawn while a menu or the Pack is open, or while an unlock card (Bestiary or Collections tier-up) is on screen. Chat keeps the details. Gate is in `app/chat_keys.rs` next to `toast::show`; new `Game::tier_card_showing` hook (default false), `TierCard::showing` in orvale_game.
- Capture preset `hud_book_toasts`: Pack on its book with two Hearth Level toasts queued; they must not show.

## Verified
- `cargo check -p terrane_app -p orvale_game` passes on Linux.

## Not verified
- Not seen running: no capture taken here. Toasts that expire while hidden are simply lost (details are in chat).

## Next
- PC GPU look pass: run `hud_book_toasts` and the Bestiary tier-up preset, confirm no toast over the card or creative search box.
