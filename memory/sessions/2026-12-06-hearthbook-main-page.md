# 6 Dec 2026: Hearthbook main page re-laid out

## Made
- Main page: Your Profile is the big slot on top. Row two has seven tiles with Hearth Level in the middle. Row three has four.
  Then a blank row, then Options, Resume, Waystones. Decision: `memory/decisions/2026/2026-12-06-hearthbook-main-layout.md`.
- Hearth Level is a ring tile (`hearth_ring` in `crates/orvale_game/src/menu/hub.rs`): gold fill to the next level, eased in
  from empty over 0.9 s after each open, with the campfire, level and "XP/100" inside and the name under it.
- Your Profile: no Hearth Level in its subtitle (now "N pieces worn" or "Nothing worn yet"), its banner, or its page chips.
- Hub slots are 96 px with 10 px gaps (`HUB_CELL`, `HUB_GAP`), so seven fit the 820 px sheet. Pages are unchanged.
- `orvale_core` test `your_profile_never_names_hearth_level`.
- Docs: `docs/game/HEARTHBOOK.md`, `docs/kb/app/hearthbook.md`.

## Verified (how)
- `cargo test --release -p orvale_core -p orvale_game`: pass (Linux container, after `apt-get install libasound2-dev`).
- `cargo fmt --all -- --check`: clean after `cargo fmt --all`.
- `cargo build --release -p orvale_game -p orvale_launcher --locked`: builds.
- Headless captures under Xvfb with Mesa lavapipe: `preset:hub,hub_recipes` at 1280x800, and `preset:spawn+hub_profile,hub` at
  1024x768. I read the PNGs. The seven-slot row sits inside the glass, the ring shows about half full (the sample profile),
  and the Profile page has no Hearth Level.

## Not verified
- The ease-in of the ring. Captures have no open time, so they draw the ring full. Read in code only.
- Anything on a GPU. Lavapipe is software, so the look is judged roughly.
- Sound and the M key path on the PC.
- The Windows and Mac builds (CI runs them on the PR).

## Next
- Nathan's PC run: open M and check the ring animates in, the text fits, and the hover behaviour matches the other tiles.
- Subpages come after Nathan signs off the main page (his call on order).
