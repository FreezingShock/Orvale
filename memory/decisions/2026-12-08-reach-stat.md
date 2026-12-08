# Reach is one stat, 7.5 blocks

Status: accepted (Nate's request, 8 Dec 2026, via the Increase player reach thread)

## Decision
- Reach is a player stat, `orvale_core::stats::Stat::Reach`, in the Body group beside Health, Defense and Speed. Its base is the
  `Attribute::Reach` value, 7.5 blocks (was 6.0 in the world and 4.5 unused on the attribute).
- One value drives break, place, use and the aim outline. The app sends `Cmd::Reach` every frame from the stat total, so gear and
  prefixes that add Reach count at once. No gear adds Reach yet.
- Colour red, own 12 by 12 icon (`GLYPH_REACH`, a double-headed arrow).
- Creative is not longer yet: one value for both modes. Open question for Nate.

## Why
- Nate asked for longer reach on every block and entity action. A stat lets gear and prefixes change it later without code.
