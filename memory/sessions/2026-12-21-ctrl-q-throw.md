# Ctrl+Q throws the whole stack (21 Dec 2026)

## Made
- Ctrl+Q did nothing: a bind with no modifier only fires with Ctrl up (`keys::mods_match`), so the press never reached Drop.
  `Map::drop_press` now reads the Drop bind plus Ctrl as "whole stack". It follows a rebound key; a player's own bind on that combo wins.

## Verified
- Tests: default and rebound keys, a bind already on Ctrl+Q, nothing else on that combo by default, a whole-stack throw and pickup keeps the count.
- `docs/workflow/input-scripts/throw_stack.input` on lavapipe: one press empties the slot, a held key does not throw again, all items return.

## Not verified
- Not pressed on a real keyboard. The script does not send key repeats; those are skipped by the `!repeat` check in `on_key`.

## Next
- If Drop itself is bound with Ctrl (Ctrl+Q), it throws one, and there is no whole-stack key. Drop bound to a mouse button does nothing (`on_mouse`
  has no Drop case); that is older than this change.
