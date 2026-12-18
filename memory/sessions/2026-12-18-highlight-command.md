# /highlight command (18 Dec 2026)

## Made
- `/highlight <crop> [colour]`: crops wheat, barley, carrot, potato, rice, corn, crops (all), off. Sending a crop
  again with no colour turns it off; with a colour it turns on or recolours. Colours by name (orvale_core::highlight
  COLOURS: green default, lime, yellow, gold, orange, red, pink, purple, blue, cyan, white).
- State: `orvale_core::highlight::toggle`; app hands `props(list)` to `terrane_app::highlight::set` (chat_keys.rs).

## Verified (and how)
- orvale_core highlight and commands tests; game builds on Linux.

## Not verified
- Typed in the running game (not run interactively). Hex colours not accepted (choice list only).

## Next
- Quest hook uses the same `toggle` or `props` path.
