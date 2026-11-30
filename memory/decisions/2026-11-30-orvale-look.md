# The Orvale look (renamed from Farcairn, refined)

Status: Decided

## Decisions
- The visual direction is called the **Orvale look**. "Farcairn" was its working name and is retired in the repo, the docs, `brand/` and the UI mockups (Decided)
- Engine code keeps no game names. The `terrane_*` crates never say Farcairn or Orvale look; two engine shader comments that said "Farcairn golden hour" are for the engine thread to reword (Decided)
- The tokens in `crates/orvale/src/theme.rs` are the single source. Names are unchanged so existing code still compiles. Values changed: `PANEL` is #2A2F43 (the brand board's Dusk), and new tokens are `STROKE`, `EMBER_PRESSED`, `GLOW`, `STONE`, `STONE_LIGHT`, plus type sizes and control sizes (Decided)
- Control outlines use `STROKE` (4.2:1 on NIGHT), not `RULE` (2.0:1). Pressed controls use `EMBER_PRESSED`. Keyboard focus is a 2 px `FIRST_LIGHT` ring (Decided)
- Accessibility rule: text is at least 4.5:1 on its background and controls at least 3:1, checked by `cargo test -p orvale` (Decided)
- The cairn mark uses the code's 8 by 8 geometry in every place it is drawn. The mockups used a different arrangement, which is retired (Decided)
- Detail and rules: `docs/game/ORVALE_LOOK.md` (Decided)

## Why
- Nathan asked for the name to match the game (Orvale) and the look to be tighter. Two dusk colours and a border colour that failed contrast were the main problems.

## Open
- The launcher and title screen (the "Build themed launcher, title screen and UI" thread) still use the old outlines and comments, and some launcher text is 11.5 to 12 px. They adopt the tokens in their own PR
- Not seen running in the game or on the PC yet. Check the title screen and pause menu in capture mode

**Why:** the game is Orvale, and "Farcairn" was a second name for the same look that leaked into the UI and docs.
**How to apply:** new UI and mockups say "Orvale look" in comments and "ORVALE" as the wordmark. Take colours and sizes from `theme.rs`, not from the mockups.
