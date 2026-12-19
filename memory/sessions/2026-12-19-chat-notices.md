# 2026-12-19 Every notification in chat

## Made
- `orvale_core::chat_rich`: System chat lines carry inline glyphs (`\u{2}g:CODE:RRGGBB\u{2}`) and pixel-font numbers (`\u{3}..\u{3}`).
- `Unlock::chat_lines`: every card (collection, Bestiary, skill, Hearth) writes header, each attribute row with before and after, and recipes with ingredients. The queue keeps lines for every card, even in a burst.
- Every toast now also writes a coloured chat line; equip toasts write their stat chips with glyphs. Hearth level-up no longer writes its old plain line.
- Capture preset `chat_notices`.

## Verified
- cargo test terrane_core, orvale_core pass. Headless capture of `chat_notices` shows glyphs, colours, pixel numbers, recipe.

## Not verified
- Real GPU look; pixel number size (Micro 5 at 22) is a first pick. Chat shows about 8 lines at once, so long cards scroll older lines off.

## Next
- Tune number size; milestone and quest sources that do not use cards still only send toast text.
