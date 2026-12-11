# Biome entry popups (6 Dec 2026)

## Made
- Biome entry card: a themed plate under the season pill that names the biome the player has just walked into.
  Name reveals from the centre, flanking lines fade to clear.
- `orvale_core::biome_entry`: dwell (2 s), per-biome cooldown (90 s), gap between cards (6 s), card timeline. Pure rules.
- `biome_names::color`: one colour per biome.
- `sky.watch_biome` now returns the sample it took. The engine forwards it through `Game::biome_sampled`; the card state and drawing live in `orvale_game/src/biome_card.rs`.
- Moved out of `terrane_app` after CI's boundary guard failed on `core-tests` (new engine files named the game). Engine side has only the trait hooks.
- Biome names in title case: "Pine Forest", "Autumn Woods".
- Captures `biome_card` and `biome_card_enter`. Registered in `capture.rs` and `docs/REFERENCE.md`.
- Doc: `docs/game/BIOME_CARD.md`.
- Decision taken by me: the card is a separate plate under the season pill, not a stack entry in `terrane_core::toast`.
  The toast stack is centred at the top, and a biome card needs its own place and its own timing.

## Verified (and how)
- `cargo test --release -p orvale_core --lib biome`: 11 pass (rules, timeline, names).
- `cargo build --release -p terrane_app --no-default-features` and `cargo build --release -p orvale_game`: compile on Linux.
- Headless captures under Xvfb (software rendering): `biome_card` and `biome_card_enter` looked at, cropped to the top centre.
  Plate sits under the season pill, centred; name in biome colour; lines solid near the name and clear at the ends.

## Not verified
- Not seen on a GPU (Windows or Mac). Xvfb is software rendering.
- Not walked in play: the entry triggers (dwell, cooldown) are checked by unit tests only, not by walking a border.
- Sound: none.
- Clippy not run on the new code.

## Next
- Walk a biome border on the PC and check the dwell and cooldown feel right.
- Consider a softer name reveal (mask rather than a hard clip).
- Tune the biome colours on the PC screen.
